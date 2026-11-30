//! Look panel (owner's pick "A", 2026-11-30): presets first, then foldable groups of sliders.

use eframe::egui::{self, RichText, Slider};
use vitrine_render::{Display, Light, Lighting, Preset, Shadows};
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

pub fn ui(ui: &mut egui::Ui, l: &mut Lighting, display: &mut Display, wireframe: bool) {
    ui.horizontal(|ui| {
        ui.selectable_value(display, Display::Textured, "Textured");
        ui.selectable_value(display, Display::VertexColors, "Colours only");
        let is_wire = matches!(display, Display::Wireframe { .. });
        let r = ui
            .add_enabled(wireframe, egui::Button::selectable(is_wire, "Wireframe"))
            .on_disabled_hover_text("This GPU can't draw wireframes");
        if r.clicked() && !is_wire {
            *display = Display::Wireframe { cull_back: true };
        }
    });
    if let Display::Wireframe { cull_back } = display {
        ui.checkbox(cull_back, "Hide back edges");
    }
    ui.separator();
    ui.horizontal(|ui| {
        for (p, label) in [
            (Preset::Studio, "Studio"),
            (Preset::Sky, "Sky"),
            (Preset::Night, "Night"),
            (Preset::Flat, "Flat"),
        ] {
            if ui.selectable_label(l.preset == p, label).clicked() {
                *l = Lighting::preset(p);
            }
        }
    });
    ui.add_space(4.0);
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
