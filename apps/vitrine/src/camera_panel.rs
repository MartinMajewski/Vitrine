//! Camera settings view in the right-side Properties inspector (Feature 031): Zoom & Dolly,
//! sidebar-formatted 3D Mouse axis cards, and Gamepad mappings.

use crate::gamepad::{DEADZONE_RANGE, GamepadSettings, SPEED_RANGE as PAD_SPEED_RANGE};
use crate::navigation::Navigation;
use crate::navigation::camera_settings::{CameraSettings, SPEED_RANGE as CAM_SPEED_RANGE};
use crate::navigation::cap_settings::{AXIS_NAMES, Action, CapSettings, Curve, SpeedScale, shape};
use eframe::egui::{self, Frame, Pos2, Rect, RichText, Sense, Shape, Slider, Stroke, Vec2};
use vitrine_theme::{color, number};

/// Renders the Camera inspector sections (`Zoom & Dolly`, `3D Mouse`, `Gamepad`) inside the
/// right-side Properties panel, formatted to fit cleanly at 280 pt without horizontal clipping.
pub fn show(ui: &mut egui::Ui, nav: &mut Navigation) {
    let max_w = ui.available_width();
    ui.set_max_width(max_w);
    let s1 = number("space.1");
    ui.spacing_mut().indent = s1;
    let slider_w = (max_w - 160.0).max(52.0);
    ui.spacing_mut().slider_width = slider_w;

    egui::CollapsingHeader::new(RichText::new("Zoom & Dolly").strong())
        .default_open(true)
        .show(ui, |ui| zoom_dolly_section(ui, nav));

    let (live, cap_connected) = (nav.cap_live, nav.cap_connected());
    egui::CollapsingHeader::new(RichText::new("3D Mouse").strong())
        .default_open(true)
        .show(ui, |ui| {
            cap_section(ui, &mut nav.cap_settings, live, cap_connected)
        });

    let pad_connected = nav.pad_connected();
    egui::CollapsingHeader::new(RichText::new("Gamepad").strong())
        .default_open(true)
        .show(ui, |ui| {
            gamepad_section(ui, &mut nav.gamepad_settings, pad_connected)
        });
}

fn zoom_dolly_section(ui: &mut egui::Ui, nav: &mut Navigation) {
    ui.horizontal(|ui| {
        let mut upright = nav.camera_settings.upright_lock;
        if ui
            .checkbox(&mut upright, "Upright lock")
            .on_hover_text("Keep Free camera rotation level with world +Z")
            .changed()
        {
            nav.set_upright_lock(upright);
        }
        if ui
            .button("Reset up")
            .on_hover_text("Level the camera horizon to world +Z")
            .clicked()
        {
            nav.level_upright();
        }
    });
    ui.checkbox(&mut nav.camera_settings.zoom_invert, "Invert zoom")
        .on_hover_text("Reverse scroll wheel and pinch zoom direction");
    ui.add(
        Slider::new(&mut nav.camera_settings.zoom_speed, CAM_SPEED_RANGE)
            .fixed_decimals(2)
            .suffix("×")
            .text("Zoom speed"),
    );
    ui.checkbox(&mut nav.camera_settings.dolly_invert, "Invert dolly")
        .on_hover_text("Reverse 3D mouse forward/backward dolly direction");
    ui.add(
        Slider::new(&mut nav.camera_settings.dolly_speed, CAM_SPEED_RANGE)
            .fixed_decimals(2)
            .suffix("×")
            .text("Dolly speed"),
    );
    ui.add_space(number("space.1"));
    if ui.button("Reset to defaults").clicked() {
        let was_unlocked = !nav.camera_settings.upright_lock;
        nav.camera_settings = CameraSettings::default();
        if was_unlocked {
            nav.level_upright();
        }
    }
}

fn cap_section(ui: &mut egui::Ui, s: &mut CapSettings, live: [f32; 6], connected: bool) {
    let xs = number("typography.size.xs");
    let muted = |t: &str| RichText::new(t).color(color("core.muted"));
    if connected {
        ui.label(RichText::new("connected").color(color("semantic.success")));
    } else {
        ui.label(muted("no 3D mouse found"));
    }
    ui.add_space(number("space.1"));
    ui.horizontal(|ui| {
        ui.label("Speed");
        ui.selectable_value(&mut s.scale, SpeedScale::Absolute, "Absolute")
            .on_hover_text("The m/s value is the speed in the scene.");
        ui.selectable_value(&mut s.scale, SpeedScale::PerMetre, "Per metre")
            .on_hover_text(
                "The m/s value is the speed with the camera 1 m from its target; closer is slower.",
            );
    });
    ui.horizontal(|ui| {
        curve_graph(ui);
    });
    ui.add_space(number("space.1"));
    let card_radius = number("radius.sm").min(255.0) as u8;
    let pad = number("space.1").round() as i8;
    let card_max_w = ui.available_width();
    for (i, name) in AXIS_NAMES.iter().enumerate() {
        let a = &mut s.axes[i];
        Frame::new()
            .fill(color("core.bg"))
            .stroke((1.0, color("semantic.border")))
            .corner_radius(card_radius)
            .inner_margin(egui::Margin::symmetric(pad, pad))
            .show(ui, |ui| {
                ui.style_mut().override_font_id = Some(egui::FontId::proportional(xs));
                ui.set_max_width((card_max_w - number("space.2") - 2.0).max(150.0));
                ui.horizontal(|ui| {
                    ui.label(*name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.checkbox(&mut a.reversed, "Rev")
                            .on_hover_text("Reverse axis direction");
                        live_bar(ui, live[i]);
                    });
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = number("space.1") * 0.75;
                    ui.spacing_mut().interact_size.x = number("space.6");
                    ui.spacing_mut().icon_width = number("space.3");
                    ui.spacing_mut().icon_spacing = number("space.1") * 0.75;
                    ui.spacing_mut().button_padding =
                        Vec2::new(number("space.1") * 0.75, number("space.1") * 0.5);
                    let before = a.action;
                    egui::ComboBox::from_id_salt(("cap action", i))
                        .selected_text(a.action.label())
                        .width(74.0)
                        .truncate()
                        .show_ui(ui, |ui| {
                            for action in Action::ALL {
                                ui.selectable_value(&mut a.action, action, action.label());
                            }
                        });
                    if a.action.is_turn() != before.is_turn() {
                        a.full_speed = a.action.default_speed();
                    }
                    if a.action == Action::None {
                        ui.label(muted("–"));
                    } else if !a.action.is_turn() {
                        let hint = match s.scale {
                            SpeedScale::Absolute => format!("{:.0} mm/s", a.full_speed * 1000.0),
                            SpeedScale::PerMetre => "Speed at 1 m distance".into(),
                        };
                        ui.add(
                            egui::DragValue::new(&mut a.full_speed)
                                .speed(0.005)
                                .range(0.001..=20.0)
                                .fixed_decimals(3)
                                .suffix(" m/s"),
                        )
                        .on_hover_text(hint);
                    } else {
                        ui.add(
                            egui::DragValue::new(&mut a.full_speed)
                                .speed(1.0)
                                .range(1.0..=720.0)
                                .fixed_decimals(0)
                                .suffix(" °/s"),
                        );
                    }
                    ui.scope(|ui| {
                        ui.spacing_mut().interact_size.x = 0.0;
                        ui.spacing_mut().item_spacing.x = number("space.1") * 0.5;
                        ui.spacing_mut().button_padding =
                            Vec2::new(number("space.1") * 0.5, number("space.1") * 0.25);
                        for (c, label) in [
                            (Curve::Linear, "Lin"),
                            (Curve::Progressive, "Prog"),
                            (Curve::Degressive, "Degr"),
                        ] {
                            ui.selectable_value(&mut a.curve, c, label);
                        }
                    });
                });
            });
        ui.add_space(number("space.1") * 0.5);
    }
    ui.add_space(number("space.1"));
    if ui.button("Reset to defaults").clicked() {
        *s = CapSettings::default();
    }
}

fn gamepad_section(ui: &mut egui::Ui, pad: &mut GamepadSettings, connected: bool) {
    if connected {
        ui.label(RichText::new("connected").color(color("semantic.success")));
    } else {
        ui.label(RichText::new("no gamepad found").color(color("core.muted")));
    }
    ui.add_space(number("space.1"));
    ui.checkbox(&mut pad.swap_sticks, "Swap sticks")
        .on_hover_text("Swap left (pan/walk) and right (rotate/look) sticks");
    ui.checkbox(&mut pad.invert_rotate_x, "Invert rotate X");
    ui.checkbox(&mut pad.invert_rotate_y, "Invert rotate Y");
    ui.checkbox(&mut pad.invert_pan_x, "Invert pan X");
    ui.checkbox(&mut pad.invert_pan_y, "Invert pan Y");
    ui.checkbox(&mut pad.invert_zoom, "Invert zoom")
        .on_hover_text("Reverse trigger zoom direction");
    ui.add(
        Slider::new(&mut pad.rotate_speed, PAD_SPEED_RANGE)
            .fixed_decimals(2)
            .suffix("×")
            .text("Rotate speed"),
    );
    ui.add(
        Slider::new(&mut pad.pan_speed, PAD_SPEED_RANGE)
            .fixed_decimals(2)
            .suffix("×")
            .text("Pan speed"),
    );
    ui.add(
        Slider::new(&mut pad.zoom_speed, PAD_SPEED_RANGE)
            .fixed_decimals(2)
            .suffix("×")
            .text("Zoom speed"),
    );
    ui.add(
        Slider::new(&mut pad.deadzone, DEADZONE_RANGE)
            .fixed_decimals(2)
            .text("Deadzone"),
    );
    ui.add_space(number("space.1"));
    if ui.button("Reset to defaults").clicked() {
        *pad = GamepadSettings::default();
    }
}

/// Deflection -1..1 as a bar growing from the centre.
fn live_bar(ui: &mut egui::Ui, v: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(42.0, 7.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 3.5, color("ramp.graphite.300"));
    let mid = rect.center().x;
    let end = mid + v.clamp(-1.0, 1.0) * rect.width() * 0.5;
    if (end - mid).abs() > 0.5 {
        p.rect_filled(
            Rect::from_x_y_ranges(mid.min(end)..=mid.max(end), rect.y_range()),
            3.5,
            color("core.accent"),
        );
    }
}

/// The three response curves, with a legend.
fn curve_graph(ui: &mut egui::Ui) {
    let xs = number("typography.size.xs");
    let (rect, _) = ui.allocate_exact_size(Vec2::new(64.0, 38.0), Sense::hover());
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
            ui.label(RichText::new(label).size(xs).color(color(c)));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::RIGHT_WIDTH;

    #[test]
    fn camera_inspector_fits_280pt_sidebar_without_horizontal_overflow() {
        let ctx = egui::Context::default();
        vitrine_theme::apply(&ctx);
        let mut nav = Navigation::new();
        nav.cap_live = [-0.8, 0.5, 0.0, 0.25, -1.0, 0.4];
        let mut content_width = 0.0_f32;
        for _ in 0..3 {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 500.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                egui::Panel::right("test-properties")
                    .exact_size(RIGHT_WIDTH)
                    .frame(
                        Frame::new()
                            .fill(color("core.surface"))
                            .stroke((1.0, color("semantic.border")))
                            .inner_margin(egui::Margin::same(8)),
                    )
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            show(ui, &mut nav);
                            content_width = ui.min_rect().width();
                        });
                    });
            });
            out.textures_delta.clear();
        }
        assert!(
            content_width <= RIGHT_WIDTH - 16.0,
            "camera inspector overflowed 280 pt sidebar margins: {content_width}"
        );
    }
}
