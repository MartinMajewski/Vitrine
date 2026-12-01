//! The docked layout (024): ribbon, scene panel (left), properties (right), status bar.
use serde::{Deserialize, Serialize};

pub const LAYOUT_KEY: &str = "layout.v1";
/// Side panel default widths and the width of a collapsed panel's strip, in points.
pub const LEFT_WIDTH: f32 = 260.0;
pub const RIGHT_WIDTH: f32 = 280.0;
pub const COLLAPSED_WIDTH: f32 = 28.0;
/// Before 024: [Scene, Look] window visibility.
const OLD_PANELS_KEY: &str = "panels.v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    View,
    Display,
    #[default]
    Lighting,
}

/// Which parts of the layout are expanded, and the ribbon's tab; saved between launches.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub ribbon: bool,
    pub left: bool,
    pub right: bool,
    pub tab: Tab,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            ribbon: true,
            left: true,
            right: true,
            tab: Tab::default(),
        }
    }
}

impl Layout {
    /// The saved layout, or the old Scene/Look window visibility for the side panels.
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        let Some(st) = storage else {
            return Self::default();
        };
        eframe::get_value(st, LAYOUT_KEY).unwrap_or_else(|| {
            let [left, right] = eframe::get_value(st, OLD_PANELS_KEY).unwrap_or([true; 2]);
            Self {
                left,
                right,
                ..Self::default()
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Mem(HashMap<String, String>);
    impl eframe::Storage for Mem {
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

    /// The 3D view left between ribbon, status bar and side panels at a window size.
    fn view_rect(size: egui::Vec2, layout: Layout) -> (egui::Rect, Vec<egui::Rect>) {
        use eframe::egui;
        let ctx = egui::Context::default();
        vitrine_theme::apply(&ctx);
        let lighting = vitrine_render::Lighting::default();
        let state = crate::ribbon::State {
            has_model: true,
            display: vitrine_render::Display::Textured,
            wireframe_ok: true,
            lighting: &lighting,
            show_grid: true,
            stats: false,
        };
        let mut view = egui::Rect::NOTHING;
        let mut panels = Vec::new();
        for _ in 0..3 {
            let mut l = layout;
            panels.clear();
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                panels.push(
                    egui::Panel::top("ribbon")
                        .show(ui, |ui| crate::ribbon::show(ui, &mut l, &state))
                        .response
                        .rect,
                );
                panels.push(
                    egui::Panel::bottom("status")
                        .show(ui, |ui| ui.label("status"))
                        .response
                        .rect,
                );
                let side = |open: bool, w: f32| if open { w } else { COLLAPSED_WIDTH };
                panels.push(
                    egui::Panel::left("left")
                        .exact_size(side(l.left, LEFT_WIDTH))
                        .show(ui, |_| ())
                        .response
                        .rect,
                );
                panels.push(
                    egui::Panel::right("right")
                        .exact_size(side(l.right, RIGHT_WIDTH))
                        .show(ui, |_| ())
                        .response
                        .rect,
                );
                view = egui::CentralPanel::default().show(ui, |_| ()).response.rect;
            });
            out.textures_delta.clear();
        }
        (view, panels)
    }

    #[test]
    fn the_3d_view_keeps_room_at_the_minimum_window_size() {
        let open = Layout::default();
        let (view, panels) = view_rect(egui::vec2(800., 500.), open);
        assert!(
            view.width() >= 200. && view.height() >= 150.,
            "view {view:?}"
        );
        for (i, a) in panels.iter().enumerate() {
            assert!(
                !a.intersects(view.shrink(1.)),
                "panel {i} overlaps the view"
            );
            for b in &panels[i + 1..] {
                assert!(
                    (a.intersect(*b)).area() < 2. * 800.,
                    "panels overlap: {a:?} {b:?}"
                );
            }
        }
        let closed = Layout {
            ribbon: false,
            left: false,
            right: false,
            tab: Tab::Lighting,
        };
        let (view, _) = view_rect(egui::vec2(1600., 1000.), closed);
        assert!(
            view.area() >= 0.9 * 1600. * 1000.,
            "collapsed view {view:?}"
        );
    }

    #[test]
    fn layout_round_trips_and_falls_back_to_the_old_panels() {
        assert_eq!(Layout::load(None), Layout::default());
        let mut st = Mem::default();
        eframe::set_value(&mut st, OLD_PANELS_KEY, &[false, true]);
        let old = Layout::load(Some(&st));
        assert_eq!((old.left, old.right, old.ribbon), (false, true, true));
        let saved = Layout {
            ribbon: false,
            left: true,
            right: false,
            tab: Tab::View,
        };
        eframe::set_value(&mut st, LAYOUT_KEY, &saved);
        assert_eq!(Layout::load(Some(&st)), saved);
    }
}
