//! Detailed look values (lights, shadows, AO, environment) for the Properties panel (024); the
//! presets and on/off switches live in the ribbon.

use crate::panels::Tab;
use eframe::egui::{self, RichText, Slider};
use vitrine_render::{Display, Light, Lighting, Shadows};
use vitrine_theme::color;

fn light_sliders(ui: &mut egui::Ui, name: &str, l: &mut Light) {
    ui.label(RichText::new(name).color(color("core.muted")));
    ui.add(Slider::new(&mut l.intensity, 0.0..=8.0).text("intensity"));
    ui.add(
        Slider::new(&mut l.azimuth, -180.0..=180.0)
            .suffix("°")
            .text("around"),
    );
    ui.add(
        Slider::new(&mut l.elevation, -10.0..=89.0)
            .suffix("°")
            .text("height"),
    );
}

/// The active ribbon tab's detailed values, for the Properties panel.
pub fn details(
    ui: &mut egui::Ui,
    tab: Tab,
    l: &mut Lighting,
    display: &mut Display,
    stats: &mut bool,
) {
    match tab {
        Tab::Lighting => lighting(ui, l),
        Tab::Display => {
            if let Display::Wireframe { cull_back } = display {
                ui.checkbox(cull_back, "Hide back edges");
            } else {
                ui.label(
                    RichText::new("No options for this display mode.").color(color("core.muted")),
                );
            }
        }
        Tab::View => {
            ui.checkbox(stats, "Show statistics in the status bar");
        }
        Tab::Online => {
            ui.label(RichText::new("No options for online services.").color(color("core.muted")));
        }
    }
}

fn lighting(ui: &mut egui::Ui, l: &mut Lighting) {
    egui::CollapsingHeader::new("Light")
        .default_open(true)
        .show(ui, |ui| {
            light_sliders(ui, "Key", &mut l.key);
            egui::CollapsingHeader::new("Fill and rim").show(ui, |ui| {
                light_sliders(ui, "Fill", &mut l.fill);
                light_sliders(ui, "Rim", &mut l.rim);
            });
            ui.checkbox(&mut l.follow_camera, "Lights turn with the camera");
        });
    egui::CollapsingHeader::new("Shadows")
        .default_open(true)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (s, label) in [
                    (Shadows::Off, "Off"),
                    (Shadows::Hard, "Hard"),
                    (Shadows::Soft, "Soft"),
                ] {
                    ui.selectable_value(&mut l.shadows, s, label);
                }
            });
            if l.shadows == Shadows::Soft {
                ui.add(Slider::new(&mut l.softness, 1.0..=10.0).text("softness"));
            }
        });
    egui::CollapsingHeader::new("Ambient occlusion").show(ui, |ui| {
        ui.checkbox(&mut l.ao, "On");
        ui.add_enabled_ui(l.ao, |ui| {
            ui.add(Slider::new(&mut l.ao_radius, 0.01..=0.25).text("radius"));
            ui.add(Slider::new(&mut l.ao_strength, 0.0..=2.0).text("strength"));
        });
    });
    egui::CollapsingHeader::new("Environment").show(ui, |ui| {
        ui.checkbox(&mut l.sky, "Show sky");
        ui.add(Slider::new(&mut l.ambient, 0.0..=2.0).text("ambient"));
        ui.add(
            Slider::new(&mut l.exposure, -3.0..=3.0)
                .suffix(" EV")
                .text("exposure"),
        );
    });
}
