//! Mesh precision sheet (028, owner's pick "Sheet after Save As"): when a model opened from a
//! format with exact geometry (STEP) is saved as a mesh, the owner picks how closely the mesh
//! follows it. The sheet meshes the original again, reorients it like the open model, exports it,
//! and shows the triangles and size of exactly the file Save then writes.

use eframe::egui::{self, Align, Id, Layout, RichText};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use vitrine_plugin_host::{Exported, PluginHost, Precision};
use vitrine_theme::{color, number};

/// Storage key of the last confirmed choice (FR-016).
pub const KEY: &str = "mesh_precision.v1";
/// Edits settle this long before the file is computed again.
const DEBOUNCE: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Preset {
    Coarse,
    Normal,
    Fine,
    Custom,
}

/// A preset, or Custom with its own values.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub preset: Preset,
    pub deviation_mm: f32,
    pub angle_deg: f32,
}

impl Default for Choice {
    fn default() -> Self {
        Self::from_precision(Preset::Normal, Precision::NORMAL)
    }
}

impl Choice {
    fn from_precision(preset: Preset, p: Precision) -> Self {
        Self {
            preset,
            deviation_mm: p.max_deviation_mm,
            angle_deg: p.max_angle_deg,
        }
    }

    pub fn precision(&self) -> Precision {
        match self.preset {
            Preset::Coarse => Precision::COARSE,
            Preset::Normal => Precision::NORMAL,
            Preset::Fine => Precision::FINE,
            Preset::Custom => Precision {
                max_deviation_mm: self.deviation_mm,
                max_angle_deg: self.angle_deg,
            }
            .clamped(),
        }
    }
}

/// What the sheet needs of the open model.
#[derive(Clone)]
pub struct Source {
    /// The file as it was opened.
    pub bytes: Arc<Vec<u8>>,
    pub name: String,
    /// The open model's up axis when it was reoriented.
    pub up: Option<Vec3>,
}

/// The file Save writes, ready.
pub struct Computed {
    pub triangles: usize,
    pub out: Exported,
    /// Files beside the target that exist with other content (an OBJ's MTL).
    pub clashes: Vec<String>,
}

impl Computed {
    fn bytes(&self) -> usize {
        self.out.data.len() + self.out.related.iter().map(|(_, d)| d.len()).sum::<usize>()
    }
}

/// Meshes `src` at `precision`, turns it like the open model and exports it to `target`'s format.
pub fn compute(
    host: &PluginHost,
    src: &Source,
    target: &Path,
    precision: Precision,
) -> Result<Computed, String> {
    let (mut scene, _) = host.import_with(&src.bytes, &src.name, None, precision)?;
    if let Some(up) = src.up {
        scene.reorient(up);
    }
    let triangles = scene.triangle_count();
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let out = host.export(&scene, &name)?;
    let dir = target.parent().unwrap_or(Path::new("."));
    let clashes = out
        .related
        .iter()
        .filter(|(n, d)| std::fs::read(dir.join(n)).is_ok_and(|old| old != *d))
        .map(|(n, _)| n.clone())
        .collect();
    Ok(Computed {
        triangles,
        out,
        clashes,
    })
}

pub enum Outcome {
    Open,
    Cancel,
    Save(Computed, Choice),
}

pub struct Sheet {
    pub target: PathBuf,
    source: Source,
    host: PluginHost,
    choice: Choice,
    /// When the choice last changed and has not been computed yet.
    changed: Option<Instant>,
    job: Option<(Choice, Receiver<Result<Computed, String>>)>,
    result: Option<(Choice, Result<Computed, String>)>,
}

impl Sheet {
    pub fn new(target: PathBuf, source: Source, host: PluginHost, choice: Choice) -> Self {
        Self {
            target,
            source,
            host,
            choice,
            changed: Some(Instant::now() - DEBOUNCE),
            job: None,
            result: None,
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        if let Some((choice, rx)) = &self.job
            && let Ok(r) = rx.try_recv()
        {
            self.result = Some((*choice, r));
            self.job = None;
        }
        if self.job.is_none() && self.changed.is_some_and(|t| t.elapsed() >= DEBOUNCE) {
            self.changed = None;
            let (tx, rx) = channel();
            let (host, src, target, precision) = (
                self.host.clone(),
                self.source.clone(),
                self.target.clone(),
                self.choice.precision(),
            );
            std::thread::spawn(move || {
                let _ = tx.send(compute(&host, &src, &target, precision));
            });
            self.job = Some((self.choice, rx));
        }
        if self.job.is_some() || self.changed.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    /// The computed file for the choice on screen, if it is ready.
    fn ready(&self) -> Option<&Computed> {
        match &self.result {
            Some((c, Ok(done))) if *c == self.choice && self.changed.is_none() => Some(done),
            _ => None,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Outcome {
        self.poll(ctx);
        let before = self.choice;
        let mut save = false;
        let mut cancel = false;
        let modal = egui::Modal::new(Id::unique("mesh-precision")).show(ctx, |ui| {
            ui.set_width(number("space.8") * 6.0);
            ui.spacing_mut().item_spacing.y = number("space.2");
            ui.label(
                RichText::new("MESH PRECISION")
                    .size(11.0)
                    .color(color("core.line"))
                    .extra_letter_spacing(1.5),
            );
            let target = self
                .target
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            ui.label(format!("{}  →  {target}", self.source.name));
            ui.add_space(number("space.2"));
            ui.horizontal(|ui| {
                for (p, label) in [
                    (Preset::Coarse, "Coarse"),
                    (Preset::Normal, "Normal"),
                    (Preset::Fine, "Fine"),
                ] {
                    ui.radio_value(&mut self.choice.preset, p, label);
                }
            });
            ui.radio_value(&mut self.choice.preset, Preset::Custom, "Custom");
            let custom = self.choice.preset == Preset::Custom;
            if !custom {
                // Show the preset's values in the fields.
                let p = self.choice.precision();
                (self.choice.deviation_mm, self.choice.angle_deg) =
                    (p.max_deviation_mm, p.max_angle_deg);
            }
            egui::Grid::new("precision-fields")
                .num_columns(2)
                .spacing([number("space.3"), number("space.2")])
                .show(ui, |ui| {
                    ui.label("Max. deviation");
                    ui.add_enabled(
                        custom,
                        egui::DragValue::new(&mut self.choice.deviation_mm)
                            .range(0.001..=10.0)
                            .speed(0.001)
                            .max_decimals(3)
                            .suffix(" mm"),
                    );
                    ui.end_row();
                    ui.label("Max. angle");
                    ui.add_enabled(
                        custom,
                        egui::DragValue::new(&mut self.choice.angle_deg)
                            .range(1.0..=45.0)
                            .speed(0.1)
                            .max_decimals(1)
                            .suffix(" °"),
                    );
                    ui.end_row();
                });
            ui.add_space(number("space.2"));
            let line = match (&self.result, self.ready()) {
                (_, Some(done)) => RichText::new(format!(
                    "≈ {} triangles · ≈ {}",
                    group_digits(done.triangles),
                    file_size(done.bytes())
                )),
                (Some((c, Err(e))), None) if *c == self.choice => {
                    RichText::new(e.clone()).color(color("semantic.danger"))
                }
                _ => RichText::new("Computing…").color(color("core.line")),
            };
            ui.label(line);
            ui.add_space(number("space.3"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let ready = self.ready().is_some();
                save = ui.add_enabled(ready, egui::Button::new("Save")).clicked()
                    || (ready && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                cancel = ui.button("Cancel").clicked();
            });
        });
        if self.choice != before {
            self.changed = Some(Instant::now());
        }
        if cancel || modal.should_close() {
            return Outcome::Cancel;
        }
        if save && let Some((choice, Ok(done))) = self.result.take() {
            return Outcome::Save(done, choice);
        }
        Outcome::Open
    }
}

/// 48200 → "48 200".
fn group_digits(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Decimal units, as Finder shows sizes.
fn file_size(bytes: usize) -> String {
    match bytes {
        b if b >= 1_000_000 => format!("{:.1} MB", b as f64 / 1e6),
        b if b >= 1_000 => format!("{:.0} KB", b as f64 / 1e3),
        b => format!("{b} bytes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_and_custom_values() {
        assert_eq!(Choice::default().precision(), Precision::NORMAL);
        let fine = Choice {
            preset: Preset::Fine,
            deviation_mm: 3.0,
            angle_deg: 3.0,
        };
        assert_eq!(
            fine.precision(),
            Precision::FINE,
            "a preset ignores the fields"
        );
        let custom = Choice {
            preset: Preset::Custom,
            deviation_mm: 0.0,
            angle_deg: 90.0,
        };
        assert_eq!(
            custom.precision(),
            Precision {
                max_deviation_mm: 0.001,
                max_angle_deg: 45.0
            }
        );
    }

    #[test]
    fn numbers_read_well() {
        assert_eq!(group_digits(48200), "48 200");
        assert_eq!(group_digits(1234567), "1 234 567");
        assert_eq!(group_digits(999), "999");
        assert_eq!(file_size(2_400_000), "2.4 MB");
        assert_eq!(file_size(48_000), "48 KB");
    }

    #[test]
    fn sheet_numbers_are_the_saved_file() {
        // SC-007: the triangle count shown is the one in the file Save writes.
        let host = PluginHost::with_builtins().unwrap();
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../samples/step/bracket.step"
        ))
        .unwrap();
        let src = Source {
            bytes: Arc::new(bytes),
            name: "bracket.step".into(),
            up: None,
        };
        let target = std::env::temp_dir().join("vitrine-precision-test.stl");
        for p in [Precision::COARSE, Precision::FINE] {
            let done = compute(&host, &src, &target, p).unwrap();
            let in_file = u32::from_le_bytes(done.out.data[80..84].try_into().unwrap()) as usize;
            assert_eq!(done.triangles, in_file);
            assert_eq!(done.bytes(), 84 + 50 * in_file);
        }
    }

    #[test]
    fn reorientation_reaches_the_saved_mesh() {
        let host = PluginHost::with_builtins().unwrap();
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../samples/step/bracket.step"
        ))
        .unwrap();
        let target = std::env::temp_dir().join("vitrine-precision-test.stl");
        let height = |up: Option<Vec3>| {
            let src = Source {
                bytes: Arc::new(bytes.clone()),
                name: "bracket.step".into(),
                up,
            };
            let done = compute(&host, &src, &target, Precision::COARSE).unwrap();
            let zs = done.out.data[84..].chunks(50).flat_map(|t| {
                (0..3).map(move |v| {
                    let o = 12 + v * 12 + 8;
                    f32::from_le_bytes(t[o..o + 4].try_into().unwrap())
                })
            });
            let (lo, hi) = zs.fold((f32::MAX, f32::MIN), |(l, h), z| (l.min(z), h.max(z)));
            hi - lo
        };
        // The bracket is 21 mm tall; with +Y as up its 50 mm depth stands upright.
        assert!((height(None) - 21.0).abs() < 0.01);
        assert!((height(Some(Vec3::Y)) - 50.0).abs() < 0.01);
    }
}
