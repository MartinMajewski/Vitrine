use eframe::egui::{
    self, Align2, Color32, Frame, Id, Key, KeyboardShortcut, Modifiers, RichText, Sense, Vec2,
};
use eframe::egui_wgpu::RenderState;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use vitrine_plugin_host::PluginHost;
use vitrine_render::{Colors, OrbitCamera, ViewportCallback, ViewportRenderer};
use vitrine_scene::Scene;
use vitrine_theme::color;

const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
const EXPORT: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Vitrine")
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([800.0, 500.0])
            .with_drag_and_drop(true),
        renderer: eframe::Renderer::Wgpu,
        depth_buffer: vitrine_render::DEPTH_BITS,
        ..Default::default()
    };
    eframe::run_native(
        "Vitrine",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum CameraMode {
    Orbit,
    Turntable,
    Game,
}

/// Result of a background job.
enum Done {
    Loaded(Box<Scene>, String),
    Saved(String),
    Failed(String),
}

struct App {
    render_state: RenderState,
    host: Result<PluginHost, String>,
    camera: OrbitCamera,
    mode: CameraMode,
    colors: Colors,
    scene: Option<(Scene, String, usize)>,
    job: Option<(String, Receiver<Done>)>,
    message: Option<(String, bool)>,
}

fn rgba(c: Color32) -> [f32; 4] {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    [r, g, b, a].map(|x| x as f32 / 255.0)
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        vitrine_theme::apply(&cc.egui_ctx);
        let render_state = cc
            .wgpu_render_state
            .clone()
            .expect("eframe runs with the wgpu renderer");
        ViewportRenderer::install(&render_state);
        let mut app = Self {
            render_state,
            host: PluginHost::with_builtins(),
            camera: OrbitCamera::default(),
            mode: CameraMode::Orbit,
            colors: Colors {
                bg: rgba(color("viewport.background")),
                grid_minor: rgba(color("viewport.grid-minor")),
                grid_major: rgba(color("viewport.grid-major")),
                axis_x: rgba(color("viewport.axis-x")),
                axis_y: rgba(color("viewport.axis-y")),
                model: rgba(color("viewport.model")),
            },
            scene: None,
            job: None,
            message: None,
        };
        // `vitrine model.stl` opens a file at launch.
        if let Some(path) = std::env::args_os().nth(1) {
            app.open(path.into());
        }
        app
    }

    fn extensions(&self, export: bool) -> Vec<String> {
        let Ok(host) = &self.host else {
            return Vec::new();
        };
        host.plugins()
            .iter()
            .filter(|p| {
                if export {
                    p.info.can_export
                } else {
                    p.info.can_import
                }
            })
            .flat_map(|p| p.info.extensions.clone())
            .collect()
    }

    fn open_dialog(&mut self) {
        let exts = self.extensions(false);
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("3D models", &exts)
            .pick_file()
        {
            self.open(path);
        }
    }

    fn open(&mut self, path: PathBuf) {
        let Ok(host) = self.host.clone() else { return };
        let name = file_name(&path);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let done = match std::fs::read(&path) {
                Err(e) => Done::Failed(format!("Can't read {}: {e}", file_name(&path))),
                Ok(bytes) => match host.import(&bytes, &file_name(&path), path.parent()) {
                    Ok(scene) => Done::Loaded(Box::new(scene), file_name(&path)),
                    Err(e) => Done::Failed(e),
                },
            };
            let _ = tx.send(done);
        });
        self.job = Some((format!("Opening {name}…"), rx));
    }

    fn export_dialog(&mut self) {
        let (Ok(host), Some((scene, name, _))) = (self.host.clone(), &self.scene) else {
            return;
        };
        let mut dialog = rfd::FileDialog::new().set_file_name(
            Path::new(name)
                .file_stem()
                .map_or("model".into(), |s| s.to_string_lossy()),
        );
        for p in host.plugins().iter().filter(|p| p.info.can_export) {
            dialog = dialog.add_filter(&p.info.name, &p.info.extensions);
        }
        let Some(path) = dialog.save_file() else {
            return;
        };
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let scene = scene.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let done = match host.export(&scene, &ext).and_then(|bytes| {
                std::fs::write(&path, bytes)
                    .map_err(|e| format!("Can't write {}: {e}", file_name(&path)))
            }) {
                Ok(()) => Done::Saved(format!("Saved {}", file_name(&path))),
                Err(e) => Done::Failed(e),
            };
            let _ = tx.send(done);
        });
        self.job = Some(("Exporting…".into(), rx));
    }

    fn poll_job(&mut self, ctx: &egui::Context) {
        let Some((_, rx)) = &self.job else { return };
        let Ok(done) = rx.try_recv() else {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
            return;
        };
        self.job = None;
        match done {
            Done::Loaded(scene, name) => {
                ViewportRenderer::set_scene(&self.render_state, &scene, self.colors.model);
                if let Some((lo, hi)) = scene.bounds() {
                    self.camera.frame(
                        glam::Vec3::from(lo.to_array()),
                        glam::Vec3::from(hi.to_array()),
                    );
                }
                let tris = scene.triangle_count();
                self.scene = Some((*scene, name, tris));
                self.message = None;
            }
            Done::Saved(msg) => self.message = Some((msg, false)),
            Done::Failed(msg) => self.message = Some((msg, true)),
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_shortcut(&OPEN)) {
            self.open_dialog();
        }
        if ctx.input_mut(|i| i.consume_shortcut(&EXPORT)) {
            self.export_dialog();
        }
        let dropped = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped {
            self.open(path);
        }
    }

    fn viewport(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let response = ui.interact(rect, Id::unique("viewport"), Sense::click_and_drag());
        let d = response.drag_delta();
        let delta = glam::vec2(d.x, d.y);
        if response.dragged_by(egui::PointerButton::Primary) {
            self.camera.orbit(delta);
        } else if response.dragged_by(egui::PointerButton::Secondary)
            || response.dragged_by(egui::PointerButton::Middle)
        {
            self.camera.pan(delta, rect.height());
        }
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y + (i.zoom_delta() - 1.0) * 400.0);
            self.camera.zoom(scroll);
        }
        let callback = ViewportCallback {
            camera: self.camera.clone(),
            aspect: rect.width() / rect.height(),
            colors: self.colors,
        };
        ui.painter()
            .add(eframe::egui_wgpu::Callback::new_paint_callback(
                rect, callback,
            ));
    }

    fn panels(&mut self, ctx: &egui::Context) {
        let eyebrow = |t: &str| {
            RichText::new(t.to_uppercase())
                .size(11.0)
                .color(color("core.line"))
                .extra_letter_spacing(1.5)
        };
        let muted = |t: &str| RichText::new(t).color(color("core.muted"));
        egui::Window::new(eyebrow("Scene"))
            .anchor(Align2::LEFT_TOP, [12.0, 12.0])
            .default_width(260.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .button("Open…")
                        .on_hover_text(ctx.format_shortcut(&OPEN))
                        .clicked()
                    {
                        self.open_dialog();
                    }
                    if self.scene.is_some()
                        && ui
                            .button("Export…")
                            .on_hover_text(ctx.format_shortcut(&EXPORT))
                            .clicked()
                    {
                        self.export_dialog();
                    }
                });
                ui.add_space(4.0);
                if let Err(e) = &self.host {
                    ui.label(
                        RichText::new(format!("Plug-ins failed to load: {e}"))
                            .color(color("semantic.danger")),
                    );
                }
                match &self.scene {
                    Some((_, name, tris)) => {
                        ui.label(RichText::new(name).strong());
                        ui.label(muted(&format!("{tris} triangles")));
                    }
                    None => {
                        ui.label(muted("Open a model or drop one here."));
                    }
                }
                if let Some((what, _)) = &self.job {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(muted(what));
                    });
                }
                if let Some((msg, is_error)) = &self.message {
                    ui.label(RichText::new(msg).color(color(if *is_error {
                        "semantic.danger"
                    } else {
                        "semantic.success"
                    })));
                }
            });
        egui::Window::new(eyebrow("Look"))
            .anchor(Align2::RIGHT_TOP, [-12.0, 12.0])
            .default_width(260.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(muted(
                    "Lighting, sky and display modes arrive with features 007 and 008.",
                ));
            });
    }

    fn mode_pill(&mut self, ctx: &egui::Context) {
        egui::Area::new(Id::unique("mode-pill"))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -16.0])
            .show(ctx, |ui| {
                Frame::new()
                    .fill(color("core.panel"))
                    .stroke((1.0, color("semantic.border")))
                    .corner_radius(number_u8("radius.pill"))
                    .inner_margin(Vec2::new(4.0, 4.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (mode, label) in [
                                (CameraMode::Orbit, "Orbit"),
                                (CameraMode::Turntable, "Turntable"),
                                (CameraMode::Game, "Game"),
                            ] {
                                let available = mode == CameraMode::Orbit;
                                let r = ui.add_enabled(
                                    available,
                                    egui::Button::selectable(self.mode == mode, label)
                                        .corner_radius(number_u8("radius.pill")),
                                );
                                if r.clicked() {
                                    self.mode = mode;
                                }
                                r.on_disabled_hover_text("Arrives with feature 005");
                            }
                        });
                    });
            });
    }

    fn status(&self, ctx: &egui::Context) {
        let dt = ctx.input(|i| i.stable_dt).max(1e-4);
        egui::Area::new(Id::unique("status"))
            .anchor(Align2::RIGHT_BOTTOM, [-16.0, -16.0])
            .interactable(false)
            .show(ctx, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("{:.0} fps", 1.0 / dt))
                            .monospace()
                            .size(11.0)
                            .color(color("ramp.graphite.600")),
                    )
                    .extend(),
                );
            });
    }
}

fn number_u8(path: &str) -> u8 {
    vitrine_theme::number(path).min(255.0) as u8
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_input(&ctx);
        self.poll_job(&ctx);
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| self.viewport(ui));
        self.panels(&ctx);
        self.mode_pill(&ctx);
        self.status(&ctx);
    }
}
