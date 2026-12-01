//! Camera modes (orbit, turntable, game), their input, and the game-mode overlays.

pub mod cap_settings;
mod space_mouse;

use crate::gamepad::{Gamepads, PadState};
use eframe::egui::{
    self, Align2, Frame, Id, Key, Pos2, Rect, Response, RichText, Shape, Stroke, Vec2,
    ViewportCommand,
};
use glam::{Mat4, Vec3};
pub use space_mouse::shutdown as shutdown_space_mouse;
use space_mouse::{MouseState, SpaceMouse};
use vitrine_physics::{PlayerInput, World};
use vitrine_render::{OrbitCamera, first_person_proj, first_person_view};
use vitrine_scene::Scene;
use vitrine_theme::color;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Orbit,
    Turntable,
    Game,
}

/// What the renderer needs this frame.
pub struct View {
    pub view: Mat4,
    pub proj: Mat4,
    pub eye: Vec3,
    pub model: Mat4,
}

pub struct Navigation {
    pub mode: Mode,
    pub orbit: OrbitCamera,
    pub spin: bool,
    world: World,
    pads: Gamepads,
    pad: PadState,
    /// Started on the first frame, so startup never waits for HID.
    space_mouse: Option<SpaceMouse>,
    cap: MouseState,
    /// Per-axis 3D mouse settings (saved by the app).
    pub cap_settings: cap_settings::CapSettings,
    /// The cap's axes after the settings, -1..1, for the Settings window's live meters.
    pub cap_live: [f32; 6],
    bounds: Option<(Vec3, Vec3)>,
    pivot: Vec3,
    selected: Option<vitrine_scene::PartKey>,
    /// Centre of the part the camera is locked on (double click), before the fall offset.
    locked: Option<Vec3>,
    /// Camera flight: start, goal, progress 0..1.
    fly: Option<(OrbitCamera, OrbitCamera, f32)>,
    /// The system's Reduce motion setting, read when a flight would start.
    reduce_motion: fn() -> bool,
    /// Model triangles for game-mode collision; handed to physics on first entry.
    collision: Option<(Vec<Vec3>, Vec<[u32; 3]>)>,
    error: Option<String>,
}

impl Navigation {
    pub fn new() -> Self {
        Self {
            mode: Mode::Orbit,
            orbit: OrbitCamera::default(),
            spin: true,
            world: World::default(),
            pads: Gamepads::new(),
            pad: PadState::default(),
            space_mouse: None,
            cap: MouseState::default(),
            cap_settings: cap_settings::CapSettings::default(),
            cap_live: [0.0; 6],
            bounds: None,
            pivot: Vec3::ZERO,
            selected: None,
            locked: None,
            fly: None,
            reduce_motion: system_reduce_motion,
            collision: None,
            error: None,
        }
    }

    /// Centre and radius of the model as it sits now, for shadows and AO.
    pub fn focus(&self) -> (Vec3, f32) {
        let (lo, hi) = self
            .bounds
            .unwrap_or((Vec3::splat(-100.0), Vec3::splat(100.0)));
        let lift = self.world.model_offset();
        ((lo + hi) * 0.5 + lift, ((hi - lo).length() * 0.5).max(1.0))
    }

    pub fn set_scene(&mut self, scene: &Scene) {
        self.selected = None;
        self.locked = None;
        self.fly = None;
        self.bounds = scene.bounds();
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for p in scene.placed() {
            let base = vertices.len() as u32;
            vertices.extend(
                p.mesh
                    .positions
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|v| p.world.transform_point3(Vec3::from_slice(v))),
            );
            let n = p.mesh.vertex_count() as u32;
            if p.mesh.indices.is_empty() {
                triangles
                    .extend((0..n / 3).map(|t| [base + t * 3, base + t * 3 + 1, base + t * 3 + 2]));
            } else {
                triangles.extend(
                    p.mesh
                        .indices
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .map(|t| [base + t[0], base + t[1], base + t[2]]),
                );
            }
        }
        self.collision = Some((vertices, triangles));
        self.error = None;
        if let Some((lo, hi)) = self.bounds {
            self.world.set_model(lo, hi);
            let lift = self.world.model_offset();
            self.orbit.frame(lo + lift, hi + lift);
            self.pivot = self.orbit.target;
        } else {
            self.world.clear_model(); // an empty model must not keep the previous one's body
        }
        if self.mode == Mode::Game {
            self.enter_game();
        }
    }

    /// Selecting never moves the camera; a different selection ends a focus lock.
    pub fn select_part(&mut self, key: Option<vitrine_scene::PartKey>) {
        if self.selected != key {
            self.selected = key;
            self.locked = None;
        }
    }

    /// Frames the part and locks the orbit pivot on its centre (double click).
    pub fn focus_part(&mut self, scene: &Scene, key: vitrine_scene::PartKey) {
        let Some((lo, hi)) = part_bounds(scene, key) else {
            return;
        };
        let lift = self.world.model_offset();
        self.fly_to(|c| c.frame(lo + lift, hi + lift));
        self.pivot = self.goal().target;
        self.selected = Some(key);
        self.locked = Some((lo + hi) * 0.5);
    }

    pub fn cube_action(&mut self, action: crate::view_cube::Action) {
        self.spin = false;
        match action {
            crate::view_cube::Action::Direction(dir) => self.fly_to(|c| c.look_along(dir)),
            crate::view_cube::Action::Home => {
                self.fly_to(|c| {
                    *c = OrbitCamera {
                        distance: c.distance,
                        ..Default::default()
                    }
                });
                self.pivot = Vec3::ZERO;
                self.locked = None;
            }
        }
    }

    fn enter_game(&mut self) {
        if let Some((v, t)) = self.collision.take()
            && let Err(e) = self.world.set_model_collision(&v, t)
        {
            self.error = Some(e);
        }
        let target = self.bounds.map_or(Vec3::ZERO, |(lo, hi)| {
            (lo + hi) * 0.5 + self.world.model_offset()
        });
        let (lo, hi) = self
            .bounds
            .unwrap_or((Vec3::splat(-100.0), Vec3::splat(100.0)));
        let reach = (hi - lo).truncate().length() * 0.5 + self.world.player_height * 2.0;
        let (yaw, _) = self.orbit.yaw_pitch();
        self.world
            .spawn_player(Vec3::new(target.x, target.y, 0.0), yaw, reach);
    }

    /// Fits the model in view (key F, 3D mouse left button).
    pub fn frame_model(&mut self) {
        if let Some((lo, hi)) = self.bounds {
            let lift = self.world.model_offset();
            self.fly_to(|c| c.frame(lo + lift, hi + lift));
            self.pivot = self.goal().target;
        }
        self.locked = None;
    }

    /// What the camera turns around this frame. Turntable: always the model centre (and the
    /// target follows it); Orbit: the locked part, else the last pivot.
    fn frame_pivot(&mut self) -> Vec3 {
        if self.mode == Mode::Turntable {
            self.orbit.target = self.focus().0;
            self.orbit.target
        } else {
            self.locked
                .map_or(self.pivot, |c| c + self.world.model_offset())
        }
    }

    /// Only Orbit pans; Turntable only turns.
    fn pans(&self) -> bool {
        self.mode == Mode::Orbit
    }

    /// The locked part's centre as drawn (with the fall offset), for the crosshair.
    pub fn locked_point(&self) -> Option<Vec3> {
        (self.mode == Mode::Orbit)
            .then_some(self.locked?)
            .map(|c| c + self.world.model_offset())
    }

    /// Where the camera is going: the flight's goal, or where it is.
    pub fn goal(&self) -> &OrbitCamera {
        self.fly.as_ref().map_or(&self.orbit, |f| &f.1)
    }

    /// Flies from the current camera to the one `change` makes of the current goal.
    /// Jumps instead when the system asks for reduced motion.
    fn fly_to(&mut self, change: impl FnOnce(&mut OrbitCamera)) {
        let mut goal = self.goal().clone();
        change(&mut goal);
        if (self.reduce_motion)() {
            self.fly = None;
            self.orbit = goal;
        } else {
            self.fly = Some((self.orbit.clone(), goal, 0.));
        }
    }

    /// Any hand on the camera stops a flight where the camera is.
    fn interrupt_flight(&mut self, manual: bool) {
        if manual {
            self.fly = None;
        }
    }

    /// Advances a flight by `dt` seconds; eased, 0.4 s long.
    fn advance_flight(&mut self, dt: f32) {
        let Some((from, to, t)) = &mut self.fly else {
            return;
        };
        *t = (*t + dt / 0.4).min(1.);
        let e = *t * *t * (3. - 2. * *t);
        self.orbit = OrbitCamera {
            target: from.target.lerp(to.target, e),
            orientation: from.orientation.slerp(to.orientation, e),
            distance: from.distance + (to.distance - from.distance) * e,
            fov_y: to.fov_y,
        };
        if *t >= 1. {
            self.fly = None;
        }
    }

    pub fn set_mode(&mut self, mode: Mode, ctx: &egui::Context) {
        if mode != self.mode {
            self.locked = None;
        }
        if mode == Mode::Game {
            self.enter_game();
        }
        let grab = mode == Mode::Game;
        ctx.send_viewport_cmd(ViewportCommand::CursorGrab(if grab {
            egui::CursorGrab::Locked
        } else {
            egui::CursorGrab::None
        }));
        ctx.send_viewport_cmd(ViewportCommand::CursorVisible(!grab));
        if self.mode == Mode::Game && mode != Mode::Game {
            // Back to orbiting where the player was looking.
            if let Some(p) = &self.world.player {
                self.orbit
                    .set_yaw_pitch(p.yaw + std::f32::consts::PI, -p.pitch.min(0.5) + 0.3);
            }
        }
        self.mode = mode;
    }

    /// Handles input for the viewport `response` and returns the matrices to draw with.
    pub fn update(&mut self, ui: &egui::Ui, response: &Response, rect: Rect) -> View {
        let ctx = ui.ctx().clone();
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        self.pad = self.pads.poll();
        let wake = ctx.clone();
        self.cap = self
            .space_mouse
            .get_or_insert_with(|| SpaceMouse::start(move || wake.request_repaint()))
            .poll();
        let shaped = self.cap_settings.apply([
            self.cap.translation.x,
            self.cap.translation.y,
            self.cap.translation.z,
            self.cap.rotation.x,
            self.cap.rotation.y,
            self.cap.rotation.z,
        ]);
        self.cap_live = shaped;
        let cap = self.cap;
        let motion = self.cap_settings.motion(
            [
                cap.translation.x,
                cap.translation.y,
                cap.translation.z,
                cap.rotation.x,
                cap.rotation.y,
                cap.rotation.z,
            ],
            self.orbit.distance,
            dt,
        );
        if cap.pressed & space_mouse::RIGHT != 0 {
            let next = match self.mode {
                Mode::Orbit => Mode::Turntable,
                Mode::Turntable => Mode::Game,
                Mode::Game => Mode::Orbit,
            };
            self.set_mode(next, &ctx);
        }
        if self.mode != Mode::Game && cap.pressed & space_mouse::LEFT != 0 {
            self.frame_model();
        }
        let keys = |k: Key| ui.input(|i| i.key_down(k));

        if !ctx.egui_wants_keyboard_input() {
            for (key, mode) in [
                (Key::Num1, Mode::Orbit),
                (Key::Num2, Mode::Turntable),
                (Key::Num3, Mode::Game),
            ] {
                if ui.input(|i| i.key_pressed(key)) && self.mode != mode {
                    self.set_mode(mode, &ctx);
                }
            }
            if self.mode == Mode::Game
                && (ui.input(|i| i.key_pressed(Key::Escape)) || self.pad.menu_pressed)
            {
                self.set_mode(Mode::Orbit, &ctx);
            }
            if self.mode != Mode::Game && ui.input(|i| i.key_pressed(Key::F)) {
                self.frame_model();
            }
        }

        let mut input = PlayerInput::default();
        match self.mode {
            Mode::Orbit | Mode::Turntable => {
                // Any hand on the camera takes over from a flight where it is.
                let scrolled = response.hovered()
                    && ui.input(|i| i.smooth_scroll_delta != Vec2::ZERO || i.zoom_delta() != 1.0);
                let arrows = !ctx.egui_wants_keyboard_input()
                    && [
                        Key::ArrowLeft,
                        Key::ArrowRight,
                        Key::ArrowUp,
                        Key::ArrowDown,
                    ]
                    .into_iter()
                    .any(keys);
                self.interrupt_flight(
                    response.dragged() || scrolled || arrows || cap_moving_now(&cap),
                );
                if self.fly.is_some() {
                    self.advance_flight(dt);
                    ctx.request_repaint();
                }
                let d = response.drag_delta();
                let mut rotate = glam::vec2(d.x, d.y)
                    * response.dragged_by(egui::PointerButton::Primary) as u8 as f32;
                if !ctx.egui_wants_keyboard_input() {
                    let arrow = |a: Key, b: Key| (keys(b) as i8 - keys(a) as i8) as f32;
                    rotate += glam::vec2(
                        arrow(Key::ArrowLeft, Key::ArrowRight),
                        arrow(Key::ArrowUp, Key::ArrowDown),
                    ) * 240.0
                        * dt;
                }
                rotate += glam::vec2(self.pad.right.x, -self.pad.right.y) * 360.0 * dt;
                let old_orientation = self.orbit.orientation;
                let pivot = self.frame_pivot();
                if self.mode == Mode::Orbit {
                    self.orbit.trackball(rotate);
                    self.orbit.orientation = space_mouse::orbit_turn(
                        self.orbit.orientation,
                        Vec3::new(motion.pitch, motion.yaw, motion.roll),
                    );
                } else {
                    if self.spin
                        && !response.dragged()
                        && self.pad.right == glam::Vec2::ZERO
                        && !motion.turns()
                    {
                        rotate.x += 0.35 / 0.008 * dt;
                    }
                    if rotate != glam::Vec2::ZERO {
                        self.orbit.turntable(rotate);
                    }
                    let (yaw, pitch) = self.orbit.yaw_pitch();
                    if motion.yaw != 0. || motion.pitch != 0. {
                        self.orbit
                            .set_yaw_pitch(yaw + motion.yaw, pitch + motion.pitch);
                    }
                }
                let turn = self.orbit.orientation * old_orientation.inverse();
                self.orbit.orientation = old_orientation;
                self.orbit.orbit_about(pivot, turn);
                self.pivot = pivot;
                let before_pan = self.orbit.target;
                self.orbit.dolly(motion.forward);
                if self.pans() {
                    self.orbit.slide(motion.slide);
                    if response.dragged_by(egui::PointerButton::Secondary)
                        || response.dragged_by(egui::PointerButton::Middle)
                    {
                        self.orbit.pan(glam::vec2(d.x, d.y), rect.height());
                    }
                    self.orbit.pan(
                        glam::vec2(-self.pad.left.x, self.pad.left.y) * 600.0 * dt,
                        rect.height(),
                    );
                }
                if self.orbit.target != before_pan {
                    self.locked = None;
                    if self.orbit.retarget_ground() {
                        self.pivot = self.orbit.target;
                    }
                }
                let mut zoom = self.pad.zoom * 900.0 * dt;
                if response.hovered() {
                    zoom += ui.input(|i| i.smooth_scroll_delta.y + (i.zoom_delta() - 1.0) * 400.0);
                }
                if !ctx.egui_wants_keyboard_input() {
                    zoom += (keys(Key::Plus) as i8 + keys(Key::Equals) as i8
                        - keys(Key::Minus) as i8) as f32
                        * 600.0
                        * dt;
                }
                self.orbit.zoom(zoom);
            }
            Mode::Game => {
                let mouse = ui.input(|i| {
                    i.raw.events.iter().fold(Vec2::ZERO, |acc, e| {
                        if let egui::Event::MouseMoved(d) = e {
                            acc + *d
                        } else {
                            acc
                        }
                    })
                });
                let look = glam::vec2(mouse.x, mouse.y) * 0.0025
                    + glam::vec2(self.pad.right.x, -self.pad.right.y) * 2.5 * dt
                    + glam::vec2(motion.yaw, -motion.pitch);
                if let Some(p) = &mut self.world.player {
                    p.yaw -= look.x;
                    p.pitch = (p.pitch - look.y).clamp(-1.5, 1.5);
                }
                let axis = |a: Key, b: Key| (keys(b) as i8 - keys(a) as i8) as f32;
                // The cap walks at its own m/s (full-size person), in the direction it is pushed.
                let walk_speed = motion.walk.length();
                let walk = motion.walk / walk_speed.max(1e-6);
                input = PlayerInput {
                    forward: axis(Key::S, Key::W) + self.pad.left.y + walk.y,
                    right: axis(Key::A, Key::D) + self.pad.left.x + walk.x,
                    run: ui.input(|i| i.modifiers.shift) || self.pad.run,
                    jump: keys(Key::Space)
                        || self.pad.jump_pressed
                        || motion.lift > space_mouse::LIFT_TO_JUMP
                        || cap.pressed & space_mouse::LEFT != 0,
                    speed_mps: (walk_speed > 0.0).then_some(walk_speed),
                };
            }
        }
        self.world.step(dt, input);

        // Keep drawing while anything moves.
        let falling = self.world.model_offset().z.abs() > 0.0
            && self
                .bounds
                .is_some_and(|(lo, _)| lo.z + self.world.model_offset().z > 1e-3);
        // The 3D mouse driver wakes the UI on every event, so a resting cap needs no frames.
        let cap_moving = cap.translation != Vec3::ZERO || cap.rotation != Vec3::ZERO;
        let pad_moving = self.pad.left != glam::Vec2::ZERO
            || self.pad.right != glam::Vec2::ZERO
            || self.pad.zoom != 0.0;
        let spinning = self.mode == Mode::Turntable && self.spin;
        if self.mode == Mode::Game || spinning || cap_moving || pad_moving || falling {
            ctx.request_repaint();
        } else if self.pad.connected {
            // gilrs has no wake-up: look at the pad ten times a second.
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        let aspect = rect.width() / rect.height();
        let model = Mat4::from_translation(self.world.model_offset());
        match (&self.world.player, self.mode) {
            (Some(p), Mode::Game) => View {
                view: first_person_view(p.eye(), p.look_dir()),
                proj: first_person_proj(70f32.to_radians(), aspect, p.height),
                eye: p.eye(),
                model,
            },
            _ => View {
                view: self.orbit.view(),
                proj: self.orbit.proj(aspect),
                eye: self.orbit.eye(),
                model,
            },
        }
    }

    /// The mode buttons, centred with their bottom edge at `at` (the 3D view's bottom centre).
    pub fn mode_pill(&mut self, ctx: &egui::Context, at: Pos2) {
        let pill = vitrine_theme::number("radius.pill").min(255.0) as u8;
        egui::Area::new(Id::unique("mode-pill"))
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(at)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(color("core.panel"))
                    .stroke((1.0, color("semantic.border")))
                    .corner_radius(pill)
                    .inner_margin(Vec2::new(4.0, 4.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (mode, label, key) in [
                                (Mode::Orbit, "Orbit", "1"),
                                (Mode::Turntable, "Turntable", "2"),
                                (Mode::Game, "Game", "3"),
                            ] {
                                let r = ui
                                    .add(
                                        egui::Button::selectable(self.mode == mode, label)
                                            .corner_radius(pill),
                                    )
                                    .on_hover_text(format!("Key {key}"));
                                if r.clicked() && self.mode != mode {
                                    self.set_mode(mode, ctx);
                                }
                            }
                            if self.mode == Mode::Turntable {
                                ui.separator();
                                ui.add(
                                    egui::Button::selectable(self.spin, "Spin").corner_radius(pill),
                                )
                                .clicked()
                                .then(|| self.spin = !self.spin);
                            }
                        });
                    });
            });
    }

    /// Crosshair and minimap while in game mode.
    pub fn game_overlay(&self, ctx: &egui::Context, viewport: Rect) {
        if self.mode != Mode::Game {
            return;
        }
        let line = color("core.line");
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            Id::unique("crosshair"),
        ));
        let c = viewport.center();
        for (a, b) in [
            (Vec2::new(-8.0, 0.0), Vec2::new(8.0, 0.0)),
            (Vec2::new(0.0, -8.0), Vec2::new(0.0, 8.0)),
        ] {
            painter.line_segment([c + a, c + b], Stroke::new(1.5, line));
        }
        let Some(player) = &self.world.player else {
            return;
        };
        egui::Window::new(
            RichText::new("MAP")
                .size(11.0)
                .color(line)
                .extra_letter_spacing(1.5),
        )
        .anchor(Align2::RIGHT_BOTTOM, [-16.0, -40.0])
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            let size = 160.0;
            ui.set_max_width(size);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_stroke(
                rect,
                4.0,
                Stroke::new(1.0, color("semantic.border")),
                egui::StrokeKind::Inside,
            );
            // World area: model and player, square, with margin.
            let (lo, hi) = self
                .bounds
                .unwrap_or((Vec3::splat(-100.0), Vec3::splat(100.0)));
            let (lo, hi) = (
                lo.truncate().min(player.position.truncate()),
                hi.truncate().max(player.position.truncate()),
            );
            let center = (lo + hi) * 0.5;
            let half = (hi - lo).max_element() * 0.5 * 1.25 + player.height;
            let to_map = |w: glam::Vec2| {
                Pos2::new(
                    rect.center().x + (w.x - center.x) / half * size * 0.5,
                    rect.center().y - (w.y - center.y) / half * size * 0.5,
                )
            };
            if let Some((mlo, mhi)) = self.bounds {
                p.rect_stroke(
                    Rect::from_two_pos(to_map(mlo.truncate()), to_map(mhi.truncate())),
                    2.0,
                    Stroke::new(1.0, line),
                    egui::StrokeKind::Middle,
                );
            }
            let at = to_map(player.position.truncate());
            let dir = Vec2::new(player.yaw.cos(), -player.yaw.sin());
            let side = Vec2::new(-dir.y, dir.x);
            p.add(Shape::convex_polygon(
                vec![
                    at + dir * 10.0,
                    at - dir * 5.0 + side * 4.0,
                    at - dir * 5.0 - side * 4.0,
                ],
                color("core.accent"),
                Stroke::NONE,
            ));
            ui.label(
                RichText::new("WASD · Shift run · Space jump · Esc exit")
                    .size(11.0)
                    .color(color("core.muted")),
            );
            if let Some(e) = &self.error {
                ui.label(RichText::new(e).color(color("semantic.danger")));
            }
        });
    }
}

impl Navigation {
    /// Whether a 3D mouse is connected (directly or through its driver).
    pub fn cap_connected(&self) -> bool {
        self.cap.connected
    }
}

#[cfg(target_os = "macos")]
fn system_reduce_motion() -> bool {
    objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}
#[cfg(not(target_os = "macos"))]
fn system_reduce_motion() -> bool {
    false
}

fn cap_moving_now(cap: &MouseState) -> bool {
    cap.translation != Vec3::ZERO || cap.rotation != Vec3::ZERO
}

/// Bounds of actual placed vertices, before the dynamic physics offset.
fn part_bounds(scene: &Scene, key: vitrine_scene::PartKey) -> Option<(Vec3, Vec3)> {
    let placed = scene.placed();
    let part = placed.iter().find(|p| p.key == key)?;
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for v in part.mesh.positions.as_chunks::<3>().0 {
        let p = part.world.transform_point3(Vec3::from_slice(v));
        lo = lo.min(p);
        hi = hi.max(p);
    }
    (lo.is_finite() && hi.is_finite()).then_some((lo, hi))
}

#[cfg(test)]
mod focus_tests {
    use super::*;
    use vitrine_scene::{Mesh, Node};
    #[test]
    fn turntable_turns_about_the_model_centre_and_never_pans() {
        let scene = Scene {
            name: String::new(),
            unit_meters: 0.001,
            roots: vec![0],
            nodes: vec![Node {
                name: String::new(),
                transform: Mat4::IDENTITY,
                meshes: vec![0, 1],
                children: vec![],
            }],
            meshes: vec![
                Mesh {
                    positions: vec![0., 0., 0., 10., 10., 10.],
                    ..Default::default()
                },
                Mesh {
                    positions: vec![90., 90., 0., 100., 100., 10.],
                    ..Default::default()
                },
            ],
            materials: vec![],
            textures: vec![],
        };
        let mut nav = Navigation::new();
        nav.set_scene(&scene);
        nav.focus_part(&scene, (0, 0));
        assert!(nav.pans());
        let part = nav.frame_pivot();
        assert!(part.abs_diff_eq(Vec3::new(5., 5., 5.) + nav.world.model_offset(), 1e-4));
        nav.mode = Mode::Turntable;
        assert!(!nav.pans());
        let centre = nav.focus().0;
        assert!(
            nav.frame_pivot().abs_diff_eq(centre, 1e-4),
            "lock ignored in Turntable"
        );
        assert_eq!(nav.orbit.target, centre);
    }
    #[test]
    fn reduce_motion_jumps_and_input_interrupts() {
        let mut nav = Navigation::new();
        nav.reduce_motion = || true;
        nav.cube_action(crate::view_cube::Action::Direction(Vec3::Z));
        assert!(nav.fly.is_none(), "no flight with Reduce motion");
        assert!((nav.orbit.orientation * Vec3::Z).abs_diff_eq(Vec3::Z, 1e-5));
        nav.reduce_motion = || false;
        nav.cube_action(crate::view_cube::Action::Direction(Vec3::X));
        nav.advance_flight(0.1);
        let mid = nav.orbit.clone();
        nav.interrupt_flight(false);
        assert!(nav.fly.is_some());
        nav.interrupt_flight(true);
        assert!(nav.fly.is_none(), "input stops the flight");
        assert_eq!(nav.orbit.orientation, mid.orientation, "where it was");
    }
    #[test]
    fn flights_glide_and_end_on_the_goal() {
        let mut nav = Navigation::new();
        nav.reduce_motion = || false;
        let start = nav.orbit.clone();
        nav.cube_action(crate::view_cube::Action::Direction(Vec3::Z));
        assert_eq!(nav.orbit.orientation, start.orientation, "no jump");
        nav.advance_flight(0.2);
        let mid = nav.orbit.orientation;
        assert!(mid != start.orientation && mid != nav.goal().orientation);
        nav.advance_flight(0.3);
        assert!(nav.fly.is_none());
        assert!((nav.orbit.orientation * Vec3::Z).abs_diff_eq(Vec3::Z, 1e-5));
    }
    #[test]
    fn single_click_selects_double_click_locks() {
        let scene = Scene {
            name: String::new(),
            unit_meters: 0.001,
            roots: vec![0],
            nodes: vec![Node {
                name: String::new(),
                transform: Mat4::from_translation(Vec3::new(12., 30., 50.)),
                meshes: vec![0],
                children: vec![],
            }],
            meshes: vec![Mesh {
                positions: vec![0., 0., 0., 4., 8., 12.],
                ..Default::default()
            }],
            materials: vec![],
            textures: vec![],
        };
        assert_eq!(
            part_bounds(&scene, (0, 0)),
            Some((Vec3::new(12., 30., 50.), Vec3::new(16., 38., 62.)))
        );
        assert_eq!(part_bounds(&scene, (1, 0)), None);
        let center = Vec3::new(14., 34., 56.) + Navigation::new().world.model_offset();
        let mut nav = Navigation::new();
        // A single click selects only.
        let (eye, pivot) = (nav.orbit.eye(), nav.pivot);
        nav.select_part(Some((0, 0)));
        assert_eq!((nav.orbit.eye(), nav.pivot, nav.locked), (eye, pivot, None));
        // A double click frames and locks; the same selection keeps the lock.
        nav.focus_part(&scene, (0, 0));
        assert!(nav.goal().target.abs_diff_eq(center, 1e-4));
        nav.select_part(Some((0, 0)));
        assert!(nav.locked.is_some());
        // Deselecting, another part, Home and a new model unlock.
        nav.select_part(None);
        assert_eq!(nav.locked, None);
        nav.focus_part(&scene, (0, 0));
        nav.select_part(Some((1, 0)));
        assert_eq!(nav.locked, None);
        nav.focus_part(&scene, (0, 0));
        let distance = nav.goal().distance;
        nav.cube_action(crate::view_cube::Action::Home);
        assert_eq!(nav.goal().target, Vec3::ZERO);
        assert_eq!(nav.goal().distance, distance);
        assert!(!nav.spin);
        assert_eq!(nav.locked, None);
        nav.focus_part(&scene, (0, 0));
        nav.set_scene(&scene);
        assert_eq!(nav.locked, None);
        // The crosshair follows the lock; a mode switch unlocks.
        nav.focus_part(&scene, (0, 0));
        assert!(nav.locked_point().unwrap().abs_diff_eq(center, 1e-4));
        let ctx = egui::Context::default();
        nav.set_mode(Mode::Turntable, &ctx);
        assert_eq!(nav.locked_point(), None);
        nav.set_mode(Mode::Orbit, &ctx);
        assert_eq!(nav.locked, None);
    }
}
