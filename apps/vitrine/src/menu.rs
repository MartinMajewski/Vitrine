//! The macOS menu bar (016): built once, synced from app state every frame, events handed to the app.

use crate::navigation::Mode;
use eframe::egui;
use muda::{
    AboutMetadata, CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
    accelerator::Accelerator,
};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use vitrine_render::{Display, Preset};

const RECENT_MAX: usize = 10;

pub use crate::commands::Action;

/// App state the menus mirror.
pub struct State {
    pub mode: Mode,
    pub has_model: bool,
    pub display: Display,
    pub wireframe_ok: bool,
    pub preset: Preset,
    pub scene_panel: bool,
    pub properties_panel: bool,
    pub meshy_panel: bool,
    pub stats: bool,
}

const PRESETS: [(Preset, &str); 4] = [
    (Preset::Studio, "Studio"),
    (Preset::Sky, "Sky"),
    (Preset::Night, "Night"),
    (Preset::Flat, "Flat"),
];
const MODES: [(Mode, &str); 3] = [
    (Mode::Free, "Free"),
    (Mode::Turntable, "Turntable"),
    (Mode::Game, "Game"),
];

pub struct Bar {
    _menu: Menu,
    events: Receiver<MenuEvent>,
    save: MenuItem,
    save_as: MenuItem,
    frame: MenuItem,
    home: MenuItem,
    recent: Submenu,
    recent_paths: Vec<PathBuf>,
    modes: Vec<CheckMenuItem>,
    textured: CheckMenuItem,
    colours: CheckMenuItem,
    wireframe: CheckMenuItem,
    back_edges: CheckMenuItem,
    presets: Vec<CheckMenuItem>,
    scene_panel: CheckMenuItem,
    properties_panel: CheckMenuItem,
    meshy_panel: CheckMenuItem,
    stats: CheckMenuItem,
}

fn item(id: &str, text: &str, key: Option<&str>) -> MenuItem {
    MenuItem::with_id(
        id,
        text,
        true,
        key.map(|k| k.parse::<Accelerator>().expect("valid accelerator")),
    )
}

fn check(id: &str, text: &str) -> CheckMenuItem {
    CheckMenuItem::with_id(id, text, true, false, None)
}

impl Bar {
    /// Builds the bar and installs it as the app's main menu. Call on the main thread.
    pub fn new(ctx: &egui::Context) -> Self {
        let (tx, events) = channel();
        let ctx = ctx.clone();
        // A menu click arrives outside egui's event loop, so wake it up.
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            let _ = tx.send(e);
            ctx.request_repaint();
        })));
        let sep = PredefinedMenuItem::separator;

        let app = Submenu::new("Vitrine", true);
        let about = AboutMetadata {
            name: Some("Vitrine".into()),
            version: Some(env!("CARGO_PKG_VERSION").into()),
            ..Default::default()
        };
        app.append_items(&[
            &PredefinedMenuItem::about(None, Some(about)),
            &sep(),
            &item("settings", "Settings…", Some("CmdOrCtrl+Comma")),
            &sep(),
            &PredefinedMenuItem::services(None),
            &sep(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &sep(),
            &PredefinedMenuItem::quit(None),
        ])
        .expect("app menu");

        let recent = Submenu::new("Open Recent", true);
        let save = item("save", "Save", Some("CmdOrCtrl+S"));
        let save_as = item("save_as", "Save As…", Some("CmdOrCtrl+Shift+S"));
        let file = Submenu::new("File", true);
        file.append_items(&[
            &item("open", "Open…", Some("CmdOrCtrl+O")),
            &recent,
            &sep(),
            &save,
            &save_as,
        ])
        .expect("file menu");

        let modes: Vec<_> = MODES
            .iter()
            .map(|(m, t)| check(&format!("mode.{m:?}"), t))
            .collect();
        let frame = item("frame", "Frame Model", None);
        let home = item("home", "Home View", None);
        let textured = check("display.textured", "Textured");
        let colours = check("display.colours", "Colours Only");
        let wireframe = check("display.wireframe", "Wireframe");
        let back_edges = check("display.back", "Hide Back Edges");
        let presets: Vec<_> = PRESETS
            .iter()
            .map(|(p, t)| check(&format!("light.{p:?}"), t))
            .collect();
        let lighting = Submenu::new("Lighting", true);
        for p in &presets {
            lighting.append(p).expect("lighting menu");
        }
        let scene_panel = check("panel.scene", "Scene Panel");
        let properties_panel = check("panel.look", "Properties Panel");
        let meshy_panel = check("panel.meshy", "Meshy Library");
        let stats = check("stats", "Statistics");
        let view = Submenu::new("View", true);
        for m in &modes {
            view.append(m).expect("view menu");
        }
        view.append_items(&[
            &sep(),
            &frame,
            &home,
            &sep(),
            &textured,
            &colours,
            &wireframe,
            &back_edges,
            &lighting,
            &sep(),
            &scene_panel,
            &properties_panel,
            &meshy_panel,
            &stats,
        ])
        .expect("view menu");

        let window = Submenu::new("Window", true);
        window
            .append_items(&[
                &PredefinedMenuItem::minimize(None),
                &PredefinedMenuItem::maximize(Some("Zoom")),
                &sep(),
                &PredefinedMenuItem::bring_all_to_front(None),
            ])
            .expect("window menu");
        let help = Submenu::new("Help", true);
        help.append(&item("shortcuts", "Keyboard Shortcuts", None))
            .expect("help menu");

        let menu = Menu::new();
        menu.append_items(&[&app, &file, &view, &window, &help])
            .expect("menu bar");
        menu.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();
        help.set_as_help_menu_for_nsapp();

        let bar = Self {
            _menu: menu,
            events,
            save,
            save_as,
            frame,
            home,
            recent,
            recent_paths: vec![PathBuf::new()], // differs from any real list, so the first set builds
            modes,
            textured,
            colours,
            wireframe,
            back_edges,
            presets,
            scene_panel,
            properties_panel,
            meshy_panel,
            stats,
        };
        bar.set_recent_items(&[]);
        bar
    }

    /// Check marks and enabled states from the app; native setters, cheap every frame.
    pub fn sync(&self, s: &State) {
        for ((m, _), item) in MODES.iter().zip(&self.modes) {
            item.set_checked(*m == s.mode);
        }
        self.save.set_enabled(s.has_model);
        self.save_as.set_enabled(s.has_model);
        self.frame.set_enabled(s.has_model);
        self.home.set_enabled(s.has_model);
        self.textured.set_checked(s.display == Display::Textured);
        self.colours.set_checked(s.display == Display::VertexColors);
        let wire = matches!(s.display, Display::Wireframe { .. });
        self.wireframe.set_checked(wire);
        self.wireframe.set_enabled(s.wireframe_ok);
        self.back_edges
            .set_checked(matches!(s.display, Display::Wireframe { cull_back: true }));
        self.back_edges.set_enabled(wire);
        for ((p, _), item) in PRESETS.iter().zip(&self.presets) {
            item.set_checked(*p == s.preset);
        }
        self.scene_panel.set_checked(s.scene_panel);
        self.properties_panel.set_checked(s.properties_panel);
        self.meshy_panel.set_checked(s.meshy_panel);
        self.stats.set_checked(s.stats);
    }

    /// Rebuilds Open Recent when the list changed.
    pub fn set_recent(&mut self, paths: &[PathBuf]) {
        if self.recent_paths != paths {
            self.recent_paths = paths.to_vec();
            self.set_recent_items(paths);
        }
    }

    fn set_recent_items(&self, paths: &[PathBuf]) {
        while self.recent.remove_at(0).is_some() {}
        for (i, p) in paths.iter().enumerate() {
            let name = p.file_name().map_or_else(
                || p.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            );
            self.recent
                .append(&item(&format!("recent.{i}"), &name, None))
                .expect("recent item");
        }
        if !paths.is_empty() {
            self.recent
                .append(&PredefinedMenuItem::separator())
                .expect("recent menu");
        }
        let clear = item("recent.clear", "Clear Menu", None);
        clear.set_enabled(!paths.is_empty());
        self.recent.append(&clear).expect("recent menu");
    }

    /// Menu clicks since the last frame.
    pub fn actions(&self) -> Vec<Action> {
        self.events
            .try_iter()
            .filter_map(|e| self.action(e.id.as_ref()))
            .collect()
    }

    fn action(&self, id: &str) -> Option<Action> {
        if let Some(i) = id.strip_prefix("recent.") {
            return match i {
                "clear" => Some(Action::ClearRecent),
                _ => i
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| self.recent_paths.get(i))
                    .map(|p| Action::OpenRecent(p.clone())),
            };
        }
        if let Some(m) = MODES.iter().find(|(m, _)| id == format!("mode.{m:?}")) {
            return Some(Action::Mode(m.0));
        }
        if let Some(p) = PRESETS.iter().find(|(p, _)| id == format!("light.{p:?}")) {
            return Some(Action::Lighting(p.0));
        }
        fixed_action(id)
    }
}

/// Items whose id alone names the action (not modes, presets or recent files).
fn fixed_action(id: &str) -> Option<Action> {
    Some(match id {
        "settings" => Action::Settings,
        "open" => Action::Open,
        "save" => Action::Save,
        "save_as" => Action::SaveAs,
        "frame" => Action::FrameModel,
        "home" => Action::HomeView,
        "display.textured" => Action::Display(Display::Textured),
        "display.colours" => Action::Display(Display::VertexColors),
        "display.wireframe" => Action::Display(Display::Wireframe { cull_back: true }),
        "display.back" => Action::HideBackEdges,
        "panel.scene" => Action::ScenePanel,
        "panel.look" => Action::PropertiesPanel,
        "panel.meshy" => Action::MeshyPanel,
        "stats" => Action::Statistics,
        "shortcuts" => Action::Shortcuts,
        _ => return None,
    })
}

/// The recent list after opening `path`: newest first, no duplicates, at most 10, only files that exist.
pub fn push_recent(list: &[PathBuf], path: &Path, exists: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    std::iter::once(path)
        .chain(list.iter().map(PathBuf::as_path).filter(|p| *p != path))
        .filter(|p| exists(p))
        .take(RECENT_MAX)
        .map(Path::to_path_buf)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn save_items_map_to_save_actions() {
        assert_eq!(fixed_action("save"), Some(Action::Save));
        assert_eq!(fixed_action("save_as"), Some(Action::SaveAs));
        assert_eq!(fixed_action("export"), None);
    }
    #[test]
    fn newest_first_without_duplicates() {
        let all = |_: &Path| true;
        let l = push_recent(&[], Path::new("a"), all);
        let l = push_recent(&l, Path::new("b"), all);
        let l = push_recent(&l, Path::new("a"), all);
        assert_eq!(l, paths(&["a", "b"]));
    }

    #[test]
    fn capped_at_ten() {
        let mut l = Vec::new();
        for i in 0..11 {
            l = push_recent(&l, Path::new(&i.to_string()), |_| true);
        }
        assert_eq!(l.len(), 10);
        assert_eq!(l[0], PathBuf::from("10"));
        assert!(!l.contains(&PathBuf::from("0")));
    }

    #[test]
    fn missing_files_dropped() {
        let l = push_recent(&paths(&["gone", "b"]), Path::new("c"), |p| {
            p != Path::new("gone")
        });
        assert_eq!(l, paths(&["c", "b"]));
    }
}
