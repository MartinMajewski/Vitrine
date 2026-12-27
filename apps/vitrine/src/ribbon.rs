//! The ribbon (024): tabs of command groups along the top of the window. Groups are fitted to
//! the width with SolidCraft's layout ([`layout::fit`]): buttons narrow, hand their last buttons
//! to the group's drop-down, collapse to one button, and the last groups go into a » menu.
mod layout;

use crate::commands::Action;
use crate::panels::{Layout, Tab};
use eframe::egui::{self, Align2, FontId, Sense, Stroke, vec2};
use glam::Vec3;
use layout::{ButtonSize, Fit, PanelSize};
use vitrine_render::{Display, Lighting, Preset, Shadows};
use vitrine_theme::{color, icons, number};

pub struct Button {
    pub icon: &'static str,
    pub label: &'static str,
    pub action: Action,
    pub selected: bool,
    pub enabled: bool,
}

pub struct Group {
    pub name: &'static str,
    pub buttons: Vec<Button>,
}

/// What the ribbon shows as selected or enabled.
pub struct State<'a> {
    pub has_model: bool,
    pub display: Display,
    pub wireframe_ok: bool,
    pub lighting: &'a Lighting,
    pub show_grid: bool,
    pub stats: bool,
    pub meshy: bool,
}

const TABS: [(Tab, &str); 4] = [
    (Tab::View, "View"),
    (Tab::Display, "Display"),
    (Tab::Lighting, "Lighting"),
    (Tab::Online, "Online"),
];

/// The Meshy button's icon: [`draw_button`] draws a mark in its place (the icon font has none;
/// no official artwork is shipped, 029). Menus fall back to the letter.
pub const MESHY_MARK: &str = "M";

fn button(icon: &'static str, label: &'static str, action: Action, selected: bool) -> Button {
    Button {
        icon,
        label,
        action,
        selected,
        enabled: true,
    }
}

/// The groups of a tab, built from the app's state.
pub fn groups(tab: Tab, s: &State) -> Vec<Group> {
    match tab {
        Tab::View => {
            let mut navigate = vec![
                button(
                    icons::FRAME_CORNERS,
                    "Frame Model",
                    Action::FrameModel,
                    false,
                ),
                button(icons::HOUSE, "Home", Action::HomeView, false),
            ];
            for b in &mut navigate {
                b.enabled = s.has_model;
            }
            vec![
                Group {
                    name: "Navigate",
                    buttons: navigate,
                },
                Group {
                    name: "Views",
                    buttons: vec![
                        button(
                            icons::SQUARE,
                            "Front",
                            Action::StandardView(-Vec3::Y),
                            false,
                        ),
                        button(icons::SQUARE, "Top", Action::StandardView(Vec3::Z), false),
                        button(icons::SQUARE, "Right", Action::StandardView(Vec3::X), false),
                        button(
                            icons::CUBE,
                            "Iso",
                            Action::StandardView(Vec3::new(1., -1., 1.)),
                            false,
                        ),
                    ],
                },
                Group {
                    name: "Info",
                    buttons: vec![button(
                        icons::CHART_BAR,
                        "Statistics",
                        Action::Statistics,
                        s.stats,
                    )],
                },
            ]
        }
        Tab::Display => {
            let wire = matches!(s.display, Display::Wireframe { .. });
            let mut wireframe = button(
                icons::POLYGON,
                "Wireframe",
                Action::Display(Display::Wireframe { cull_back: true }),
                wire,
            );
            wireframe.enabled = s.wireframe_ok;
            let mut back = button(
                icons::CIRCLE_DASHED,
                "Hide Back Edges",
                Action::HideBackEdges,
                matches!(s.display, Display::Wireframe { cull_back: true }),
            );
            back.enabled = wire;
            vec![
                Group {
                    name: "Mode",
                    buttons: vec![
                        button(
                            icons::CUBE,
                            "Textured",
                            Action::Display(Display::Textured),
                            s.display == Display::Textured,
                        ),
                        button(
                            icons::PALETTE,
                            "Colours Only",
                            Action::Display(Display::VertexColors),
                            s.display == Display::VertexColors,
                        ),
                        wireframe,
                    ],
                },
                Group {
                    name: "Options",
                    buttons: vec![
                        back,
                        button(icons::GRID_FOUR, "Grid", Action::ToggleGrid, s.show_grid),
                    ],
                },
            ]
        }
        Tab::Lighting => {
            let l = s.lighting;
            let preset = |icon, label, p| button(icon, label, Action::Lighting(p), l.preset == p);
            vec![
                Group {
                    name: "Presets",
                    buttons: vec![
                        preset(icons::LIGHTBULB, "Studio", Preset::Studio),
                        preset(icons::SUN, "Sky", Preset::Sky),
                        preset(icons::MOON, "Night", Preset::Night),
                        preset(icons::SQUARE, "Flat", Preset::Flat),
                    ],
                },
                Group {
                    name: "Effects",
                    buttons: vec![
                        button(
                            icons::CIRCLE_HALF,
                            "Shadows",
                            Action::ToggleShadows,
                            l.shadows != Shadows::Off,
                        ),
                        button(
                            icons::CIRCLE_DASHED,
                            "Ambient Occlusion",
                            Action::ToggleAo,
                            l.ao,
                        ),
                        button(icons::CLOUD, "Sky", Action::ToggleSky, l.sky),
                        button(icons::SLIDERS, "More…", Action::PropertiesPanel, false),
                    ],
                },
            ]
        }
        Tab::Online => vec![Group {
            name: "Online Services",
            buttons: vec![button(MESHY_MARK, "Meshy", Action::MeshyPanel, s.meshy)],
        }],
    }
}

fn label_size() -> f32 {
    number("typography.size.xs")
}

/// One large button: icon above its (wrapped) label. Returns whether it was clicked.
fn draw_button(ui: &mut egui::Ui, b: &Button, width: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, layout::BUTTON_HEIGHT),
        if b.enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let painter = ui.painter_at(rect);
    let ink = if !b.enabled {
        color("ramp.graphite.500")
    } else if b.selected {
        color("core.line")
    } else {
        color("core.text")
    };
    if b.selected || (b.enabled && response.hovered()) {
        painter.rect_filled(
            rect.shrink(1.0),
            number("radius.sm"),
            color(if b.selected {
                "ramp.graphite.300"
            } else {
                "ramp.graphite.200"
            }),
        );
    }
    let icon_at = rect.center_top() + vec2(0., 17.);
    if b.icon == MESHY_MARK {
        meshy_mark(&painter, icon_at, number("typography.size.xl"), ink);
    } else {
        painter.text(
            icon_at,
            Align2::CENTER_CENTER,
            b.icon,
            FontId::proportional(number("typography.size.xl")),
            ink,
        );
    }
    let lines = layout::button_lines(
        &painter,
        b.label,
        width - layout::BUTTON_LABEL_PADDING,
        label_size(),
    );
    let mut job = egui::text::LayoutJob::simple(
        lines.join("\n"),
        FontId::proportional(label_size()),
        ink,
        f32::INFINITY,
    );
    job.halign = egui::Align::Center;
    let galley = painter.layout_job(job);
    painter.galley(
        egui::pos2(rect.center().x, rect.top() + layout::BUTTON_LABEL_TOP),
        galley,
        ink,
    );
    response.clicked()
}

/// A simple monochrome mark for Meshy: two peaks over a base line, `size` points wide.
fn meshy_mark(painter: &egui::Painter, center: egui::Pos2, size: f32, ink: egui::Color32) {
    let (w, h) = (size * 0.5, size * 0.38);
    let p = |x: f32, y: f32| center + vec2(x * w, y * h);
    let stroke = Stroke::new((size / 12.).max(1.5), ink);
    painter.line(
        vec![p(-1., 1.), p(-0.5, -1.), p(0., 0.2), p(0.5, -1.), p(1., 1.)],
        stroke,
    );
    painter.line_segment([p(-1.15, 1.), p(1.15, 1.)], stroke);
}

/// Menu entries for buttons that don't fit.
fn menu_entries(ui: &mut egui::Ui, buttons: &[Button], out: &mut Vec<Action>) {
    for b in buttons {
        let text = format!("{}  {}", b.icon, b.label);
        if ui
            .add_enabled(b.enabled, egui::Button::selectable(b.selected, text))
            .clicked()
        {
            out.push(b.action.clone());
            ui.close();
        }
    }
}

/// The tab row and, when expanded, the active tab's groups. Returns the chosen commands.
pub fn show(ui: &mut egui::Ui, layout: &mut Layout, s: &State) -> Vec<Action> {
    let mut out = Vec::new();
    ui.horizontal(|ui| {
        for (tab, name) in TABS {
            let r = ui.add(egui::Button::selectable(
                layout.tab == tab,
                egui::RichText::new(name).size(number("typography.size.sm")),
            ));
            if r.double_clicked() {
                out.push(Action::ToggleRibbon);
            } else if r.clicked() {
                layout.tab = tab;
                out.push(Action::FocusTabProperties);
                if !layout.ribbon {
                    out.push(Action::ToggleRibbon);
                }
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (icon, tip) = if layout.ribbon {
                (icons::CARET_UP, "Collapse the ribbon")
            } else {
                (icons::CARET_DOWN, "Expand the ribbon")
            };
            if ui.button(icon).on_hover_text(tip).clicked() {
                out.push(Action::ToggleRibbon);
            }
        });
    });
    if !layout.ribbon {
        return out;
    }
    let groups = groups(layout.tab, s);
    let painter = ui.painter().clone();
    let sizes: Vec<PanelSize> = groups
        .iter()
        .map(|g| PanelSize {
            buttons: g
                .buttons
                .iter()
                .map(|b| ButtonSize {
                    width: layout::button_width(&painter, b.label, label_size()),
                    min_width: layout::BUTTON_MIN_WIDTH,
                })
                .collect(),
        })
        .collect();
    let plans = layout::fit(&sizes, ui.available_width());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = layout::BUTTON_GAP;
        let mut more: Vec<&Group> = Vec::new();
        for (g, plan) in groups.iter().zip(&plans) {
            if plan.fit == Fit::More {
                more.push(g);
                continue;
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| match plan.fit {
                    Fit::Buttons => {
                        for (b, w) in g.buttons.iter().zip(&plan.widths).take(plan.shown) {
                            if draw_button(ui, b, *w) {
                                out.push(b.action.clone());
                            }
                        }
                        if plan.shown < g.buttons.len() {
                            ui.menu_button(icons::CARET_DOWN, |ui| {
                                menu_entries(ui, &g.buttons[plan.shown..], &mut out);
                            });
                        }
                    }
                    Fit::Collapsed | Fit::More => {
                        let first = &g.buttons[0];
                        ui.menu_button(format!("{}\n{}", first.icon, g.name), |ui| {
                            menu_entries(ui, &g.buttons, &mut out);
                        });
                    }
                });
                let name = g.name.to_uppercase();
                // A group is at least as wide as its name ("ONLINE SERVICES" over one button).
                let name_width = painter
                    .layout_no_wrap(
                        name.clone(),
                        FontId::proportional(label_size()),
                        color("core.muted"),
                    )
                    .size()
                    .x;
                ui.add_sized(
                    [
                        ui.min_rect().width().max(name_width),
                        layout::SECTION_HEIGHT,
                    ],
                    egui::Label::new(
                        egui::RichText::new(name)
                            .size(label_size())
                            .color(color("core.muted")),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
            });
            let x = ui.cursor().left();
            let r = ui.min_rect();
            ui.painter().line_segment(
                [egui::pos2(x, r.top() + 4.), egui::pos2(x, r.bottom() - 4.)],
                Stroke::new(1., color("semantic.border")),
            );
        }
        if !more.is_empty() {
            ui.menu_button("»", |ui| {
                for g in more {
                    ui.label(egui::RichText::new(g.name).color(color("core.muted")));
                    menu_entries(ui, &g.buttons, &mut out);
                }
            });
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(l: &Lighting) -> State<'_> {
        State {
            has_model: true,
            display: Display::Textured,
            wireframe_ok: true,
            lighting: l,
            show_grid: true,
            stats: false,
            meshy: false,
        }
    }

    #[test]
    fn tabs_carry_the_commands_of_the_spec() {
        let l = Lighting::default();
        let s = state(&l);
        let actions = |t| -> Vec<Action> {
            groups(t, &s)
                .into_iter()
                .flat_map(|g| g.buttons)
                .map(|b| b.action)
                .collect()
        };
        let view = actions(Tab::View);
        assert!(view.contains(&Action::FrameModel) && view.contains(&Action::HomeView));
        assert!(view.contains(&Action::StandardView(Vec3::Z)));
        assert!(view.contains(&Action::Statistics));
        let display = actions(Tab::Display);
        assert!(display.contains(&Action::Display(Display::VertexColors)));
        assert!(display.contains(&Action::ToggleGrid));
        let light = actions(Tab::Lighting);
        for p in [Preset::Studio, Preset::Sky, Preset::Night, Preset::Flat] {
            assert!(light.contains(&Action::Lighting(p)));
        }
        for a in [Action::ToggleShadows, Action::ToggleAo, Action::ToggleSky] {
            assert!(light.contains(&a));
        }
        assert_eq!(actions(Tab::Online), [Action::MeshyPanel]);
        // The active preset is marked.
        let studio = groups(Tab::Lighting, &s).remove(0).buttons.remove(0);
        assert!(studio.selected);
    }

    #[test]
    fn lighting_fits_at_800_and_collapses_when_narrow() {
        let l = Lighting::default();
        let s = state(&l);
        let sizes = |t| -> Vec<PanelSize> {
            groups(t, &s)
                .iter()
                .map(|g| PanelSize {
                    buttons: g
                        .buttons
                        .iter()
                        .map(|_| ButtonSize {
                            width: layout::BUTTON_MAX_WIDTH,
                            min_width: layout::BUTTON_MIN_WIDTH,
                        })
                        .collect(),
                })
                .collect()
        };
        let wide = layout::fit(&sizes(Tab::Lighting), 800.);
        assert!(wide.iter().all(|p| p.fit == Fit::Buttons));
        let narrow = layout::fit(&sizes(Tab::Lighting), 200.);
        assert!(narrow.iter().any(|p| p.fit != Fit::Buttons));
    }
}
