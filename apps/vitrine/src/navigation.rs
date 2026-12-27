//! Camera modes (free, turntable, game), their input, and the game-mode overlays.

pub mod camera_settings;
pub mod cap_settings;
mod space_mouse;

use crate::gamepad::{GamepadSettings, Gamepads, PadState};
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
use vitrine_theme::{color, icons, number};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct DockAction {
    pub open_camera_settings: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Free,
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
    /// Camera upright lock and zoom/dolly preferences (saved by the app).
    pub camera_settings: camera_settings::CameraSettings,
    /// Gamepad stick/trigger mapping, inversion, speed, and deadzone preferences (saved by the app).
    pub gamepad_settings: GamepadSettings,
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
    /// Whether Game mode currently holds a cursor grab for active viewport look.
    game_look_grabbed: bool,
    error: Option<String>,
}

impl Navigation {
    pub fn new() -> Self {
        Self {
            mode: Mode::Free,
            orbit: OrbitCamera::default(),
            spin: true,
            world: World::default(),
            pads: Gamepads::new(),
            pad: PadState::default(),
            space_mouse: None,
            cap: MouseState::default(),
            cap_settings: cap_settings::CapSettings::default(),
            camera_settings: camera_settings::CameraSettings::default().sanitized(),
            gamepad_settings: GamepadSettings::default().sanitized(),
            cap_live: [0.0; 6],
            bounds: None,
            pivot: Vec3::ZERO,
            selected: None,
            locked: None,
            fly: None,
            reduce_motion: system_reduce_motion,
            collision: None,
            game_look_grabbed: false,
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

    /// Removes camera roll and levels screen up to world +Z without clearing focus lock.
    pub fn level_upright(&mut self) {
        self.fly_to(OrbitCamera::level_upright);
    }

    /// Sets Free mode's upright horizontal lock; enabling it smoothly levels any current roll.
    pub fn set_upright_lock(&mut self, locked: bool) {
        self.camera_settings.upright_lock = locked;
        if locked {
            self.level_upright();
        }
    }

    /// What the camera turns around this frame. Turntable: always the model centre (and the
    /// target follows it); Free: the locked part, else the last pivot.
    fn frame_pivot(&mut self) -> Vec3 {
        if self.mode == Mode::Turntable {
            self.orbit.target = self.focus().0;
            self.orbit.target
        } else {
            self.locked
                .map_or(self.pivot, |c| c + self.world.model_offset())
        }
    }

    /// Only Free pans; Turntable only turns.
    fn pans(&self) -> bool {
        self.mode == Mode::Free
    }

    /// The locked part's centre as drawn (with the fall offset), for the crosshair.
    pub fn locked_point(&self) -> Option<Vec3> {
        (self.mode == Mode::Free)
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

    fn set_game_cursor_grab(&mut self, grabbed: bool, ctx: &egui::Context) {
        if self.game_look_grabbed == grabbed {
            return;
        }
        self.game_look_grabbed = grabbed;
        ctx.send_viewport_cmd(ViewportCommand::CursorGrab(if grabbed {
            egui::CursorGrab::Locked
        } else {
            egui::CursorGrab::None
        }));
        ctx.send_viewport_cmd(ViewportCommand::CursorVisible(!grabbed));
    }

    pub fn set_mode(&mut self, mode: Mode, ctx: &egui::Context) {
        if mode != self.mode {
            self.locked = None;
        }
        if mode == Mode::Game {
            self.enter_game();
        }
        // Keep the cursor visible when entering or leaving Game mode so the mode dock,
        // cog settings button, and Properties inspector remain clickable; Game mode locks
        // the cursor only while dragging inside the 3D viewport.
        self.set_game_cursor_grab(false, ctx);
        ctx.send_viewport_cmd(ViewportCommand::CursorGrab(egui::CursorGrab::None));
        ctx.send_viewport_cmd(ViewportCommand::CursorVisible(true));
        if self.mode == Mode::Game && mode != Mode::Game {
            // Back to orbiting where the player was looking.
            if let Some(p) = &self.world.player {
                self.orbit
                    .set_yaw_pitch(p.yaw + std::f32::consts::PI, -p.pitch.min(0.5) + 0.3);
            }
        }
        self.mode = mode;
        ctx.request_repaint();
    }

    /// Handles input for the viewport `response` and returns the matrices to draw with.
    pub fn update(&mut self, ui: &egui::Ui, response: &Response, rect: Rect) -> View {
        let pad = self.pads.poll(&self.gamepad_settings);
        let wake = ui.ctx().clone();
        let cap = self
            .space_mouse
            .get_or_insert_with(|| SpaceMouse::start(move || wake.request_repaint()))
            .poll();
        self.update_with_devices(ui, response, rect, pad, cap)
    }

    fn update_with_devices(
        &mut self,
        ui: &egui::Ui,
        response: &Response,
        rect: Rect,
        pad: PadState,
        cap: MouseState,
    ) -> View {
        let ctx = ui.ctx().clone();
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        self.pad = pad;
        self.cap = cap;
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
                Mode::Free => Mode::Turntable,
                Mode::Turntable => Mode::Game,
                Mode::Game => Mode::Free,
            };
            self.set_mode(next, &ctx);
        }
        if self.mode != Mode::Game && cap.pressed & space_mouse::LEFT != 0 {
            self.frame_model();
        }
        let keys = |k: Key| ui.input(|i| i.key_down(k));

        if !ctx.egui_wants_keyboard_input() {
            for (key, mode) in [
                (Key::Num1, Mode::Free),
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
                self.set_mode(Mode::Free, &ctx);
            }
            if self.mode != Mode::Game && ui.input(|i| i.key_pressed(Key::F)) {
                self.frame_model();
            }
        }

        let mut input = PlayerInput::default();
        let pad_moving = self.pad.left != glam::Vec2::ZERO
            || self.pad.right != glam::Vec2::ZERO
            || self.pad.zoom != 0.0;
        match self.mode {
            Mode::Free | Mode::Turntable => {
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
                let manual =
                    response.dragged() || scrolled || arrows || cap_moving_now(&cap) || pad_moving;
                let interrupted = self.fly.is_some() && manual;
                self.interrupt_flight(manual);
                if interrupted && self.mode == Mode::Free && self.camera_settings.upright_lock {
                    self.orbit.level_upright();
                }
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
                if self.mode == Mode::Free && !self.camera_settings.upright_lock {
                    self.orbit.trackball(rotate);
                    self.orbit.orientation = space_mouse::orbit_turn(
                        self.orbit.orientation,
                        Vec3::new(motion.pitch, motion.yaw, motion.roll),
                    );
                } else {
                    if self.mode == Mode::Turntable
                        && self.spin
                        && !response.dragged()
                        && self.pad.right == glam::Vec2::ZERO
                        && !motion.turns()
                    {
                        rotate.x += 0.35 / 0.008 * dt;
                    }
                    if rotate != glam::Vec2::ZERO {
                        self.orbit.turntable(rotate);
                    }
                    if motion.yaw != 0. || motion.pitch != 0. {
                        let (yaw, pitch) = self.orbit.yaw_pitch();
                        self.orbit
                            .set_yaw_pitch(yaw + motion.yaw, pitch + motion.pitch);
                    }
                }
                let turn = self.orbit.orientation * old_orientation.inverse();
                self.orbit.orientation = old_orientation;
                self.orbit.orbit_about(pivot, turn);
                self.pivot = pivot;
                let before_pan = self.orbit.target;
                self.orbit
                    .dolly(self.camera_settings.scale_dolly(motion.forward));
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
                    let pointer_zoom =
                        ui.input(|i| i.smooth_scroll_delta.y + (i.zoom_delta() - 1.0) * 400.0);
                    zoom += self.camera_settings.scale_pointer_zoom(pointer_zoom);
                }
                if !ctx.egui_wants_keyboard_input() {
                    let key_zoom = (keys(Key::Plus) as i8 + keys(Key::Equals) as i8
                        - keys(Key::Minus) as i8) as f32
                        * 600.0
                        * dt;
                    zoom += self.camera_settings.scale_key_zoom(key_zoom);
                }
                self.orbit.zoom(zoom);
            }
            Mode::Game => {
                // Lock the cursor only while actively dragging in the 3D viewport so UI buttons
                // (including the Game sub-menu cog and Properties inspector) stay clickable.
                let looking = response.dragged() || response.is_pointer_button_down_on();
                self.set_game_cursor_grab(looking, &ctx);
                let raw_mouse = ui.input(|i| {
                    i.raw.events.iter().fold(Vec2::ZERO, |acc, e| {
                        if let egui::Event::MouseMoved(d) = e {
                            acc + *d
                        } else {
                            acc
                        }
                    })
                });
                let mouse = if looking {
                    if raw_mouse != Vec2::ZERO {
                        raw_mouse
                    } else {
                        response.drag_delta()
                    }
                } else {
                    Vec2::ZERO
                };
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

    /// Deterministic screen bounds of the two-row bottom camera dock for `viewport`.
    /// Width, height, and position are identical across all camera modes so switching modes
    /// never shifts or resizes the dock.
    pub fn dock_bounds(viewport: Rect) -> Rect {
        let s1 = number("space.1");
        let s2 = number("space.2");
        let s4 = number("space.4");
        let width = 344.0_f32.min((viewport.width() - s4).max(216.0)).round();
        // Fixed two-row height: vertical padding (4+4) + row 1 (24) + divider (5) + row 2 (24) + stroke (2).
        let height = (s1 * 2.0 + 24.0 + (s1 + 1.0) + 24.0 + 2.0).round();
        // Clear the bottom-left axis indicator and scale bar when the viewport is narrow.
        // Keep the same vertical offset in every mode so switching modes never jumps vertically.
        let bottom_offset = if viewport.width() < 680.0 {
            number("space.7") + s2
        } else {
            s4
        };
        let left = (viewport.center().x - width * 0.5).round();
        let bottom = (viewport.bottom() - bottom_offset).round();
        Rect::from_min_max(
            Pos2::new(left, bottom - height),
            Pos2::new(left + width, bottom),
        )
    }

    /// Two-row floating camera dock centered at the bottom of `viewport`: row 1 selects
    /// `Free | Turntable | Game`, and row 2 directly underneath shows contextual mode controls
    /// plus a cog settings button that opens Camera settings in the right Properties panel.
    pub fn mode_pill(&mut self, ctx: &egui::Context, viewport: Rect) -> DockAction {
        self.mode_pill_with_rect(ctx, viewport).0
    }

    pub(crate) fn mode_pill_with_rect(
        &mut self,
        ctx: &egui::Context,
        viewport: Rect,
    ) -> (DockAction, Rect) {
        let mut action = DockAction::default();
        let bounds = Self::dock_bounds(viewport);
        let pill = number("radius.pill").min(255.0) as u8;
        let dock_radius = number("radius.lg").min(255.0) as u8;
        let sub_size = number("typography.size.xs");
        let s1 = number("space.1");
        let s2 = number("space.2");
        let pad_x = s2.round() as i8;
        let pad_y = s1.round() as i8;
        let inner_w = (bounds.width() - f32::from(pad_x) * 2.0 - 2.0).max(180.0);

        let area = egui::Area::new(Id::unique("mode-pill"))
            .fixed_pos(bounds.min)
            .movable(false)
            .constrain(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(color("core.panel"))
                    .stroke((1.0, color("semantic.border")))
                    .corner_radius(dock_radius)
                    .inner_margin(egui::Margin::symmetric(pad_x, pad_y))
                    .show(ui, |ui| {
                        ui.set_min_width(inner_w);
                        ui.set_max_width(inner_w);
                        ui.spacing_mut().item_spacing.y = 0.0;

                        // Row 1: fixed equal-width mode segments so buttons never move on click.
                        let btn_w = ((inner_w - s1 * 2.0) / 3.0).floor();
                        ui.allocate_ui_with_layout(
                            Vec2::new(inner_w, 24.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = s1;
                                for (mode, label, key) in [
                                    (Mode::Free, "Free", "1"),
                                    (Mode::Turntable, "Turntable", "2"),
                                    (Mode::Game, "Game", "3"),
                                ] {
                                    let r = ui
                                        .add(
                                            egui::Button::selectable(self.mode == mode, label)
                                                .corner_radius(pill)
                                                .min_size(Vec2::new(btn_w, 22.0)),
                                        )
                                        .on_hover_text(format!("Key {key}"));
                                    if r.clicked() && self.mode != mode {
                                        self.set_mode(mode, ctx);
                                    }
                                }
                            },
                        );

                        // Hairline divider spanning the exact inner width with zero frame lag.
                        let (sep_rect, _) = ui.allocate_exact_size(
                            Vec2::new(inner_w, s1 + 1.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [
                                Pos2::new(sep_rect.left(), sep_rect.center().y),
                                Pos2::new(sep_rect.right(), sep_rect.center().y),
                            ],
                            Stroke::new(1.0, color("semantic.border")),
                        );

                        // Row 2: fixed height, right-pinned cog button, left-aligned mode controls.
                        ui.allocate_ui_with_layout(
                            Vec2::new(inner_w, 24.0),
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = s1;
                                if ui
                                    .add_sized(
                                        Vec2::new(24.0, 22.0),
                                        egui::Button::new(
                                            RichText::new(icons::GEAR)
                                                .size(number("typography.size.sm")),
                                        ),
                                    )
                                    .on_hover_text("Open Camera settings in Properties")
                                    .clicked()
                                {
                                    action.open_camera_settings = true;
                                    ctx.request_repaint();
                                }
                                ui.separator();
                                ui.with_layout(
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        let compact = inner_w < 305.0;
                                        ui.spacing_mut().item_spacing.x =
                                            if compact { s1 } else { s2 };
                                        if compact {
                                            ui.spacing_mut().icon_spacing = s1 * 0.5;
                                            ui.spacing_mut().button_padding =
                                                Vec2::new(s1, s1 * 0.5);
                                        }
                                        match self.mode {
                                            Mode::Free => {
                                                let upright_label = if compact {
                                                    "Upright"
                                                } else {
                                                    "Upright lock"
                                                };
                                                let reset_label = if compact {
                                                    "Reset"
                                                } else {
                                                    "Reset up"
                                                };
                                                let invert_label = if compact {
                                                    "Invert"
                                                } else {
                                                    "Invert zoom"
                                                };
                                                let mut upright =
                                                    self.camera_settings.upright_lock;
                                                if ui
                                                    .checkbox(
                                                        &mut upright,
                                                        RichText::new(upright_label).size(sub_size),
                                                    )
                                                    .on_hover_text(
                                                        "Keep the horizon level with world +Z",
                                                    )
                                                    .changed()
                                                {
                                                    self.set_upright_lock(upright);
                                                    ctx.request_repaint();
                                                }
                                                if ui
                                                    .button(
                                                        RichText::new(reset_label).size(sub_size),
                                                    )
                                                    .on_hover_text(
                                                        "Level the camera horizon to world +Z",
                                                    )
                                                    .clicked()
                                                {
                                                    self.level_upright();
                                                    ctx.request_repaint();
                                                }
                                                if ui
                                                    .checkbox(
                                                        &mut self.camera_settings.zoom_invert,
                                                        RichText::new(invert_label).size(sub_size),
                                                    )
                                                    .on_hover_text(
                                                        "Reverse scroll wheel and pinch zoom direction",
                                                    )
                                                    .changed()
                                                {
                                                    ctx.request_repaint();
                                                }
                                            }
                                            Mode::Turntable => {
                                                if ui
                                                    .checkbox(
                                                        &mut self.spin,
                                                        RichText::new("Spin").size(sub_size),
                                                    )
                                                    .on_hover_text("Spin the model automatically")
                                                    .changed()
                                                {
                                                    ctx.request_repaint();
                                                }
                                            }
                                            Mode::Game => {
                                                let hint = if compact {
                                                    "Drag to look"
                                                } else {
                                                    "First-person · Drag to look"
                                                };
                                                ui.label(
                                                    RichText::new(hint)
                                                        .size(sub_size)
                                                        .color(color("core.muted")),
                                                );
                                            }
                                        }
                                    },
                                );
                            },
                        );
                    });
            });
        (action, area.response.rect)
    }

    /// Crosshair and minimap while in game mode; returns the minimap rectangle when shown.
    pub fn game_overlay(&self, ctx: &egui::Context, viewport: Rect) -> Option<Rect> {
        if self.mode != Mode::Game {
            return None;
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
        let player = self.world.player.as_ref()?;
        let pad = number("space.4");
        let narrow = viewport.width() < 560.0;
        let (pivot, pos) = if narrow {
            // In Game mode the ViewCube is hidden, so top-right stays clear of the bottom dock
            // and the right Properties panel.
            (
                Align2::RIGHT_TOP,
                viewport.right_top() + Vec2::new(-pad, pad),
            )
        } else {
            (
                Align2::RIGHT_BOTTOM,
                viewport.right_bottom() - Vec2::new(pad, pad),
            )
        };
        let size = if narrow {
            112.0_f32.min((viewport.width() - pad * 2.0 - 24.0).max(72.0))
        } else {
            160.0
        };
        let resp = egui::Window::new(
            RichText::new("MAP")
                .size(number("typography.size.xs"))
                .color(line)
                .extra_letter_spacing(1.5),
        )
        .pivot(pivot)
        .fixed_pos(pos)
        .max_width(size + number("space.4"))
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.set_max_width(size);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_stroke(
                rect,
                number("radius.sm"),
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
            ui.add(
                egui::Label::new(
                    RichText::new("Drag look · WASD · Shift run · Space jump · Esc exit")
                        .size(number("typography.size.xs"))
                        .color(color("core.muted")),
                )
                .wrap(),
            );
            if let Some(e) = &self.error {
                ui.add(egui::Label::new(RichText::new(e).color(color("semantic.danger"))).wrap());
            }
        });
        resp.map(|inner| inner.response.rect)
    }
}

impl Navigation {
    /// Whether a 3D mouse is connected (directly or through its driver).
    pub fn cap_connected(&self) -> bool {
        self.cap.connected
    }

    /// Whether a game controller is connected.
    pub fn pad_connected(&self) -> bool {
        self.pad.connected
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
        nav.set_mode(Mode::Free, &ctx);
        assert_eq!(nav.locked, None);
    }

    fn run_viewport_frame(
        ctx: &egui::Context,
        nav: &mut Navigation,
        events: Vec<egui::Event>,
        pad: PadState,
        cap: MouseState,
    ) {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0));
        let raw = egui::RawInput {
            screen_rect: Some(rect),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| {
            let response = ui.interact(rect, Id::unique("test-vp"), egui::Sense::click_and_drag());
            let _ = nav.update_with_devices(ui, &response, rect, pad, cap);
        });
        out.textures_delta.clear();
    }

    fn assert_horizon_upright(cam: &OrbitCamera) {
        assert!(
            (cam.orientation * Vec3::X).z.abs() < 1e-4,
            "horizon right vector tilted: {:?}",
            cam.orientation * Vec3::X
        );
        assert!(
            (cam.orientation * Vec3::Y).z > 0.0,
            "screen up inverted: {:?}",
            cam.orientation * Vec3::Y
        );
    }

    #[test]
    fn default_free_mode_starts_with_upright_lock_on() {
        let nav = Navigation::new();
        assert_eq!(nav.mode, Mode::Free);
        assert!(nav.camera_settings.upright_lock);
        assert_horizon_upright(&nav.orbit);
    }

    #[test]
    fn upright_lock_keeps_horizon_level_across_all_inputs_and_preserves_focus_lock() {
        let scene = Scene {
            name: String::new(),
            unit_meters: 0.001,
            roots: vec![0],
            nodes: vec![Node {
                name: String::new(),
                transform: Mat4::from_translation(Vec3::new(20., 40., 10.)),
                meshes: vec![0],
                children: vec![],
            }],
            meshes: vec![Mesh {
                positions: vec![0., 0., 0., 10., 10., 10.],
                ..Default::default()
            }],
            materials: vec![],
            textures: vec![],
        };
        let ctx = egui::Context::default();
        let mut nav = Navigation::new();
        nav.reduce_motion = || true;
        nav.set_scene(&scene);
        nav.focus_part(&scene, (0, 0));
        let locked_before = nav.locked;
        assert!(locked_before.is_some());

        // Warm up interaction widget ID.
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![],
            PadState::default(),
            MouseState::default(),
        );

        // 1. Diagonal mouse drag in Free mode with upright_lock = true.
        let p0 = Pos2::new(400.0, 300.0);
        let p1 = Pos2::new(485.0, 190.0);
        let p2 = Pos2::new(340.0, 470.0);
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::PointerMoved(p0),
                egui::Event::PointerButton {
                    pos: p0,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::PointerMoved(p1)],
            PadState::default(),
            MouseState::default(),
        );
        assert_horizon_upright(&nav.orbit);
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::PointerMoved(p2),
                egui::Event::PointerButton {
                    pos: p2,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        assert_horizon_upright(&nav.orbit);

        // 2. Keyboard diagonal arrows.
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::Key {
                    key: Key::ArrowRight,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::Key {
                    key: Key::ArrowUp,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        assert_horizon_upright(&nav.orbit);
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::Key {
                    key: Key::ArrowRight,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::Key {
                    key: Key::ArrowUp,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );

        // 3. Gamepad right-stick diagonal orbit (including steep elevation clamp).
        for _ in 0..10 {
            run_viewport_frame(
                &ctx,
                &mut nav,
                vec![],
                PadState {
                    connected: true,
                    right: glam::Vec2::new(0.8, -0.9),
                    ..Default::default()
                },
                MouseState::default(),
            );
            assert_horizon_upright(&nav.orbit);
        }

        // 4. 3D mouse pitch + yaw + strong roll: roll is ignored while upright_lock is ON.
        let before_yaw = nav.orbit.yaw_pitch().0;
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![],
            PadState::default(),
            MouseState {
                connected: true,
                rotation: Vec3::new(0.5, 1.0, 0.7),
                ..Default::default()
            },
        );
        assert_horizon_upright(&nav.orbit);
        assert_ne!(nav.orbit.yaw_pitch().0, before_yaw);
        assert_eq!(nav.locked, locked_before, "focus lock preserved");
    }

    #[test]
    fn disabling_upright_lock_enables_trackball_and_spacemouse_roll() {
        let ctx = egui::Context::default();
        let mut nav = Navigation::new();
        nav.set_upright_lock(false);
        assert!(!nav.camera_settings.upright_lock);

        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![],
            PadState::default(),
            MouseState {
                connected: true,
                rotation: Vec3::new(0.0, 1.0, 0.0), // pure Ry roll
                ..Default::default()
            },
        );
        assert!(
            (nav.orbit.orientation * Vec3::X).z.abs() > 1e-3,
            "SpaceMouse roll applies when unlocked"
        );

        // Reset to upright, then roll via diagonal mouse trackball drag.
        nav.orbit.level_upright();
        let p0 = Pos2::new(300.0, 300.0);
        let p1 = Pos2::new(420.0, 210.0);
        let p2 = Pos2::new(360.0, 410.0);
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::PointerMoved(p0),
                egui::Event::PointerButton {
                    pos: p0,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::PointerMoved(p1)],
            PadState::default(),
            MouseState::default(),
        );
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::PointerMoved(p2)],
            PadState::default(),
            MouseState::default(),
        );
        assert!(
            (nav.orbit.orientation * Vec3::X).z.abs() > 1e-3,
            "trackball drag rolls when unlocked"
        );
    }

    #[test]
    fn level_upright_and_set_upright_lock_fly_or_jump_without_clearing_focus_lock() {
        let scene = Scene {
            name: String::new(),
            unit_meters: 0.001,
            roots: vec![0],
            nodes: vec![Node {
                name: String::new(),
                transform: Mat4::from_translation(Vec3::new(10., 20., 30.)),
                meshes: vec![0],
                children: vec![],
            }],
            meshes: vec![Mesh {
                positions: vec![0., 0., 0., 6., 6., 6.],
                ..Default::default()
            }],
            materials: vec![],
            textures: vec![],
        };
        let ctx = egui::Context::default();
        let mut nav = Navigation::new();
        nav.reduce_motion = || true;
        nav.set_scene(&scene);
        nav.focus_part(&scene, (0, 0));
        let locked = nav.locked;
        assert!(locked.is_some());

        // Smooth 0.4 s flight when Reduce Motion is off.
        nav.reduce_motion = || false;
        nav.set_upright_lock(false);
        nav.orbit.orientation =
            (nav.orbit.orientation * glam::Quat::from_rotation_z(1.1)).normalize();
        let rolled = nav.orbit.orientation;
        let view_dir = rolled * Vec3::Z;

        nav.level_upright();
        assert!(nav.fly.is_some());
        assert_eq!(nav.orbit.orientation, rolled, "flight starts smoothly");
        nav.advance_flight(0.2);
        let mid_roll = (nav.orbit.orientation * Vec3::X).z.abs();
        assert!(
            mid_roll > 1e-3 && mid_roll < (rolled * Vec3::X).z.abs(),
            "partially leveled midway"
        );
        nav.advance_flight(0.25);
        assert!(nav.fly.is_none());
        assert_horizon_upright(&nav.orbit);
        assert!((nav.orbit.orientation * Vec3::Z).abs_diff_eq(view_dir, 1e-4));
        assert_eq!(nav.locked, locked);

        // Re-enabling upright lock while rolled smoothly levels across idle viewport frames.
        nav.set_upright_lock(false);
        nav.orbit.orientation =
            (nav.orbit.orientation * glam::Quat::from_rotation_z(-1.4)).normalize();
        nav.set_upright_lock(true);
        assert!(nav.camera_settings.upright_lock);
        assert!(nav.fly.is_some());
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![],
            PadState::default(),
            MouseState::default(),
        );
        assert!(
            nav.fly.is_some(),
            "idle frame advances rather than snapping flight"
        );
        nav.advance_flight(0.5);
        assert!(nav.fly.is_none());
        assert_horizon_upright(&nav.orbit);
        assert_eq!(nav.locked, locked);

        // Reduce Motion enabled: jumps immediately with no flight.
        nav.reduce_motion = || true;
        nav.set_upright_lock(false);
        nav.orbit.orientation =
            (nav.orbit.orientation * glam::Quat::from_rotation_z(std::f32::consts::PI)).normalize();
        nav.set_upright_lock(true);
        assert!(nav.fly.is_none());
        assert_horizon_upright(&nav.orbit);
        assert_eq!(nav.locked, locked);
    }

    #[test]
    fn zoom_and_dolly_preferences_apply_independently_by_input_source() {
        let ctx = egui::Context::default();
        let mut nav = Navigation::new();
        let hover = vec![egui::Event::PointerMoved(Pos2::new(400.0, 300.0))];
        run_viewport_frame(
            &ctx,
            &mut nav,
            hover.clone(),
            PadState::default(),
            MouseState::default(),
        );

        // Pointer scroll: default zooms in (distance decreases); zoom_invert reverses; zoom_speed scales.
        let d0 = nav.orbit.distance;
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::PointerMoved(Pos2::new(400.0, 300.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, 50.0),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                    source: egui::MouseWheelSource::Wheel,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        let d_normal = nav.orbit.distance;
        assert!(d_normal < d0, "default positive scroll zooms in");

        nav.orbit.distance = d0;
        nav.camera_settings.zoom_invert = true;
        nav.camera_settings.zoom_speed = 2.0;
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::PointerMoved(Pos2::new(400.0, 300.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, 50.0),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                    source: egui::MouseWheelSource::Wheel,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        assert!(
            nav.orbit.distance > d0,
            "zoom_invert reverses pointer scroll"
        );
        assert!(
            (nav.orbit.distance - d0) > (d0 - d_normal),
            "zoom_speed=2 increases delta"
        );

        // Pinch zoom also reverses when zoom_invert is true.
        let d_before_pinch = nav.orbit.distance;
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::PointerMoved(Pos2::new(400.0, 300.0)),
                egui::Event::Zoom(1.2),
            ],
            PadState::default(),
            MouseState::default(),
        );
        assert!(
            nav.orbit.distance > d_before_pinch,
            "zoom_invert reverses pinch zoom"
        );

        // Keyboard '+' and '-' stay semantic zoom in/out even while zoom_invert is true.
        // Move pointer off viewport first so residual smooth_scroll_delta does not mix in.
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::PointerGone],
            PadState::default(),
            MouseState::default(),
        );
        let d_before_key = nav.orbit.distance;
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::Key {
                key: Key::Plus,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            PadState::default(),
            MouseState::default(),
        );
        assert!(
            nav.orbit.distance < d_before_key,
            "'+' key still zooms in semantically"
        );
        let d_after_plus = nav.orbit.distance;
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::Key {
                    key: Key::Plus,
                    physical_key: None,
                    pressed: false,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::Key {
                    key: Key::Minus,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        assert!(
            nav.orbit.distance > d_after_plus,
            "'-' key still zooms out semantically"
        );
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::Key {
                key: Key::Minus,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            PadState::default(),
            MouseState::default(),
        );

        // Gamepad trigger zoom uses GamepadSettings::invert_zoom independently of camera_settings.zoom_invert.
        let d_before_pad = nav.orbit.distance;
        let (_, _, z_pos) = nav
            .gamepad_settings
            .apply(glam::Vec2::ZERO, glam::Vec2::ZERO, 0.5);
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![],
            PadState {
                connected: true,
                zoom: z_pos,
                ..Default::default()
            },
            MouseState::default(),
        );
        assert!(
            nav.orbit.distance < d_before_pad,
            "gamepad trigger zoom unaffected by pointer zoom_invert"
        );

        // 3D mouse forward dolly honors dolly_invert and dolly_speed.
        let d_before_dolly = nav.orbit.distance;
        nav.camera_settings.dolly_invert = true;
        nav.camera_settings.dolly_speed = 2.0;
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![],
            PadState::default(),
            MouseState {
                connected: true,
                translation: Vec3::new(0.0, -1.0, 0.0), // push cap away = natural forward
                ..Default::default()
            },
        );
        assert!(
            nav.orbit.distance > d_before_dolly,
            "dolly_invert backs camera away on forward cap push"
        );
    }

    #[test]
    fn mode_dock_renders_tight_bounds_for_all_modes_and_widths() {
        let ctx = egui::Context::default();
        vitrine_theme::apply(&ctx);
        let mut nav = Navigation::new();
        for viewport in [
            Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0)),
            Rect::from_min_size(Pos2::new(260.0, 92.0), Vec2::new(260.0, 384.0)),
        ] {
            let mut rects = Vec::new();
            for mode in [Mode::Free, Mode::Turntable, Mode::Game] {
                nav.mode = mode;
                let mut rect = Rect::NOTHING;
                for _ in 0..2 {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(1200.0, 800.0),
                        )),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(raw, |_| {
                        let (act, r) = nav.mode_pill_with_rect(&ctx, viewport);
                        assert!(!act.open_camera_settings);
                        rect = r;
                    });
                    out.textures_delta.clear();
                }
                assert!(
                    rect.width() <= viewport.width() && rect.width() < 360.0,
                    "mode {mode:?} dock width {} in viewport {viewport:?}",
                    rect.width()
                );
                assert!(
                    rect.height() < 68.0,
                    "mode {mode:?} dock must stay strictly two rows, got height {}",
                    rect.height()
                );
                assert!(viewport.contains_rect(rect.shrink(1.0)));
                rects.push(rect);
            }
            assert_eq!(
                rects[0], rects[1],
                "Free and Turntable dock rects must match identically (zero jumping)"
            );
            assert_eq!(
                rects[0], rects[2],
                "Free and Game dock rects must match identically (zero jumping)"
            );
        }
    }

    #[test]
    fn mode_dock_clicks_switch_mode_immediately_on_first_click() {
        let ctx = egui::Context::default();
        vitrine_theme::apply(&ctx);
        let mut nav = Navigation::new();
        let viewport = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let bounds = Navigation::dock_bounds(viewport);
        // Two warm-up frames complete egui::Area's initial sizing pass.
        for _ in 0..2 {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(viewport),
                    ..Default::default()
                },
                |_| {
                    nav.mode_pill(&ctx, viewport);
                },
            );
            out.textures_delta.clear();
        }

        let row1_y = bounds.top() + 16.0;
        let targets = [
            (Mode::Turntable, bounds.center().x),
            (Mode::Game, bounds.right() - bounds.width() / 6.0),
            (Mode::Free, bounds.left() + bounds.width() / 6.0),
        ];
        for (expected, x) in targets {
            let pos = Pos2::new(x, row1_y);
            for pressed in [true, false] {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(viewport),
                        events: vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                        ..Default::default()
                    },
                    |_| {
                        nav.mode_pill(&ctx, viewport);
                    },
                );
                out.textures_delta.clear();
            }
            assert_eq!(
                nav.mode, expected,
                "single click must switch mode immediately to {expected:?}"
            );
        }
    }

    #[test]
    fn interrupting_upright_lock_flight_levels_immediately() {
        let ctx = egui::Context::default();
        let mut nav = Navigation::new();
        nav.reduce_motion = || false;
        nav.camera_settings.upright_lock = false;
        nav.orbit.set_yaw_pitch(0.4, 0.3);
        nav.orbit.orientation =
            (nav.orbit.orientation * glam::Quat::from_rotation_z(0.9)).normalize();
        assert!((nav.orbit.orientation * Vec3::X).z.abs() > 0.2);

        nav.set_upright_lock(true);
        assert!(nav.fly.is_some());
        nav.advance_flight(0.1);
        assert!((nav.orbit.orientation * Vec3::X).z.abs() > 0.1);

        // Warm up viewport hover state, then interrupt mid-flight with a manual scroll event.
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::PointerMoved(Pos2::new(400.0, 300.0))],
            PadState::default(),
            MouseState::default(),
        );
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::PointerMoved(Pos2::new(400.0, 300.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, 10.0),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                    source: egui::MouseWheelSource::Wheel,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        assert!(nav.fly.is_none());
        assert!(
            (nav.orbit.orientation * Vec3::X).z.abs() < 1e-4
                && (nav.orbit.orientation * Vec3::Y).z > 0.0,
            "interrupted upright-lock flight must leave camera strictly upright"
        );
    }

    #[test]
    fn game_mode_keeps_cursor_unlocked_for_cog_click_until_viewport_drag() {
        let ctx = egui::Context::default();
        vitrine_theme::apply(&ctx);
        let mut nav = Navigation::new();
        nav.set_mode(Mode::Game, &ctx);
        assert!(
            !nav.game_look_grabbed,
            "entering Game mode must not trap cursor before viewport drag"
        );

        let viewport = Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 600.0));
        // Layout the dock first to find the cog button position (row 2 is centered in the dock).
        let mut dock_rect = Rect::NOTHING;
        for _ in 0..3 {
            let raw = egui::RawInput {
                screen_rect: Some(viewport),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |_| {
                dock_rect = nav.mode_pill_with_rect(&ctx, viewport).1;
            });
            out.textures_delta.clear();
        }
        // Scan row 2 right-to-center to verify the cog button receives a real pointer click.
        let y = dock_rect.bottom() - 14.0;
        let mut opened = false;
        for offset in (10..=((dock_rect.width() * 0.5) as i32)).step_by(6) {
            let pos = Pos2::new(dock_rect.right() - offset as f32, y);
            for pressed in [true, false] {
                let raw = egui::RawInput {
                    screen_rect: Some(viewport),
                    events: vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                };
                let mut out = ctx.run_ui(raw, |_| {
                    opened |= nav.mode_pill(&ctx, viewport).open_camera_settings;
                });
                out.textures_delta.clear();
            }
            if opened {
                break;
            }
        }
        assert!(opened, "cog button in Game mode sub-menu must be clickable");

        // Warm up the viewport rect, then press and drag to verify cursor grab and first-person look.
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::PointerMoved(Pos2::new(300.0, 200.0))],
            PadState::default(),
            MouseState::default(),
        );
        let yaw_before = nav.world.player.as_ref().expect("player spawned").yaw;
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![
                egui::Event::PointerMoved(Pos2::new(300.0, 200.0)),
                egui::Event::PointerButton {
                    pos: Pos2::new(300.0, 200.0),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            PadState::default(),
            MouseState::default(),
        );
        assert!(nav.game_look_grabbed);
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::PointerMoved(Pos2::new(340.0, 200.0))],
            PadState::default(),
            MouseState::default(),
        );
        let yaw_after = nav.world.player.as_ref().expect("player spawned").yaw;
        assert!(
            (yaw_after - yaw_before).abs() > 1e-3,
            "dragging in Game viewport must rotate player yaw"
        );
        run_viewport_frame(
            &ctx,
            &mut nav,
            vec![egui::Event::PointerButton {
                pos: Pos2::new(340.0, 200.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            PadState::default(),
            MouseState::default(),
        );
        assert!(!nav.game_look_grabbed);
    }
}
