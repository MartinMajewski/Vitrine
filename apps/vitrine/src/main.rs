use eframe::egui::{self, Align2, Color32, Frame, Id, RichText, Sense, Vec2};
use vitrine_render::{GridColors, GridPipeline, OrbitCamera, ViewportCallback};
use vitrine_theme::color;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Vitrine")
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([800.0, 500.0]),
        renderer: eframe::Renderer::Wgpu,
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

struct App {
    camera: OrbitCamera,
    mode: CameraMode,
    grid_colors: GridColors,
}

fn rgba(c: Color32) -> [f32; 4] {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    [r, g, b, a].map(|x| x as f32 / 255.0)
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        vitrine_theme::apply(&cc.egui_ctx);
        let rs = cc
            .wgpu_render_state
            .as_ref()
            .expect("eframe runs with the wgpu renderer");
        let grid = GridPipeline::new(&rs.device, rs.target_format);
        rs.renderer.write().callback_resources.insert(grid);
        Self {
            camera: OrbitCamera::default(),
            mode: CameraMode::Orbit,
            grid_colors: GridColors {
                bg: rgba(color("viewport.background")),
                minor: rgba(color("viewport.grid-minor")),
                major: rgba(color("viewport.grid-major")),
                axis_x: rgba(color("viewport.axis-x")),
                axis_y: rgba(color("viewport.axis-y")),
            },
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
            colors: self.grid_colors,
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
        egui::Window::new(eyebrow("Scene"))
            .anchor(Align2::LEFT_TOP, [12.0, 12.0])
            .default_width(240.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("Open a model to see its parts, materials and textures here.")
                        .color(color("core.muted")),
                );
            });
        egui::Window::new(eyebrow("Look"))
            .anchor(Align2::RIGHT_TOP, [-12.0, 12.0])
            .default_width(260.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(
                        "Lighting, sky and display modes arrive with features 007 and 008.",
                    )
                    .color(color("core.muted")),
                );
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
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| self.viewport(ui));
        self.panels(&ctx);
        self.mode_pill(&ctx);
        self.status(&ctx);
    }
}
