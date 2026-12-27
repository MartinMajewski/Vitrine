//! The Settings window (`Cmd+,`): Camera link, Plug-ins, Display, Shortcuts (010, 031).
//! Advanced Camera settings (Zoom & Dolly, 3D Mouse, Gamepad) live exclusively in the right-side
//! Properties inspector panel.

use eframe::egui::{self, Align2, RichText};
use std::path::{Path, PathBuf};
use vitrine_plugin_host::PluginHost;
use vitrine_theme::color;

/// Result of showing the Settings window for one frame.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Outcome {
    pub open_camera_settings: bool,
}

/// Everything the Settings window shows and edits.
pub struct Settings<'a> {
    pub host: Option<&'a mut PluginHost>,
    /// Plug-ins that failed to load or import, and the last import result.
    pub plugin_notes: &'a mut Vec<String>,
    pub stats: &'a mut bool,
    /// Unfold Shortcuts this frame (Help › Keyboard Shortcuts).
    pub show_shortcuts: bool,
}

/// Where imported plug-ins live; loaded on every launch.
pub fn plugin_dir() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("HOME")?)
            .join("Library/Application Support/Vitrine/plugins"),
    )
}

const SHORTCUTS: [(&str, &str); 12] = [
    ("Cmd+O", "Open a model"),
    ("Cmd+S", "Save"),
    ("Cmd+Shift+S", "Save As"),
    ("Cmd+,", "Settings"),
    ("1  2  3", "Free, Turntable, Game"),
    ("F", "Frame the model"),
    ("Arrow keys", "Rotate"),
    ("+  −", "Zoom"),
    ("W A S D", "Walk (game)"),
    ("Shift", "Run (game)"),
    ("Space", "Jump (game)"),
    ("Esc", "Leave game mode"),
];

pub fn window(ctx: &egui::Context, open: &mut bool, st: Settings<'_>) -> Outcome {
    let mut out = Outcome::default();
    let title = RichText::new("SETTINGS")
        .size(11.0)
        .color(color("core.line"))
        .extra_letter_spacing(1.5);
    egui::Window::new(title)
        .open(open)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            egui::CollapsingHeader::new(RichText::new("Camera").strong())
                .default_open(true)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(
                            "Zoom & dolly, 3D mouse, and gamepad preferences live in the Properties panel.",
                        )
                        .color(color("core.muted")),
                    );
                    if ui.button("Open Camera settings in Properties…").clicked() {
                        out.open_camera_settings = true;
                    }
                });
            egui::CollapsingHeader::new(RichText::new("Plug-ins").strong())
                .default_open(true)
                .show(ui, |ui| plugin_section(ui, st.host, st.plugin_notes));
            egui::CollapsingHeader::new(RichText::new("Display").strong()).show(ui, |ui| {
                ui.checkbox(
                    st.stats,
                    "Show statistics (frame time, triangles, vertices, parts, textures)",
                );
            });
            egui::CollapsingHeader::new(RichText::new("Shortcuts").strong())
                .open(st.show_shortcuts.then_some(true))
                .show(ui, |ui| {
                    egui::Grid::new("shortcuts")
                        .num_columns(2)
                        .spacing([16.0, 4.0])
                        .show(ui, |ui| {
                            for (keys, what) in SHORTCUTS {
                                ui.label(RichText::new(keys).monospace());
                                ui.label(what);
                                ui.end_row();
                            }
                        });
                });
        });
    out
}

fn plugin_section(ui: &mut egui::Ui, host: Option<&mut PluginHost>, notes: &mut Vec<String>) {
    let muted = |t: &str| RichText::new(t).color(color("core.muted"));
    let Some(host) = host else {
        ui.label(RichText::new("Plug-ins failed to start.").color(color("semantic.danger")));
        return;
    };
    let rows: Vec<_> = host
        .plugins()
        .iter()
        .map(|p| (p.info.clone(), p.builtin))
        .collect();
    egui::Grid::new("plugins")
        .num_columns(5)
        .spacing([12.0, 4.0])
        .striped(true)
        .show(ui, |ui| {
            for h in ["On", "Plug-in", "Files", "Can", "Source"] {
                ui.label(muted(h));
            }
            ui.end_row();
            for (info, builtin) in rows {
                let mut on = host.is_enabled(&info.id);
                if ui.checkbox(&mut on, "").changed() {
                    host.set_enabled(&info.id, on);
                }
                ui.label(format!("{} {}", info.name, info.version))
                    .on_hover_text(&info.id);
                ui.label(
                    info.extensions
                        .iter()
                        .map(|e| format!(".{e}"))
                        .collect::<Vec<_>>()
                        .join(" "),
                );
                let can = match (info.can_import, info.can_export) {
                    (true, true) => "open, export",
                    (true, false) => "open",
                    (false, true) => "export",
                    (false, false) => "–",
                };
                ui.label(can);
                ui.label(muted(if builtin { "built-in" } else { "imported" }));
                ui.end_row();
            }
        });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Import plug-in…").clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Vitrine plug-in", &["wasm"])
                .pick_file()
        {
            notes.push(import_plugin(host, &path));
        }
        if let Some(dir) = plugin_dir() {
            ui.label(muted(&format!(
                "Imported plug-ins live in {}",
                dir.display().to_string().replacen(
                    &std::env::var("HOME").unwrap_or_default(),
                    "~",
                    1
                )
            )))
            .on_hover_text("Delete a file there to remove its plug-in.");
        }
    });
    for note in notes.iter() {
        ui.label(muted(note));
    }
}

/// Checks the file is a plug-in, adds it, and copies it where the next launch finds it.
fn import_plugin(host: &mut PluginHost, path: &Path) -> String {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => return format!("Can't read {}: {e}", path.display()),
    };
    let info = match host.add(&bytes) {
        Ok(info) => info,
        Err(e) => return e,
    };
    let saved = plugin_dir()
        .ok_or_else(|| "no home folder".to_string())
        .and_then(|dir| {
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            std::fs::write(dir.join(format!("{}.wasm", info.id)), &bytes).map_err(|e| e.to_string())
        });
    match saved {
        Ok(()) => format!(
            "Added {} {} ({})",
            info.name,
            info.version,
            info.extensions.join(", ")
        ),
        Err(e) => format!(
            "Added {} for this session only; couldn't save it: {e}",
            info.name
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_window_renders_camera_link_without_error() {
        let ctx = egui::Context::default();
        vitrine_theme::apply(&ctx);
        let mut open = true;
        let mut notes = Vec::new();
        let mut stats = false;
        let mut outcome = Outcome::default();
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 500.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |_| {
            outcome = window(
                &ctx,
                &mut open,
                Settings {
                    host: None,
                    plugin_notes: &mut notes,
                    stats: &mut stats,
                    show_shortcuts: true,
                },
            );
        });
        out.textures_delta.clear();
        assert!(open);
        assert!(!outcome.open_camera_settings);
    }
}
