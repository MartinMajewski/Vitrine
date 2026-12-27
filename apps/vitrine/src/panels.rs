//! The docked layout (024): ribbon, scene panel (left), properties (right), status bar.
use serde::{Deserialize, Serialize};

pub const LAYOUT_KEY: &str = "layout.v1";
/// Side panel default widths and the width of a collapsed panel's strip, in points.
pub const LEFT_WIDTH: f32 = 260.0;
pub const RIGHT_WIDTH: f32 = 280.0;
pub const COLLAPSED_WIDTH: f32 = 28.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    View,
    Display,
    #[default]
    Lighting,
    /// Online services: the Meshy library (029).
    Online,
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
            left: false,
            right: false,
            tab: Tab::default(),
        }
    }
}

impl Layout {
    /// The saved ribbon state and tab; the side panels always start collapsed (owner, 2026-12-02).
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        let saved: Self = storage
            .and_then(|st| eframe::get_value(st, LAYOUT_KEY))
            .unwrap_or_default();
        Self {
            left: false,
            right: false,
            ..saved
        }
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
            meshy: false,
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
        let open = Layout {
            left: true,
            right: true,
            ..Layout::default()
        };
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
    fn ribbon_state_is_restored_and_side_panels_start_collapsed() {
        assert_eq!(Layout::load(None), Layout::default());
        assert!(!Layout::default().left && !Layout::default().right);
        let mut st = Mem::default();
        let saved = Layout {
            ribbon: false,
            left: true,
            right: true,
            tab: Tab::View,
        };
        eframe::set_value(&mut st, LAYOUT_KEY, &saved);
        let loaded = Layout::load(Some(&st));
        assert_eq!((loaded.ribbon, loaded.tab), (false, Tab::View));
        assert_eq!((loaded.left, loaded.right), (false, false));
    }

    #[test]
    fn camera_inspector_and_two_row_dock_fit_at_800x500_without_overlap() {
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
            meshy: false,
        };
        let mut nav = crate::navigation::Navigation::new();
        for mode in [
            crate::navigation::Mode::Free,
            crate::navigation::Mode::Turntable,
            crate::navigation::Mode::Game,
        ] {
            nav.set_mode(mode, &ctx);
            let mut view = egui::Rect::NOTHING;
            let mut panels = Vec::new();
            let mut dock_rect = egui::Rect::NOTHING;
            let mut minimap_rect = None;
            let mut inspector_inner_width = 0.0_f32;
            for _ in 0..3 {
                let mut l = Layout {
                    ribbon: true,
                    left: true,
                    right: true,
                    tab: Tab::Lighting,
                };
                panels.clear();
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800., 500.),
                    )),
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
                    panels.push(
                        egui::Panel::left("left")
                            .exact_size(LEFT_WIDTH)
                            .show(ui, |_| ())
                            .response
                            .rect,
                    );
                    panels.push(
                        egui::Panel::right("right")
                            .exact_size(RIGHT_WIDTH)
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    crate::camera_panel::show(ui, &mut nav);
                                    inspector_inner_width = ui.min_rect().width();
                                });
                            })
                            .response
                            .rect,
                    );
                    view = egui::CentralPanel::default().show(ui, |_| ()).response.rect;
                    dock_rect = nav.mode_pill_with_rect(&ctx, view).1;
                    minimap_rect = nav.game_overlay(&ctx, view);
                });
                out.textures_delta.clear();
            }

            assert!(
                inspector_inner_width <= RIGHT_WIDTH - 12.0,
                "Properties Camera inspector overflowed 280 pt width: {inspector_inner_width}"
            );
            assert!(
                view.contains_rect(dock_rect.shrink(1.0)),
                "mode {mode:?} dock {dock_rect:?} extends outside viewport {view:?}"
            );
            for (i, panel) in panels.iter().enumerate() {
                assert!(
                    !panel.intersects(dock_rect.shrink(1.0)),
                    "panel {i} ({panel:?}) overlaps dock {dock_rect:?} in mode {mode:?}"
                );
            }
            if let Some(map) = minimap_rect {
                assert!(
                    view.contains_rect(map.shrink(1.0)),
                    "Game minimap {map:?} extends outside viewport {view:?}"
                );
                for (i, panel) in panels.iter().enumerate() {
                    assert!(
                        !panel.intersects(map.shrink(1.0)),
                        "panel {i} ({panel:?}) overlaps Game minimap {map:?}"
                    );
                }
                assert!(
                    !map.intersects(dock_rect.shrink(1.0)),
                    "Game minimap {map:?} overlaps dock {dock_rect:?}"
                );
            }
            if mode != crate::navigation::Mode::Game {
                let cube = crate::view_cube::bounds(view);
                assert!(
                    !cube.intersects(dock_rect),
                    "ViewCube {cube:?} overlaps dock {dock_rect:?} in mode {mode:?}"
                );
                let s = vitrine_theme::number("space.4");
                let axes_rect = egui::Rect::from_min_max(
                    view.left_bottom() + egui::vec2(s - 6.0, -s * 3.0 - 6.0),
                    view.left_bottom() + egui::vec2(s * 3.0 + 6.0, -s + 6.0),
                );
                let scale_rect = egui::Rect::from_min_max(
                    view.left_bottom() + egui::vec2(s * 4.0, -s * 3.0 - 4.0),
                    view.left_bottom() + egui::vec2(s * 4.0 + 125.0, -s * 1.5),
                );
                assert!(
                    !axes_rect.intersects(dock_rect),
                    "axes {axes_rect:?} overlaps dock {dock_rect:?} in mode {mode:?}"
                );
                assert!(
                    !scale_rect.intersects(dock_rect),
                    "scale bar {scale_rect:?} overlaps dock {dock_rect:?} in mode {mode:?}"
                );
            }
        }
    }
}
