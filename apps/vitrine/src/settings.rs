//! The Settings window. Section "3D mouse" (006, owner's pick "A"): one row per axis with a live
//! deflection bar, the camera action it drives, Reverse, the speed at full deflection and the curve.

use crate::navigation::cap_settings::{AXIS_NAMES, Action, CapSettings, Curve, SpeedScale, shape};
use eframe::egui::{self, Align2, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use vitrine_theme::color;

pub fn window(
    ctx: &egui::Context,
    open: &mut bool,
    s: &mut CapSettings,
    live: [f32; 6],
    connected: bool,
) {
    let title = RichText::new("SETTINGS")
        .size(11.0)
        .color(color("core.line"))
        .extra_letter_spacing(1.5);
    egui::Window::new(title).open(open).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).resizable(false).collapsible(false).show(ctx, |ui| {
        let muted = |t: &str| RichText::new(t).color(color("core.muted"));
        ui.horizontal(|ui| {
            ui.label(RichText::new("3D mouse").strong());
            if connected {
                ui.label(RichText::new("connected").color(color("semantic.success")));
            } else {
                ui.label(muted("no 3D mouse found"));
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Speed");
            ui.selectable_value(&mut s.scale, SpeedScale::Absolute, "Absolute").on_hover_text("The m/s value is the speed in the scene.");
            ui.selectable_value(&mut s.scale, SpeedScale::PerMetre, "Per metre of distance")
                .on_hover_text("The m/s value is the speed with the camera 1 m from its target; closer is slower.");
            ui.add_space(12.0);
            curve_graph(ui);
        });
        ui.add_space(4.0);
        egui::Grid::new("cap axes").num_columns(6).spacing([12.0, 6.0]).striped(true).show(ui, |ui| {
            for h in ["Axis", "Live", "Action", "Reverse", "Full deflection", "Curve"] {
                ui.label(muted(h));
            }
            ui.end_row();
            for (i, name) in AXIS_NAMES.iter().enumerate() {
                let a = &mut s.axes[i];
                ui.label(*name);
                live_bar(ui, live[i]);
                let before = a.action;
                egui::ComboBox::from_id_salt(("cap action", i)).selected_text(a.action.label()).width(110.0).show_ui(ui, |ui| {
                    for action in Action::ALL {
                        ui.selectable_value(&mut a.action, action, action.label());
                    }
                });
                // m/s and °/s don't convert into each other: start the new kind at its default.
                if a.action.is_turn() != before.is_turn() {
                    a.full_speed = a.action.default_speed();
                }
                ui.checkbox(&mut a.reversed, "");
                ui.horizontal(|ui| {
                    if a.action == Action::None {
                        ui.label(muted("–"));
                    } else if !a.action.is_turn() {
                        ui.add(egui::DragValue::new(&mut a.full_speed).speed(0.005).range(0.001..=20.0).fixed_decimals(3).suffix(" m/s"));
                        let hint = match s.scale {
                            SpeedScale::Absolute => format!("{:.0} mm/s", a.full_speed * 1000.0),
                            SpeedScale::PerMetre => "at 1 m".into(),
                        };
                        ui.label(muted(&hint));
                    } else {
                        ui.add(egui::DragValue::new(&mut a.full_speed).speed(1.0).range(1.0..=720.0).fixed_decimals(0).suffix(" °/s"));
                    }
                });
                ui.horizontal(|ui| {
                    for (c, label) in [(Curve::Linear, "Lin"), (Curve::Progressive, "Prog"), (Curve::Degressive, "Degr")] {
                        ui.selectable_value(&mut a.curve, c, label);
                    }
                });
                ui.end_row();
            }
        });
        ui.add_space(6.0);
        if ui.button("Reset to defaults").clicked() {
            *s = CapSettings::default();
        }
    });
}

/// Deflection -1..1 as a bar growing from the centre.
fn live_bar(ui: &mut egui::Ui, v: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(70.0, 8.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 4.0, color("ramp.graphite.300"));
    let mid = rect.center().x;
    let end = mid + v.clamp(-1.0, 1.0) * rect.width() * 0.5;
    if (end - mid).abs() > 0.5 {
        p.rect_filled(
            Rect::from_x_y_ranges(mid.min(end)..=mid.max(end), rect.y_range()),
            4.0,
            color("core.accent"),
        );
    }
}

/// The three response curves, with a legend.
fn curve_graph(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(64.0, 40.0), Sense::hover());
    let p = ui.painter();
    p.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, color("semantic.border")),
        egui::StrokeKind::Inside,
    );
    for (curve, c) in [
        (Curve::Linear, color("core.muted")),
        (Curve::Progressive, color("core.accent")),
        (Curve::Degressive, color("core.line")),
    ] {
        let points = (0..=24)
            .map(|k| {
                let x = k as f32 / 24.0;
                Pos2::new(
                    rect.left() + 3.0 + x * (rect.width() - 6.0),
                    rect.bottom() - 3.0 - shape(curve, x) * (rect.height() - 6.0),
                )
            })
            .collect();
        p.add(Shape::line(points, Stroke::new(1.5, c)));
    }
    ui.vertical(|ui| {
        for (label, c) in [
            ("Lin", "core.muted"),
            ("Prog", "core.accent"),
            ("Degr", "core.line"),
        ] {
            ui.label(RichText::new(label).size(11.0).color(color(c)));
        }
    });
}
