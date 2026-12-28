use eframe::egui::{self, Color32, Frame, Id, RichText, Sense};
use eframe::egui_wgpu::RenderState;
use navigation::Navigation;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use vitrine_plugin_host::PluginHost;
use vitrine_render::{Colors, ViewportCallback, ViewportRenderer};
use vitrine_scene::Scene;
use vitrine_theme::{color, icons, number};

mod camera_panel;
mod commands;
mod gamepad;
mod look;
#[cfg(target_os = "macos")]
mod menu;
mod meshy_panel;
mod navigation;
#[cfg(target_os = "macos")]
mod open_documents;
mod panels;
mod precision;
mod ribbon;
mod scale;
mod scene_tree;
mod selection;
mod settings;
mod view_cube;

/// v2: axes carry an action (006 User Story 5); v1 settings fall back to the defaults once.
const CAP_SETTINGS_KEY: &str = "cap_settings.v2";
const CAMERA_SETTINGS_KEY: &str = "camera_settings.v1";
const GAMEPAD_SETTINGS_KEY: &str = "gamepad_settings.v1";
const DISABLED_PLUGINS_KEY: &str = "plugins.disabled.v1";
const STATS_KEY: &str = "stats.v1";
const RECENT_KEY: &str = "recent.v1";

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

fn viewport_builder() -> egui::ViewportBuilder {
    let builder = egui::ViewportBuilder::default()
        .with_title("Vitrine")
        .with_inner_size([1600.0, 1000.0])
        .with_min_inner_size([800.0, 500.0])
        .with_drag_and_drop(true);
    // On macOS, passing an empty IconData tells eframe to skip setApplicationIconImage so
    // AppKit keeps the .app bundle's Vitrine.icns in the Dock instead of the default egui logo.
    #[cfg(target_os = "macos")]
    let builder = builder.with_icon(egui::IconData::default());
    builder
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: viewport_builder(),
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
/// A model opened from a format no plug-in writes (STEP): its file as opened, so Save can write
/// it back unchanged and a mesh can be made again at another precision (028).
#[derive(Clone)]
struct Original {
    bytes: std::sync::Arc<Vec<u8>>,
    /// Format name and extensions, from the plug-in that opened it.
    format: String,
    exts: Vec<String>,
}

enum Done {
    Loaded(
        Box<Scene>,
        PathBuf,
        Vec<Option<vitrine_render::DecodedTexture>>,
        Option<Original>,
        /// What the plug-in reported ("3 of 120 faces could not be shown").
        Vec<String>,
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
    /// Meshy library overlay shown (029).
    meshy_open: bool,
    meshy: meshy_panel::Panel,
    /// Ribbon and side panels expanded, ribbon tab.
    layout: panels::Layout,
    /// Whether the right Properties panel shows Camera settings instead of the active ribbon tab.
    inspector_camera: bool,
    /// Ground grid lines shown (Display › Grid).
    show_grid: bool,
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
    /// The open model's file as opened, when no plug-in writes its format.
    original: Option<Original>,
    /// Up axis the open model was turned to (None: the file's own).
    orient_up: Option<glam::Vec3>,
    /// Said after the next save ("the reorientation is not part of the STEP file").
    save_note: Option<String>,
    /// Mesh precision sheet, while open.
    sheet: Option<precision::Sheet>,
    /// Last confirmed mesh precision.
    mesh_precision: precision::Choice,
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
/// What Save As offers: the original format first when the model keeps its file, then the writers.
fn save_formats(host: &PluginHost, original: Option<&Original>) -> Vec<(String, Vec<String>)> {
    original
        .map(|o| (format!("{} (original)", o.format), o.exts.clone()))
        .into_iter()
        .chain(export_formats(host))
        .collect()
}

fn writable(path: &Path, exts: &[String]) -> bool {
    path.extension()
        .is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// The file's bytes when no plug-in writes its format (STEP), so Save can write it back.
fn keep_original(host: &PluginHost, path: &Path, bytes: Vec<u8>) -> Option<Original> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    let reader = host.plugins().iter().find(|p| {
        p.info.can_import && host.is_enabled(&p.info.id) && p.info.extensions.contains(&ext)
    })?;
    let written = export_formats(host)
        .iter()
        .any(|(_, exts)| exts.contains(&ext));
    (!written).then(|| Original {
        bytes: std::sync::Arc::new(bytes),
        format: reader.info.name.clone(),
        exts: reader.info.extensions.clone(),
    })
}

/// Reads and imports a model file (the body of an open job).
fn load(host: &PluginHost, path: PathBuf) -> Done {
    match std::fs::read(&path) {
        Err(e) => Done::Failed(format!("Can't read {}: {e}", file_name(&path))),
        Ok(bytes) => match host.import_with(
            &bytes,
            &file_name(&path),
            path.parent(),
            vitrine_plugin_host::Precision::NORMAL,
        ) {
            Ok((scene, warnings)) => {
                let textures = vitrine_render::decode_textures(&scene);
                let original = keep_original(host, &path, bytes);
                Done::Loaded(Box::new(scene), path, textures, original, warnings)
            }
            Err(e) => Done::Failed(e),
        },
    }
}

/// The recent list after opening `path`; downloaded Meshy models are not listed (029).
fn remember(recent: &[PathBuf], path: &Path) -> Vec<PathBuf> {
    if meshy_panel::is_download(path) {
        return recent.to_vec();
    }
    menu::push_recent(recent, path, Path::exists)
}

/// The status bar's left text (030): a running job, else the last message, else the model info.
/// The flag is true for an error.
fn status_left(
    job: Option<&str>,
    message: Option<&(String, bool)>,
    model: String,
) -> (String, bool) {
    match (job, message) {
        (Some(job), _) => (job.to_owned(), false),
        (None, Some((msg, is_error))) => (msg.clone(), *is_error),
        (None, None) => (model, false),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

fn load_input_settings(nav: &mut Navigation, storage: Option<&dyn eframe::Storage>) {
    let Some(st) = storage else { return };
    if let Some(saved) =
        eframe::get_value::<navigation::cap_settings::CapSettings>(st, CAP_SETTINGS_KEY)
    {
        nav.cap_settings = saved.sanitized();
    }
    if let Some(saved) =
        eframe::get_value::<navigation::camera_settings::CameraSettings>(st, CAMERA_SETTINGS_KEY)
    {
        nav.camera_settings = saved.sanitized();
    }
    if let Some(saved) = eframe::get_value::<gamepad::GamepadSettings>(st, GAMEPAD_SETTINGS_KEY) {
        nav.gamepad_settings = saved.sanitized();
    }
}

fn save_input_settings(nav: &Navigation, storage: &mut dyn eframe::Storage) {
    eframe::set_value(storage, CAP_SETTINGS_KEY, &nav.cap_settings);
    eframe::set_value(storage, CAMERA_SETTINGS_KEY, &nav.camera_settings);
    eframe::set_value(storage, GAMEPAD_SETTINGS_KEY, &nav.gamepad_settings);
}

fn ribbon_action_focuses_tab(action: &commands::Action) -> bool {
    !matches!(action, commands::Action::ToggleRibbon)
}

fn open_camera_inspector(layout: &mut panels::Layout, inspector_camera: &mut bool) {
    layout.right = true;
    *inspector_camera = true;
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
            meshy_open: false,
            meshy: meshy_panel::Panel::default(),
            layout: panels::Layout::load(cc.storage),
            inspector_camera: false,
            show_grid: true,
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
            original: None,
            orient_up: None,
            save_note: None,
            sheet: None,
            mesh_precision: cc
                .storage
                .and_then(|st| eframe::get_value(st, precision::KEY))
                .unwrap_or_default(),
            job: None,
            message: None,
        };
        // `vitrine model.stl` opens a file at launch.
        // Unreadable or missing settings fall back to the defaults.
        load_input_settings(&mut app.nav, cc.storage);
        app.stats = cc
            .storage
            .and_then(|st| eframe::get_value(st, STATS_KEY))
            .unwrap_or(false);
        if let Some(st) = cc.storage {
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
        // Downloads left by a run that crashed or was force-quit (029).
        meshy_panel::sweep_stale(&std::env::temp_dir(), meshy_panel::process_alive);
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
            let _ = tx.send(load(&host, path));
        });
        self.job = Some((format!("Opening {name}…"), rx));
    }

    /// Downloads a Meshy model into this run's folder and opens it like a local file (029).
    fn show_meshy(&mut self, item: vitrine_meshy::Item) {
        if self.job.is_some() {
            self.message = Some((
                "Wait for the current job to finish, then choose Show in Vitrine again.".into(),
                true,
            ));
            return;
        }
        let (Ok(host), Some(client), Some(url)) =
            (self.host.clone(), self.meshy.client(), item.glb_url.clone())
        else {
            return;
        };
        let path = meshy_panel::download_path(&item);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            // Downloaded earlier in this run: open the copy.
            let fetched = if path.exists() {
                Ok(())
            } else {
                client
                    .fetch(&url)
                    .map_err(|e| e.to_string())
                    .and_then(|bytes| {
                        let dir = path.parent().expect("download path has a folder");
                        std::fs::create_dir_all(dir)
                            .and_then(|()| std::fs::write(&path, bytes))
                            .map_err(|e| format!("Can't store the download: {e}"))
                    })
            };
            let _ = tx.send(fetched.map_or_else(Done::Failed, |()| load(&host, path)));
        });
        self.job = Some((format!("Downloading {}…", item.title), rx));
    }

    /// Writes the open model back to its own file, in its own format; Save As when that
    /// format can't be written. A model that keeps its original file (STEP) writes that back.
    fn save(&mut self) {
        let (Ok(_), Some((_, path, _))) = (&self.host, &self.scene) else {
            return;
        };
        let path = path.clone();
        // A Meshy download is a temporary copy: never written over silently.
        if meshy_panel::is_download(&path) {
            self.save_as();
        } else if self
            .original
            .as_ref()
            .is_some_and(|o| writable(&path, &o.exts))
            || self.writes(&path)
        {
            self.save_target(path);
        } else {
            self.save_as();
        }
    }

    /// A plug-in writes `path`'s format.
    fn writes(&self, path: &Path) -> bool {
        let Ok(host) = &self.host else { return false };
        let exts: Vec<String> = export_formats(host).into_iter().flat_map(|f| f.1).collect();
        writable(path, &exts)
    }

    /// Saves to `path`: the original file for its own format, the precision sheet when a model
    /// with an original file becomes a mesh, otherwise the open model through its writer.
    fn save_target(&mut self, path: PathBuf) {
        let Some(o) = self.original.clone() else {
            self.save_to(path);
            return;
        };
        if writable(&path, &o.exts) {
            if self.orient_up.is_some() {
                self.save_note = Some(format!(
                    "the reorientation is not part of the {} file",
                    o.format
                ));
            }
            let out = vitrine_plugin_host::Exported {
                data: o.bytes.to_vec(),
                related: vec![],
            };
            self.write_export(path, out, &[]);
        } else if let (true, Ok(host), Some((_, open, _))) =
            (self.writes(&path), &self.host, &self.scene)
        {
            let source = precision::Source {
                bytes: o.bytes,
                name: file_name(open),
                up: self.orient_up,
            };
            self.sheet = Some(precision::Sheet::new(
                path,
                source,
                host.clone(),
                self.mesh_precision,
            ));
        } else {
            self.save_to(path);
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
        if let Some(dir) = path.parent().filter(|_| !meshy_panel::is_download(path)) {
            dialog = dialog.set_directory(dir);
        }
        for (name, exts) in save_formats(host, self.original.as_ref()) {
            dialog = dialog.add_filter(name, &exts);
        }
        if let Some(path) = dialog.save_file() {
            self.save_target(path);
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
            Done::Loaded(scene, path, textures, original, warnings) => {
                self.original = original;
                self.orient_up = None;
                self.recent = remember(&self.recent, &path);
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
                self.message = (!warnings.is_empty()).then(|| (warnings.join(" · "), false));
            }
            Done::Exported(path, out, clashes) => self.write_export(path, *out, &clashes),
            Done::Saved(path) => {
                let note = self
                    .save_note
                    .take()
                    .map_or_else(String::new, |n| format!(" — {n}"));
                self.message = Some((format!("Saved {}{note}", file_name(&path)), false));
                if let Some((_, open, _)) = &mut self.scene {
                    *open = path;
                }
            }
            Done::Failed(msg) => {
                self.save_note = None;
                self.message = Some((msg, true));
            }
        }
    }

    /// Shows the mesh precision sheet while it is open; Save writes what it computed.
    fn precision_sheet(&mut self, ctx: &egui::Context) {
        let Some(sheet) = &mut self.sheet else { return };
        match sheet.show(ctx) {
            precision::Outcome::Open => {}
            precision::Outcome::Cancel => {
                self.sheet = None;
                self.message = Some(("Save cancelled".into(), false));
            }
            precision::Outcome::Save(done, choice) => {
                let target = sheet.target.clone();
                self.sheet = None;
                self.mesh_precision = choice;
                self.write_export(target, done.out, &done.clashes);
            }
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
            self.apply(action, ctx);
        }
        let dropped = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped {
            self.open(path);
        }
    }

    fn viewport(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let cube_rect = view_cube::bounds(rect);
        let dock_rect = Navigation::dock_bounds(rect);
        let cube_visible = self.nav.mode != navigation::Mode::Game;
        let over_overlay = ui.input(|i| {
            i.pointer
                .latest_pos()
                .is_some_and(|p| (cube_visible && cube_rect.contains(p)) || dock_rect.contains(p))
        });
        self.nav.select_part(self.tree.parts.selected);
        let mut response = ui.interact(rect, Id::unique("viewport"), Sense::click_and_drag());
        if over_overlay {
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
                && self.nav.mode == navigation::Mode::Free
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
            colors: if self.show_grid {
                self.colors
            } else {
                Colors {
                    grid_minor: [0.0; 4],
                    grid_major: [0.0; 4],
                    ..self.colors
                }
            },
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

    /// Status bar (bottom) and the side panels; shown before the 3D view, which takes the rest.
    fn docked(&mut self, ui: &mut egui::Ui) {
        let muted = |t: &str| RichText::new(t).color(color("core.muted"));
        let eyebrow = |t: &str| {
            RichText::new(t.to_uppercase())
                .size(number("typography.size.xs"))
                .color(color("core.line"))
                .extra_letter_spacing(1.5)
        };
        let frame = Frame::new()
            .fill(color("core.surface"))
            .stroke((1.0, color("semantic.border")))
            .inner_margin(egui::Margin::same(8));
        let status = self.status_text(ui.ctx());
        egui::Panel::bottom("status-bar")
            .resizable(false)
            .frame(frame.inner_margin(egui::Margin::symmetric(10, 3)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let size = number("typography.size.xs");
                    // Right first, so a long left text is cut off before it reaches the frame time.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(muted(&status.1).monospace().size(size));
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            if self.job.is_some() {
                                ui.add(egui::Spinner::new().size(size));
                            }
                            let (text, is_error) = &status.0;
                            let text = if *is_error {
                                RichText::new(text).color(color("semantic.danger"))
                            } else {
                                muted(text)
                            };
                            ui.add(egui::Label::new(text.size(size)).truncate());
                        });
                    });
                });
            });
        // A collapsed panel's bar: caret, then its name written top to bottom; all of it expands.
        let collapsed = |ui: &mut egui::Ui, icon: &str, name: &str| {
            let bar = ui.max_rect();
            let click = ui.interact(bar, ui.scope_id().with("expand"), Sense::click());
            ui.add_space(4.0);
            let caret = ui.add(egui::Button::new(icon).frame(false));
            let galley = ui.painter().layout_no_wrap(
                name.to_owned(),
                egui::FontId::proportional(number("typography.size.sm")),
                color(if click.hovered() {
                    "core.text"
                } else {
                    "core.muted"
                }),
            );
            let at = egui::pos2(
                bar.center().x + galley.size().y / 2.0,
                caret.rect.bottom() + number("space.3"),
            );
            ui.painter().add(
                egui::epaint::TextShape::new(at, galley, color("core.muted"))
                    .with_angle(std::f32::consts::FRAC_PI_2),
            );
            click
                .on_hover_text(format!("Show {}", name.to_lowercase()))
                .clicked()
                || caret.clicked()
        };
        if self.layout.left {
            egui::Panel::left("scene-panel")
                .resizable(true)
                .default_size(panels::LEFT_WIDTH)
                .frame(frame)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(eyebrow("Scene tree"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button(icons::CARET_LEFT)
                                .on_hover_text("Hide the scene panel")
                                .clicked()
                            {
                                self.layout.left = false;
                            }
                        });
                    });
                    egui::ScrollArea::vertical().show(ui, |ui| self.scene_contents(ui));
                });
        } else {
            egui::Panel::left("scene-panel-collapsed")
                .resizable(false)
                .exact_size(panels::COLLAPSED_WIDTH)
                .frame(frame.inner_margin(egui::Margin::same(2)))
                .show(ui, |ui| {
                    if collapsed(ui, icons::CARET_RIGHT, "Scene tree") {
                        self.layout.left = true;
                    }
                });
        }
        if self.layout.right {
            let tab_name = match self.layout.tab {
                panels::Tab::View => "View",
                panels::Tab::Display => "Display",
                panels::Tab::Lighting => "Lighting",
                panels::Tab::Online => "Online",
            };
            egui::Panel::right("properties-panel")
                .resizable(true)
                .default_size(panels::RIGHT_WIDTH)
                .frame(frame)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(eyebrow("Properties"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button(icons::CARET_RIGHT)
                                .on_hover_text("Hide the properties panel")
                                .clicked()
                            {
                                self.layout.right = false;
                            }
                        });
                    });
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add_space(number("space.1"));
                        if self.inspector_camera {
                            ui.label(eyebrow("Camera"));
                            ui.add_space(number("space.1"));
                            camera_panel::show(ui, &mut self.nav);
                        } else {
                            if let Some((scene, _, _)) = &self.scene {
                                ui.label(eyebrow("Selection"));
                                self.tree.part_details(ui, scene, &self.textures);
                                ui.separator();
                            }
                            ui.label(eyebrow(tab_name));
                            look::details(
                                ui,
                                self.layout.tab,
                                &mut self.lighting,
                                &mut self.display,
                                &mut self.stats,
                            );
                        }
                    });
                });
        } else {
            egui::Panel::right("properties-panel-collapsed")
                .resizable(false)
                .exact_size(panels::COLLAPSED_WIDTH)
                .frame(frame.inner_margin(egui::Margin::same(2)))
                .show(ui, |ui| {
                    if collapsed(ui, icons::CARET_LEFT, "Properties") {
                        self.layout.right = true;
                    }
                });
        }
    }

    /// The scene panel's body: file, tree, job and messages (the former Scene window).
    fn scene_contents(&mut self, ui: &mut egui::Ui) {
        let muted = |t: &str| RichText::new(t).color(color("core.muted"));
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
    }

    /// Applies Up Axis (relative to the file's own axes) or Reset Orientation to the open model.
    fn reorient(&mut self, o: scene_tree::Orient) {
        let Some((scene, _, _)) = &mut self.scene else {
            return;
        };
        for (&r, original) in scene.roots.iter().zip(&self.original_roots) {
            scene.nodes[r as usize].transform = *original;
        }
        self.orient_up = None;
        if let scene_tree::Orient::Up(up) = o {
            scene.reorient(up);
            self.orient_up = Some(up);
        }
        ViewportRenderer::set_scene(&self.render_state, scene, &self.textures, self.colors.model);
        self.nav.set_scene(scene);
    }

    /// Carries out a menu or ribbon command.
    fn apply(&mut self, action: commands::Action, ctx: &egui::Context) {
        use commands::Action as A;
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
            A::StandardView(dir) => self.nav.cube_action(view_cube::Action::Direction(dir)),
            A::ToggleGrid => {
                self.inspector_camera = false;
                self.show_grid = !self.show_grid;
            }
            A::ToggleShadows => {
                self.inspector_camera = false;
                self.lighting.shadows = match self.lighting.shadows {
                    vitrine_render::Shadows::Off => vitrine_render::Shadows::Soft,
                    _ => vitrine_render::Shadows::Off,
                };
            }
            A::ToggleAo => {
                self.inspector_camera = false;
                self.lighting.ao = !self.lighting.ao;
            }
            A::ToggleSky => {
                self.inspector_camera = false;
                self.lighting.sky = !self.lighting.sky;
            }
            A::ToggleRibbon => self.layout.ribbon = !self.layout.ribbon,
            A::Display(d) => {
                self.inspector_camera = false;
                if d != self.display
                    && (self.wireframe_supported
                        || !matches!(d, vitrine_render::Display::Wireframe { .. }))
                {
                    self.display = d;
                }
            }
            A::HideBackEdges => {
                self.inspector_camera = false;
                if let vitrine_render::Display::Wireframe { cull_back } = &mut self.display {
                    *cull_back = !*cull_back;
                }
            }
            A::Lighting(p) => {
                self.inspector_camera = false;
                self.lighting = vitrine_render::Lighting::preset(p);
            }
            A::ScenePanel => self.layout.left = !self.layout.left,
            A::PropertiesPanel => self.layout.right = !self.layout.right,
            A::FocusTabProperties => self.inspector_camera = false,
            A::MeshyPanel => self.meshy_open = !self.meshy_open,
            A::Statistics => {
                self.inspector_camera = false;
                self.stats = !self.stats;
            }
            A::Shortcuts => {
                self.settings_open = true;
                self.show_shortcuts = true;
            }
        }
    }

    /// Status bar text: job, message or what is open (left, with an error flag) and timing (right).
    fn status_text(&self, ctx: &egui::Context) -> ((String, bool), String) {
        let dt = ctx.input(|i| i.stable_dt).max(1e-4);
        let [verts, parts, textures] = self.model_stats;
        let left = match &self.scene {
            Some((_, path, tris)) if self.stats => format!(
                "{} · {tris} triangles · {verts} vertices · {parts} parts · {textures} textures",
                file_name(path)
            ),
            Some((_, path, tris)) => {
                format!("{} · {tris} triangles · {parts} parts", file_name(path))
            }
            None => "No model".into(),
        };
        let left = status_left(
            self.job.as_ref().map(|(what, _)| what.as_str()),
            self.message.as_ref(),
            left,
        );
        let right = if self.stats {
            format!("{:.1} ms · {:.0} fps", dt * 1000.0, 1.0 / dt)
        } else {
            format!("{:.0} fps", 1.0 / dt)
        };
        (left, right)
    }
}

impl eframe::App for App {
    fn on_exit(&mut self) {
        navigation::shutdown_space_mouse();
        let _ = std::fs::remove_dir_all(meshy_panel::download_dir());
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        save_input_settings(&self.nav, storage);
        eframe::set_value(storage, STATS_KEY, &self.stats);
        eframe::set_value(storage, panels::LAYOUT_KEY, &self.layout);
        eframe::set_value(storage, RECENT_KEY, &self.recent);
        eframe::set_value(storage, precision::KEY, &self.mesh_precision);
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
        let state = ribbon::State {
            has_model: self.scene.is_some(),
            display: self.display,
            wireframe_ok: self.wireframe_supported,
            lighting: &self.lighting,
            show_grid: self.show_grid,
            stats: self.stats,
            meshy: self.meshy_open,
        };
        let prev_tab = self.layout.tab;
        let actions = egui::Panel::top("ribbon")
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(color("core.surface"))
                    .stroke((1.0, color("semantic.border")))
                    .inner_margin(egui::Margin::symmetric(8, 4)),
            )
            .show(ui, |ui| ribbon::show(ui, &mut self.layout, &state))
            .inner;
        if self.layout.tab != prev_tab {
            self.inspector_camera = false;
        }
        for action in actions {
            if ribbon_action_focuses_tab(&action) {
                if action == commands::Action::PropertiesPanel
                    && self.layout.right
                    && self.inspector_camera
                {
                    self.inspector_camera = false;
                    continue;
                }
                self.inspector_camera = false;
            }
            self.apply(action, &ctx);
        }
        self.docked(ui);
        let view = egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| self.viewport(ui))
            .response
            .rect;
        if let Some(o) = self.tree.orient_request.take() {
            self.reorient(o);
        }
        if self.nav.mode_pill(&ctx, view).open_camera_settings {
            open_camera_inspector(&mut self.layout, &mut self.inspector_camera);
        }
        self.precision_sheet(&ctx);
        for event in self.meshy.show(&ctx, &mut self.meshy_open, view) {
            match event {
                meshy_panel::Event::Show(item) => self.show_meshy(item),
                meshy_panel::Event::LoggedOut => {
                    let _ = std::fs::remove_dir_all(meshy_panel::download_dir());
                }
            }
        }
        let settings_out = settings::window(
            &ctx,
            &mut self.settings_open,
            settings::Settings {
                host: self.host.as_mut().ok(),
                plugin_notes: &mut self.plugin_notes,
                stats: &mut self.stats,
                show_shortcuts: std::mem::take(&mut self.show_shortcuts),
            },
        );
        if settings_out.open_camera_settings {
            self.settings_open = false;
            open_camera_inspector(&mut self.layout, &mut self.inspector_camera);
        }
        #[cfg(target_os = "macos")]
        {
            self.menu.set_recent(&self.recent);
            self.menu.sync(&menu::State {
                mode: self.nav.mode,
                has_model: self.scene.is_some(),
                display: self.display,
                wireframe_ok: self.wireframe_supported,
                preset: self.lighting.preset,
                scene_panel: self.layout.left,
                properties_panel: self.layout.right,
                meshy_panel: self.meshy_open,
                stats: self.stats,
            });
        }
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;

    #[test]
    fn status_left_prefers_job_then_message_then_model() {
        let err = ("Can't read x.stl".to_string(), true);
        let note = ("Saved x.obj".to_string(), false);
        let model = || "m.stl · 12 triangles".to_string();
        assert_eq!(
            status_left(Some("Opening m.stl…"), Some(&err), model()),
            ("Opening m.stl…".into(), false)
        );
        assert_eq!(status_left(None, Some(&err), model()), err);
        assert_eq!(status_left(None, Some(&note), model()), note);
        assert_eq!(status_left(None, None, model()), (model(), false));
    }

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

    #[test]
    fn step_keeps_its_file_and_save_as_offers_it_first() {
        let host = PluginHost::with_builtins().expect("built-in plug-ins compile");
        let bytes = b"ISO-10303-21;".to_vec();
        // STEP has no writer: its file is kept and offered as "STEP (original)".
        let o = keep_original(&host, Path::new("/x/part.STP"), bytes.clone()).expect("kept");
        assert_eq!(*o.bytes, bytes);
        let formats = save_formats(&host, Some(&o));
        assert_eq!(formats[0].0, "STEP (original)");
        assert_eq!(formats[0].1, ["step", "stp"]);
        assert!(formats[1..].iter().all(|(n, _)| !n.contains("original")));
        // A format a plug-in writes keeps nothing and offers no original.
        assert!(keep_original(&host, Path::new("/x/part.stl"), bytes).is_none());
        assert!(
            save_formats(&host, None)
                .iter()
                .all(|(n, _)| !n.contains("original"))
        );
    }

    #[test]
    fn meshy_downloads_stay_out_of_recent() {
        let dir = std::env::temp_dir().join(format!("vitrine-recent-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let local = dir.join("local.stl");
        std::fs::write(&local, b"x").unwrap();
        let download = meshy_panel::download_dir().join("id").join("car.glb");
        let recent = remember(&[], &local);
        assert_eq!(recent, std::slice::from_ref(&local));
        assert_eq!(remember(&recent, &download), recent);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn mesh_precision_survives_storage() {
        let choice = precision::Choice {
            preset: precision::Preset::Custom,
            deviation_mm: 0.02,
            angle_deg: 7.5,
        };
        let text = serde_json::to_string(&choice).unwrap();
        assert_eq!(
            serde_json::from_str::<precision::Choice>(&text).unwrap(),
            choice
        );
    }

    #[derive(Default)]
    struct MemStorage(std::collections::HashMap<String, String>);
    impl eframe::Storage for MemStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.into(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn camera_gamepad_and_cap_settings_round_trip_and_preserve_legacy_v2() {
        use eframe::Storage;
        let mut st = MemStorage::default();
        let mut custom = Navigation::new();
        custom.camera_settings = navigation::camera_settings::CameraSettings {
            upright_lock: false,
            zoom_invert: true,
            zoom_speed: 2.25,
            dolly_invert: true,
            dolly_speed: 0.5,
        };
        custom.gamepad_settings = gamepad::GamepadSettings {
            swap_sticks: true,
            invert_rotate_x: true,
            invert_rotate_y: true,
            invert_pan_x: false,
            invert_pan_y: true,
            invert_zoom: true,
            rotate_speed: 1.5,
            pan_speed: 2.0,
            zoom_speed: 0.75,
            deadzone: 0.25,
        };
        custom.cap_settings.scale = navigation::cap_settings::SpeedScale::Absolute;
        custom.cap_settings.axes[1].reversed = true;
        save_input_settings(&custom, &mut st);

        let mut loaded = Navigation::new();
        load_input_settings(&mut loaded, Some(&st));
        assert_eq!(loaded.camera_settings, custom.camera_settings);
        assert_eq!(loaded.gamepad_settings, custom.gamepad_settings);
        assert_eq!(loaded.cap_settings, custom.cap_settings);

        // Legacy storage from an older build containing only `cap_settings.v2`.
        let mut legacy = MemStorage::default();
        eframe::set_value(&mut legacy, CAP_SETTINGS_KEY, &custom.cap_settings);
        let mut from_legacy = Navigation::new();
        load_input_settings(&mut from_legacy, Some(&legacy));
        assert_eq!(from_legacy.cap_settings, custom.cap_settings);
        assert_eq!(
            from_legacy.camera_settings,
            navigation::camera_settings::CameraSettings::default()
        );
        assert_eq!(
            from_legacy.gamepad_settings,
            gamepad::GamepadSettings::default()
        );

        // Out-of-range values are sanitized on load, and corrupted keys fall back safely.
        // eframe::get_value uses RON format for storage persistence.
        let mut dirty = MemStorage::default();
        eframe::set_value(&mut dirty, CAP_SETTINGS_KEY, &custom.cap_settings);
        dirty.set_string(
            CAMERA_SETTINGS_KEY,
            "(zoom_invert:true,zoom_speed:99.0)".into(),
        );
        dirty.set_string(GAMEPAD_SETTINGS_KEY, "not-valid-ron".into());
        let mut sanitized = Navigation::new();
        load_input_settings(&mut sanitized, Some(&dirty));
        assert_eq!(sanitized.cap_settings, custom.cap_settings);
        assert!(sanitized.camera_settings.upright_lock);
        assert!(sanitized.camera_settings.zoom_invert);
        assert_eq!(sanitized.camera_settings.zoom_speed, 4.0);
        assert_eq!(
            sanitized.gamepad_settings,
            gamepad::GamepadSettings::default()
        );
        // Non-finite 3D mouse speeds are sanitized on load.
        let mut bad_cap = custom.cap_settings.clone();
        bad_cap.axes[0].full_speed = f32::NAN;
        bad_cap.axes[3].full_speed = f32::INFINITY;
        let mut cap_dirty = MemStorage::default();
        eframe::set_value(&mut cap_dirty, CAP_SETTINGS_KEY, &bad_cap);
        let mut cap_loaded = Navigation::new();
        load_input_settings(&mut cap_loaded, Some(&cap_dirty));
        assert!(
            cap_loaded
                .cap_settings
                .axes
                .iter()
                .all(|a| a.full_speed.is_finite())
        );
    }

    #[test]
    fn camera_inspector_opens_collapsed_properties_panel() {
        let mut layout = panels::Layout::default();
        let mut inspector_camera = false;
        assert!(!layout.right);
        open_camera_inspector(&mut layout, &mut inspector_camera);
        assert!(layout.right);
        assert!(inspector_camera);
    }

    #[test]
    fn clicking_same_ribbon_tab_returns_properties_from_camera() {
        let ctx = egui::Context::default();
        vitrine_theme::apply(&ctx);
        let lighting = vitrine_render::Lighting::default();
        let state = ribbon::State {
            has_model: true,
            display: vitrine_render::Display::Textured,
            wireframe_ok: true,
            lighting: &lighting,
            show_grid: true,
            stats: false,
            meshy: false,
        };
        let mut layout = panels::Layout {
            tab: panels::Tab::View,
            ..panels::Layout::default()
        };
        let mut actions = Vec::new();
        // First pass lays out the View tab at the top-left of the ribbon.
        for pressed in [None, Some(true), Some(false)] {
            let events = match pressed {
                Some(p) => vec![
                    egui::Event::PointerMoved(egui::pos2(24.0, 14.0)),
                    egui::Event::PointerButton {
                        pos: egui::pos2(24.0, 14.0),
                        button: egui::PointerButton::Primary,
                        pressed: p,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                None => vec![],
            };
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 500.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                let a = egui::Panel::top("ribbon")
                    .show(ui, |ui| ribbon::show(ui, &mut layout, &state))
                    .inner;
                actions.extend(a);
            });
            out.textures_delta.clear();
        }
        assert!(
            actions.contains(&commands::Action::FocusTabProperties),
            "clicking the active ribbon tab must emit FocusTabProperties: {actions:?}"
        );
        // Any ribbon tool action (e.g., Lighting preset, Shadows, Display) returns Properties
        // focus to the active ribbon tool, while collapsing the ribbon does not steal focus.
        assert!(ribbon_action_focuses_tab(&commands::Action::Lighting(
            vitrine_render::Preset::Studio
        )));
        assert!(ribbon_action_focuses_tab(&commands::Action::ToggleShadows));
        assert!(ribbon_action_focuses_tab(&commands::Action::Display(
            vitrine_render::Display::Textured
        )));
        assert!(ribbon_action_focuses_tab(&commands::Action::FrameModel));
        assert!(!ribbon_action_focuses_tab(&commands::Action::ToggleRibbon));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_viewport_preserves_bundle_icon() {
        let viewport = viewport_builder();
        assert_eq!(
            viewport.icon.as_deref(),
            Some(&egui::IconData::default()),
            "macOS must pass empty IconData so eframe keeps the native .app bundle icon"
        );
    }
}
