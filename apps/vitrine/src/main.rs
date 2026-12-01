use eframe::egui::{self, Align2, Color32, Frame, Id, RichText, Sense};
use eframe::egui_wgpu::RenderState;
use navigation::Navigation;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use vitrine_plugin_host::PluginHost;
use vitrine_render::{Colors, ViewportCallback, ViewportRenderer};
use vitrine_scene::Scene;
use vitrine_theme::color;

mod gamepad;
mod look;
#[cfg(target_os = "macos")]
mod menu;
mod navigation;
#[cfg(target_os = "macos")]
mod open_documents;
mod ribbon;
mod scale;
mod scene_tree;
mod selection;
mod settings;
mod view_cube;

/// v2: axes carry an action (006 User Story 5); v1 settings fall back to the defaults once.
const CAP_SETTINGS_KEY: &str = "cap_settings.v2";
const DISABLED_PLUGINS_KEY: &str = "plugins.disabled.v1";
const STATS_KEY: &str = "stats.v1";
const RECENT_KEY: &str = "recent.v1";
/// [Scene, Look] panel visibility.
const PANELS_KEY: &str = "panels.v1";

/// egui's default device, plus line drawing for wireframe when the GPU has it (Metal does).
fn wireframe_capable_wgpu() -> eframe::egui_wgpu::WgpuConfiguration {
    use eframe::egui_wgpu::{WgpuSetup, WgpuSetupCreateNew, wgpu};
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    let base = setup.device_descriptor.clone();
    setup.device_descriptor = std::sync::Arc::new(move |adapter| {
        let mut desc = base(adapter);
        desc.required_features |= adapter.features() & wgpu::Features::POLYGON_MODE_LINE;
        // The adapter's real limits (Apple silicon: 16K textures, multi-GB buffers), not wgpu's
        // portable defaults (8K, 256 MiB), which large scans exceed.
        desc.required_limits = adapter.limits();
        desc
    });
    eframe::egui_wgpu::WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Vitrine")
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([800.0, 500.0])
            .with_drag_and_drop(true),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: wireframe_capable_wgpu(),
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    open_documents::install();
    eframe::run_native(
        "Vitrine",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

/// Result of a background job.
enum Done {
    Loaded(
        Box<Scene>,
        PathBuf,
        Vec<Option<vitrine_render::DecodedTexture>>,
    ),
    /// Export bytes ready; `clashes` are related files that exist with other content.
    Exported(PathBuf, Box<vitrine_plugin_host::Exported>, Vec<String>),
    /// A save finished; the path becomes the open document.
    Saved(PathBuf),
    Failed(String),
}

struct App {
    render_state: RenderState,
    host: Result<PluginHost, String>,
    nav: Navigation,
    settings_open: bool,
    show_shortcuts: bool,
    /// Scene and Look panels shown.
    panels: [bool; 2],
    /// Recently opened models, newest first.
    recent: Vec<PathBuf>,
    #[cfg(target_os = "macos")]
    menu: menu::Bar,
    plugin_notes: Vec<String>,
    stats: bool,
    /// Vertices, parts and textures of the open model.
    model_stats: [usize; 3],
    /// Decoded textures of the open model, kept for re-uploads after a reorientation.
    textures: Vec<Option<vitrine_render::DecodedTexture>>,
    /// The file's own root transforms, for Up Axis (absolute) and Reset Orientation.
    original_roots: Vec<glam::Mat4>,
    tree: scene_tree::SceneTree,
    lighting: vitrine_render::Lighting,
    display: vitrine_render::Display,
    wireframe_supported: bool,
    /// Major grid spacing in mm; follows the zoom, held while in Game mode.
    grid_step: f32,
    colors: Colors,
    /// The open model, its file and its triangle count.
    scene: Option<(Scene, PathBuf, usize)>,
    job: Option<(String, Receiver<Done>)>,
    message: Option<(String, bool)>,
}

fn rgba(c: Color32) -> [f32; 4] {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    [r, g, b, a].map(|x| x as f32 / 255.0)
}

/// Name and extensions of each plug-in that can write and is turned on.
fn export_formats(host: &PluginHost) -> Vec<(String, Vec<String>)> {
    host.plugins()
        .iter()
        .filter(|p| p.info.can_export && host.is_enabled(&p.info.id))
        .map(|p| (p.info.name.clone(), p.info.extensions.clone()))
        .collect()
}

/// Whether `path`'s extension is one of `exts` (ignoring case).
fn writable(path: &Path, exts: &[String]) -> bool {
    path.extension()
        .is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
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
        #[cfg(target_os = "macos")]
        open_documents::set_ui(&cc.egui_ctx);
        let render_state = cc
            .wgpu_render_state
            .clone()
            .expect("eframe runs with the wgpu renderer");
        ViewportRenderer::install(&render_state);
        let wireframe_supported = render_state
            .renderer
            .read()
            .callback_resources
            .get::<ViewportRenderer>()
            .is_some_and(ViewportRenderer::supports_wireframe);
        let mut app = Self {
            render_state,
            host: PluginHost::with_builtins(),
            nav: Navigation::new(),
            settings_open: false,
            show_shortcuts: false,
            panels: [true; 2],
            recent: Vec::new(),
            #[cfg(target_os = "macos")]
            menu: menu::Bar::new(&cc.egui_ctx),
            plugin_notes: Vec::new(),
            stats: false,
            model_stats: [0; 3],
            textures: Vec::new(),
            original_roots: Vec::new(),
            tree: scene_tree::SceneTree::new(),
            lighting: vitrine_render::Lighting::default(),
            display: vitrine_render::Display::Textured,
            wireframe_supported,
            grid_step: 100.0,
            colors: Colors {
                bg: rgba(color("viewport.background")),
                grid_minor: rgba(color("viewport.grid-minor")),
                grid_major: rgba(color("viewport.grid-major")),
                axis_x: rgba(color("viewport.axis-x")),
                axis_y: rgba(color("viewport.axis-y")),
                model: rgba(color("viewport.model")),
                ground: rgba(color("viewport.ground")),
                wireframe: rgba(color("viewport.wireframe")),
                selection: rgba(color("viewport.selection")),
            },
            scene: None,
            job: None,
            message: None,
        };
        // `vitrine model.stl` opens a file at launch.
        // Unreadable or missing settings fall back to the defaults.
        if let Some(saved) = cc
            .storage
            .and_then(|st| eframe::get_value(st, CAP_SETTINGS_KEY))
        {
            app.nav.cap_settings = saved;
        }
        app.stats = cc
            .storage
            .and_then(|st| eframe::get_value(st, STATS_KEY))
            .unwrap_or(false);
        if let Some(st) = cc.storage {
            app.panels = eframe::get_value(st, PANELS_KEY).unwrap_or([true; 2]);
            let recent: Vec<PathBuf> = eframe::get_value(st, RECENT_KEY).unwrap_or_default();
            app.recent = recent.into_iter().filter(|p| p.exists()).collect();
        }
        let disabled: Vec<String> = cc
            .storage
            .and_then(|st| eframe::get_value(st, DISABLED_PLUGINS_KEY))
            .unwrap_or_default();
        if let Ok(host) = &mut app.host {
            if let Some(dir) = settings::plugin_dir() {
                for (path, why) in host.load_dir(&dir) {
                    app.plugin_notes
                        .push(format!("Skipped {}: {why}", path.display()));
                }
            }
            for id in &disabled {
                host.set_enabled(id, false);
            }
        }
        if let Some(path) = std::env::args_os().nth(1) {
            app.open(path.into());
        }
        app
    }

    fn open_dialog(&mut self) {
        let Ok(host) = &self.host else { return };
        let exts: Vec<String> = host
            .plugins()
            .iter()
            .filter(|p| p.info.can_import && host.is_enabled(&p.info.id))
            .flat_map(|p| p.info.extensions.clone())
            .collect();
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("3D models", &exts)
            .pick_file()
        {
            self.open(path);
        }
    }

    fn open(&mut self, path: PathBuf) {
        // One job at a time: a second would replace the first and drop its result.
        if self.job.is_some() {
            return;
        }
        let Ok(host) = self.host.clone() else { return };
        let name = file_name(&path);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let done = match std::fs::read(&path) {
                Err(e) => Done::Failed(format!("Can't read {}: {e}", file_name(&path))),
                Ok(bytes) => match host.import(&bytes, &file_name(&path), path.parent()) {
                    Ok(scene) => {
                        let textures = vitrine_render::decode_textures(&scene);
                        Done::Loaded(Box::new(scene), path, textures)
                    }
                    Err(e) => Done::Failed(e),
                },
            };
            let _ = tx.send(done);
        });
        self.job = Some((format!("Opening {name}…"), rx));
    }

    /// Writes the open model back to its own file, in its own format; Save As when that
    /// format can't be written.
    fn save(&mut self) {
        let (Ok(host), Some((_, path, _))) = (&self.host, &self.scene) else {
            return;
        };
        let exts: Vec<String> = export_formats(host).into_iter().flat_map(|f| f.1).collect();
        if writable(path, &exts) {
            self.save_to(path.clone());
        } else {
            self.save_as();
        }
    }

    fn save_as(&mut self) {
        if self.job.is_some() {
            return;
        }
        let (Ok(host), Some((_, path, _))) = (&self.host, &self.scene) else {
            return;
        };
        let mut dialog = rfd::FileDialog::new().set_file_name(
            path.file_stem()
                .map_or("model".into(), |s| s.to_string_lossy()),
        );
        if let Some(dir) = path.parent() {
            dialog = dialog.set_directory(dir);
        }
        for (name, exts) in export_formats(host) {
            dialog = dialog.add_filter(name, &exts);
        }
        if let Some(path) = dialog.save_file() {
            self.save_to(path);
        }
    }

    fn save_to(&mut self, path: PathBuf) {
        if self.job.is_some() {
            return;
        }
        let (Ok(host), Some((scene, _, _))) = (self.host.clone(), &self.scene) else {
            return;
        };
        let scene = scene.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let done = match host.export(&scene, &file_name(&path)) {
                Ok(out) => {
                    let dir = path.parent().unwrap_or(Path::new("."));
                    let clashes = out
                        .related
                        .iter()
                        .filter(|(n, d)| std::fs::read(dir.join(n)).is_ok_and(|old| old != *d))
                        .map(|(n, _)| n.clone())
                        .collect();
                    Done::Exported(path, Box::new(out), clashes)
                }
                Err(e) => Done::Failed(e),
            };
            let _ = tx.send(done);
        });
        self.job = Some(("Saving…".into(), rx));
    }

    /// Writes an export and its related files, after asking before replacing different ones.
    fn write_export(
        &mut self,
        path: PathBuf,
        out: vitrine_plugin_host::Exported,
        clashes: &[String],
    ) {
        if !clashes.is_empty() {
            let replace = rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Warning)
                .set_title("Replace files?")
                .set_description(format!(
                    "Saving {} also writes {} beside it, replacing the existing file{}.",
                    file_name(&path),
                    clashes.join(", "),
                    if clashes.len() == 1 { "" } else { "s" }
                ))
                .set_buttons(rfd::MessageButtons::OkCancelCustom(
                    "Replace".into(),
                    "Cancel".into(),
                ))
                .show();
            let yes = match replace {
                rfd::MessageDialogResult::Ok => true,
                rfd::MessageDialogResult::Custom(label) => label == "Replace",
                _ => false,
            };
            if !yes {
                self.message = Some(("Save cancelled".into(), false));
                return;
            }
        }
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let dir = path.parent().unwrap_or(Path::new(".")).to_path_buf();
            let done = std::iter::once((path.clone(), &out.data))
                .chain(out.related.iter().map(|(n, d)| (dir.join(n), d)))
                .try_for_each(|(p, d)| {
                    std::fs::write(&p, d).map_err(|e| format!("Can't write {}: {e}", file_name(&p)))
                })
                .map_or_else(Done::Failed, |()| Done::Saved(path));
            let _ = tx.send(done);
        });
        self.job = Some(("Saving…".into(), rx));
    }

    fn poll_job(&mut self, ctx: &egui::Context) {
        let Some((_, rx)) = &self.job else { return };
        let Ok(done) = rx.try_recv() else {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
            return;
        };
        self.job = None;
        match done {
            Done::Loaded(scene, path, textures) => {
                self.recent = menu::push_recent(&self.recent, &path, Path::exists);
                ViewportRenderer::set_scene(
                    &self.render_state,
                    &scene,
                    &textures,
                    self.colors.model,
                );
                self.nav.set_scene(&scene);
                self.tree = scene_tree::SceneTree::new();
                self.original_roots = scene
                    .roots
                    .iter()
                    .map(|&r| scene.nodes[r as usize].transform)
                    .collect();
                self.textures = textures;
                let tris = scene.triangle_count();
                let placed = scene.placed();
                self.model_stats = [
                    placed.iter().map(|p| p.mesh.vertex_count()).sum(),
                    placed.len(),
                    scene.textures.len(),
                ];
                self.scene = Some((*scene, path, tris));
                self.message = None;
            }
            Done::Exported(path, out, clashes) => self.write_export(path, *out, &clashes),
            Done::Saved(path) => {
                self.message = Some((format!("Saved {}", file_name(&path)), false));
                if let Some((_, open, _)) = &mut self.scene {
                    *open = path;
                }
            }
            Done::Failed(msg) => self.message = Some((msg, true)),
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        // Files from Finder: one model at a time, so the last one wins; wait while a job runs.
        #[cfg(target_os = "macos")]
        if self.job.is_none()
            && let Some(path) = open_documents::take().pop()
        {
            self.open(path.into());
        }
        #[cfg(target_os = "macos")]
        for action in self.menu.actions() {
            self.menu_action(action, ctx);
        }
        let dropped = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped {
            self.open(path);
        }
    }

    fn viewport(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let cube_rect = view_cube::bounds(rect);
        let cube_visible = self.nav.mode != navigation::Mode::Game;
        let over_cube = cube_visible
            && ui.input(|i| {
                i.pointer
                    .latest_pos()
                    .is_some_and(|p| cube_rect.contains(p))
            });
        self.nav.select_part(self.tree.parts.selected);
        let mut response = ui.interact(rect, Id::unique("viewport"), Sense::click_and_drag());
        if over_cube {
            response = ui.interact(
                egui::Rect::NOTHING,
                Id::unique("viewport-blocked"),
                Sense::hover(),
            );
        }
        let v = self.nav.update(ui, &response, rect);
        // A right-click picks too, so its context menu acts on the part under the pointer.
        if (response.clicked() || response.secondary_clicked())
            && self.nav.mode != navigation::Mode::Game
            && let (Some(p), Some((scene, _, _))) = (
                response
                    .interact_pointer_pos()
                    .or_else(|| ui.input(|i| i.pointer.latest_pos())),
                &self.scene,
            )
        {
            // Ray through the clicked pixel, in scene space (the model's fall offset undone).
            let ndc = glam::vec2(
                (p.x - rect.left()) / rect.width() * 2.0 - 1.0,
                1.0 - (p.y - rect.top()) / rect.height() * 2.0,
            );
            let (near, dir) = selection::ray(v.proj * v.view * v.model, ndc);
            let key = selection::pick(scene, near, dir, &self.tree.parts);
            self.tree.pick(key);
            if let Some(key) = key
                && response.double_clicked()
                && self.nav.mode == navigation::Mode::Orbit
            {
                self.nav.focus_part(scene, key);
                ui.ctx().request_repaint();
            }
        }
        if self.tree.parts.selected.is_some() {
            response.context_menu(|ui| {
                if let Some(o) = scene_tree::orient_menu(ui) {
                    self.tree.orient_request = Some(o);
                }
            });
        }
        if self.nav.mode != navigation::Mode::Game {
            self.grid_step = scale::grid_step(self.nav.orbit.distance);
        }
        let callback = ViewportCallback {
            grid_step: self.grid_step,
            view: v.view,
            proj: v.proj,
            eye: v.eye,
            model: v.model,
            colors: self.colors,
            lighting: self.lighting.clone(),
            display: self.display,
            parts: self.tree.parts.clone(),
            focus: self.nav.focus(),
            size_px: {
                let px = rect.size() * ui.ctx().pixels_per_point();
                [px.x.round().max(1.0) as u32, px.y.round().max(1.0) as u32]
            },
        };
        ui.painter()
            .add(eframe::egui_wgpu::Callback::new_paint_callback(
                rect, callback,
            ));
        if let Some(c) = self
            .nav
            .locked_point()
            .and_then(|p| scale::to_screen(v.proj * v.view, rect, p))
        {
            let arm = vitrine_theme::number("space.3");
            let stroke = egui::Stroke::new(1.5, color("viewport.selection"));
            let painter = ui.painter().with_clip_rect(rect);
            painter.circle_stroke(c, arm * 0.6, stroke);
            painter.line_segment([c - egui::vec2(arm, 0.), c + egui::vec2(arm, 0.)], stroke);
            painter.line_segment([c - egui::vec2(0., arm), c + egui::vec2(0., arm)], stroke);
        }
        if cube_visible {
            view_cube::axes(ui.painter(), rect, self.nav.orbit.orientation);
            let o = &self.nav.orbit;
            let mm_per_point = 2.0 * o.distance * (o.fov_y * 0.5).tan() / rect.height().max(1.0);
            scale::bar(ui.painter(), rect, mm_per_point);
            scale::axis_labels(
                &ui.painter().with_clip_rect(rect),
                rect,
                v.proj * v.view,
                self.grid_step,
            );
        }
        if cube_visible
            && let Some(action) = view_cube::show(ui, cube_rect, self.nav.orbit.orientation)
        {
            self.nav.cube_action(action);
            ui.ctx().request_repaint();
        }
        self.nav.game_overlay(ui.ctx(), rect);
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
            .open(&mut self.panels[0])
            .anchor(Align2::LEFT_TOP, [12.0, 12.0])
            .default_width(260.0)
            .resizable(false)
            .show(ctx, |ui| {
                if let Err(e) = &self.host {
                    ui.label(
                        RichText::new(format!("Plug-ins failed to load: {e}"))
                            .color(color("semantic.danger")),
                    );
                }
                match &self.scene {
                    Some((scene, path, tris)) => {
                        ui.label(RichText::new(file_name(path)).strong());
                        ui.label(muted(&format!("{tris} triangles")));
                        ui.separator();
                        self.tree.ui(ui, scene);
                    }
                    None => {
                        ui.label(muted("File › Open… or drop a model here."));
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
            .open(&mut self.panels[1])
            .anchor(Align2::RIGHT_TOP, [-12.0, view_cube::below()])
            .default_width(260.0)
            .resizable(false)
            .show(ctx, |ui| {
                look::ui(
                    ui,
                    &mut self.lighting,
                    &mut self.display,
                    self.wireframe_supported,
                )
            });
    }

    /// Applies Up Axis (relative to the file's own axes) or Reset Orientation to the open model.
    fn reorient(&mut self, o: scene_tree::Orient) {
        let Some((scene, _, _)) = &mut self.scene else {
            return;
        };
        for (&r, original) in scene.roots.iter().zip(&self.original_roots) {
            scene.nodes[r as usize].transform = *original;
        }
        if let scene_tree::Orient::Up(up) = o {
            scene.reorient(up);
        }
        ViewportRenderer::set_scene(&self.render_state, scene, &self.textures, self.colors.model);
        self.nav.set_scene(scene);
    }

    #[cfg(target_os = "macos")]
    fn menu_action(&mut self, action: menu::Action, ctx: &egui::Context) {
        use menu::Action as A;
        match action {
            A::Settings => self.settings_open = true,
            A::Open => self.open_dialog(),
            A::OpenRecent(path) => self.open(path),
            A::ClearRecent => self.recent.clear(),
            A::Save => self.save(),
            A::SaveAs => self.save_as(),
            A::Mode(m) => {
                if self.nav.mode != m {
                    self.nav.set_mode(m, ctx);
                }
            }
            A::FrameModel => self.nav.frame_model(),
            A::HomeView => self.nav.cube_action(view_cube::Action::Home),
            A::Display(d) => {
                if d != self.display
                    && (self.wireframe_supported
                        || !matches!(d, vitrine_render::Display::Wireframe { .. }))
                {
                    self.display = d;
                }
            }
            A::HideBackEdges => {
                if let vitrine_render::Display::Wireframe { cull_back } = &mut self.display {
                    *cull_back = !*cull_back;
                }
            }
            A::Lighting(p) => self.lighting = vitrine_render::Lighting::preset(p),
            A::ScenePanel => self.panels[0] = !self.panels[0],
            A::LookPanel => self.panels[1] = !self.panels[1],
            A::Statistics => self.stats = !self.stats,
            A::Shortcuts => {
                self.settings_open = true;
                self.show_shortcuts = true;
            }
        }
    }

    fn status(&self, ctx: &egui::Context) {
        let dt = ctx.input(|i| i.stable_dt).max(1e-4);
        let mut text = format!("{:.0} fps", 1.0 / dt);
        if self.stats {
            let [verts, parts, textures] = self.model_stats;
            let tris = self.scene.as_ref().map_or(0, |(_, _, t)| *t);
            text = format!(
                "{:.1} ms · {text}\n{tris} triangles · {verts} vertices\n{parts} parts · {textures} textures",
                dt * 1000.0
            );
        }
        egui::Area::new(Id::unique("status"))
            .anchor(Align2::RIGHT_BOTTOM, [-16.0, -16.0])
            .interactable(false)
            .show(ctx, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(text)
                            .monospace()
                            .size(11.0)
                            .color(color("ramp.graphite.600")),
                    )
                    .extend(),
                );
            });
    }
}

impl eframe::App for App {
    fn on_exit(&mut self) {
        navigation::shutdown_space_mouse();
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, CAP_SETTINGS_KEY, &self.nav.cap_settings);
        eframe::set_value(storage, STATS_KEY, &self.stats);
        eframe::set_value(storage, PANELS_KEY, &self.panels);
        eframe::set_value(storage, RECENT_KEY, &self.recent);
        if let Ok(host) = &self.host {
            let disabled: Vec<&String> = host
                .plugins()
                .iter()
                .map(|p| &p.info.id)
                .filter(|id| !host.is_enabled(id))
                .collect();
            eframe::set_value(storage, DISABLED_PLUGINS_KEY, &disabled);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_input(&ctx);
        self.poll_job(&ctx);
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| self.viewport(ui));
        self.panels(&ctx);
        if let Some((scene, _, _)) = &self.scene {
            self.tree.preview(&ctx, scene, &self.textures);
        }
        if let Some(o) = self.tree.orient_request.take() {
            self.reorient(o);
        }
        self.nav.mode_pill(&ctx);
        let (live, connected) = (self.nav.cap_live, self.nav.cap_connected());
        settings::window(
            &ctx,
            &mut self.settings_open,
            settings::Settings {
                cap: &mut self.nav.cap_settings,
                live,
                connected,
                host: self.host.as_mut().ok(),
                plugin_notes: &mut self.plugin_notes,
                stats: &mut self.stats,
                show_shortcuts: std::mem::take(&mut self.show_shortcuts),
            },
        );
        self.status(&ctx);
        #[cfg(target_os = "macos")]
        {
            self.menu.set_recent(&self.recent);
            self.menu.sync(&menu::State {
                mode: self.nav.mode,
                has_model: self.scene.is_some(),
                display: self.display,
                wireframe_ok: self.wireframe_supported,
                preset: self.lighting.preset,
                scene_panel: self.panels[0],
                look_panel: self.panels[1],
                stats: self.stats,
            });
        }
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;

    #[test]
    fn writable_compares_extensions_ignoring_case() {
        let exts = vec!["obj".to_string()];
        assert!(writable(Path::new("a.OBJ"), &exts));
        assert!(!writable(Path::new("a.stl"), &exts));
        assert!(!writable(Path::new("a"), &exts));
    }

    #[test]
    fn save_as_lists_only_turned_on_writers() {
        let mut host = PluginHost::with_builtins().expect("built-in plug-ins compile");
        let has_stl = |h: &PluginHost| {
            export_formats(h)
                .iter()
                .any(|(_, e)| e.iter().any(|x| x == "stl"))
        };
        assert!(has_stl(&host));
        host.set_enabled("net.martinmajewski.vitrine.stl", false);
        assert!(!has_stl(&host));
    }
}
