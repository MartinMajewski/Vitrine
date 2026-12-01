// Vendored from SolidCraft (https://github.com/tangency-labs/solidcraft), crates/ui-kit/src/ribbon.rs
// (layout half: fit, collapse, » overflow, label wrapping), commit 3e8251a58b,
// MIT OR Apache-2.0, (c) 2026 SolidCraft contributors. See NOTICE.
// Trimmed for Vitrine: no right-to-left labels, no widget registry or SolidCraft tokens; the
// font size is a parameter.
#![allow(dead_code)] // shortcut: kept whole as vendored; trim when the ribbon's needs settle.

use eframe::egui::{self, FontId};

/// How a panel is drawn on a toolbar that may be too narrow for every button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// Its first buttons (all of them, or the ones that fit); the panel's drop-down lists every
    /// command.
    Buttons,
    /// One button that opens the panel's drop-down (which lists every command, pinned or not).
    Collapsed,
    /// In the » menu at the end of the toolbar.
    More,
}

/// A ribbon button's preferred and minimum widths. The constraint gallery is a fixed-width
/// block; ordinary buttons narrow as their labels wrap and truncate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonSize {
    pub width: f32,
    pub min_width: f32,
}

/// One panel as [`fit`] sees it, in button order (the gallery, if present, is last).
#[derive(Clone, Debug, PartialEq)]
pub struct PanelSize {
    pub buttons: Vec<ButtonSize>,
}

/// Where [`fit`] put a panel: its first buttons and their individual fitted widths.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub fit: Fit,
    pub shown: usize,
    pub widths: Vec<f32>,
}

impl Plan {
    /// Every button at its full width.
    pub fn full(panel: &PanelSize) -> Self {
        Self {
            fit: Fit::Buttons,
            shown: panel.buttons.len(),
            widths: panel.buttons.iter().map(|b| b.width).collect(),
        }
    }

    fn more() -> Self {
        Self {
            fit: Fit::More,
            shown: 0,
            widths: Vec::new(),
        }
    }

    /// The panel's width on the toolbar (0 in the » menu).
    pub fn width(&self) -> f32 {
        match self.fit {
            Fit::More => 0.0,
            Fit::Collapsed => COLLAPSED_WIDTH,
            Fit::Buttons => panel_width(self.widths.get(..self.shown).unwrap_or_default()),
        }
    }
}

/// A panel's width with these individual button widths.
pub fn panel_width(buttons: &[f32]) -> f32 {
    (buttons.iter().sum::<f32>() + buttons.len().saturating_sub(1) as f32 * BUTTON_GAP + 8.0)
        .max(COLLAPSED_WIDTH)
}

/// A collapsed panel's width: one button's panel.
pub const COLLAPSED_WIDTH: f32 = 72.0;

/// The gap after each panel (its separator).
pub const PANEL_GAP: f32 = 1.0;
pub const GROUP_HEIGHT: f32 = 86.0;
pub const BUTTON_HEIGHT: f32 = 60.0;
pub const ICON_BUTTON_HEIGHT: f32 = 36.0;
pub const ICON_GROUP_HEIGHT: f32 = 62.0;

pub const BUTTON_GAP: f32 = 3.0;
pub const BUTTON_MIN_WIDTH: f32 = 54.0;
pub const BUTTON_MAX_WIDTH: f32 = 76.0;
pub const BUTTON_LABEL_PADDING: f32 = 10.0;
/// Where a button's label starts below the button's top edge, under its icon.
pub const BUTTON_LABEL_TOP: f32 = 32.0;
/// Room kept below a button's label, inside its highlight.
pub const BUTTON_LABEL_BOTTOM: f32 = 2.0;
pub const SECTION_HEIGHT: f32 = 20.0;

/// The » button's room at the end of the panels, kept only while some panel is in it.
pub const MORE_ROOM: f32 = 40.0;

/// Fit panels into `room`, giving up as little as it takes, one small step at a time:
/// 1. buttons narrow from their measured label widths to their minimum, wrapping and truncating;
/// 2. panels hand their last buttons to their drop-down one at a time, the panel showing the
///    most buttons first (the rightmost of equals), down to one button (collapsed);
/// 3. the last panels go into the » menu, and any room that frees goes back to buttons.
///
/// Each removal frees at most one button (or the fixed-width constraint gallery), so the toolbar
/// never leaves a larger gap while something is hidden. The result depends only on `room`
/// (no state from earlier frames), so it never flickers. Nothing is dropped.
pub fn fit(panels: &[PanelSize], room: f32) -> Vec<Plan> {
    let room = if room.is_finite() { room } else { 0.0 };
    if let Some(plans) = shrink(panels, room) {
        return plans;
    }
    // 3. The last panels into the » menu (which takes its own room), as few as it takes; the
    // ones left keep as many buttons as fit.
    for kept in (0..panels.len()).rev() {
        if let Some(mut plans) = shrink(panels.get(..kept).unwrap_or_default(), room - MORE_ROOM) {
            plans.extend(panels.iter().skip(kept).map(|_| Plan::more()));
            return plans;
        }
    }
    panels.iter().map(|_| Plan::more()).collect()
}

/// The room plans take on the toolbar (each panel and its separator).
fn used(plans: &[Plan]) -> f32 {
    plans
        .iter()
        .filter(|p| p.fit != Fit::More)
        .map(|p| p.width() + PANEL_GAP)
        .sum()
}

/// Steps 1 and 2 of [`fit`]: every panel on the toolbar, or None when even one button each
/// doesn't fit.
fn shrink(panels: &[PanelSize], room: f32) -> Option<Vec<Plan>> {
    let mut plans: Vec<Plan> = panels.iter().map(Plan::full).collect();
    if used(&plans) <= room {
        return Some(plans);
    }
    // 1. Narrow together in one-pixel steps, keeping each button's measured width until it
    // reaches its minimum. The gallery's minimum equals its full width.
    for reduction in 1..=((BUTTON_MAX_WIDTH - BUTTON_MIN_WIDTH) as usize) {
        for (plan, panel) in plans.iter_mut().zip(panels) {
            for (width, button) in plan.widths.iter_mut().zip(&panel.buttons) {
                *width = (button.width - reduction as f32).max(button.min_width);
            }
        }
        if used(&plans) <= room {
            return Some(plans);
        }
    }
    // 2. One button at a time into the drop-downs: from the panel showing the most (the
    // rightmost of equals), down to one button each.
    while used(&plans) > room {
        let pick = plans
            .iter()
            .enumerate()
            .filter(|(_, p)| p.fit == Fit::Buttons && (p.shown > 1 || p.width() > COLLAPSED_WIDTH))
            .max_by(|(i, a), (j, b)| a.shown.cmp(&b.shown).then(i.cmp(j)));
        let (i, _) = pick?;
        if let Some(p) = plans.get_mut(i) {
            p.shown = p.shown.saturating_sub(1).max(1);
            if p.shown == 1 {
                p.fit = Fit::Collapsed;
            }
        }
    }
    Some(plans)
}

/// Choose at most two lines at spaces or after `/`, then truncate each line with an ellipsis.
pub fn button_lines(painter: &egui::Painter, label: &str, width: f32, size: f32) -> Vec<String> {
    let mut lines = label_lines(painter, label, width, size);
    for line in &mut lines {
        if label_width(painter, line, size) > width {
            while !line.is_empty() {
                line.pop();
                if label_width(painter, &format!("{}…", line.trim_end()), size) <= width {
                    break;
                }
            }
            *line = format!("{}…", line.trim_end());
        }
    }
    lines
}

pub fn label_width(painter: &egui::Painter, text: &str, size: f32) -> f32 {
    painter
        .layout_no_wrap(
            text.to_owned(),
            FontId::proportional(size),
            egui::Color32::WHITE,
        )
        .size()
        .x
}

pub fn button_width(painter: &egui::Painter, label: &str, size: f32) -> f32 {
    let widest = label_lines(
        painter,
        label,
        BUTTON_MAX_WIDTH - BUTTON_LABEL_PADDING,
        size,
    )
    .iter()
    .map(|line| label_width(painter, line, size))
    .fold(0.0_f32, f32::max);
    (widest + BUTTON_LABEL_PADDING).clamp(BUTTON_MIN_WIDTH, BUTTON_MAX_WIDTH)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CjkScript {
    Han,
    Hiragana,
    Katakana,
    Other,
}

fn cjk_script(c: char) -> CjkScript {
    match c {
        '\u{3040}'..='\u{309F}' => CjkScript::Hiragana,
        '\u{30A0}'..='\u{30FF}' | '\u{31F0}'..='\u{31FF}' | '\u{FF65}'..='\u{FF9F}' => {
            CjkScript::Katakana
        }
        '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' => {
            CjkScript::Han
        }
        _ => CjkScript::Other,
    }
}

/// Whether byte offset `end` sits at a word boundary in a spaceless Japanese ribbon label.
pub fn cjk_word_break(label: &str, end: usize) -> bool {
    let (Some(prev), Some(next)) = (
        label.get(..end).and_then(|s| s.chars().next_back()),
        label.get(end..).and_then(|s| s.chars().next()),
    ) else {
        return false;
    };
    let (a, b) = (cjk_script(prev), cjk_script(next));
    if a == CjkScript::Katakana && b == CjkScript::Katakana {
        let before = label.get(..end).unwrap_or_default();
        return before.ends_with("サーフェス") || before.ends_with("フラット");
    }
    match (a, b) {
        (CjkScript::Han, CjkScript::Katakana)
        | (CjkScript::Katakana, CjkScript::Han | CjkScript::Hiragana)
        | (CjkScript::Hiragana, CjkScript::Han | CjkScript::Katakana) => true,
        (CjkScript::Han, CjkScript::Hiragana) => next == 'を',
        (CjkScript::Other, CjkScript::Katakana | CjkScript::Hiragana) => prev.is_ascii_alphabetic(),
        (CjkScript::Katakana | CjkScript::Hiragana, CjkScript::Other) => next.is_ascii_alphabetic(),
        _ => false,
    }
}

pub fn label_lines(painter: &egui::Painter, label: &str, width: f32, size: f32) -> Vec<String> {
    if let Some((first, second)) = label.split_once('\n') {
        let first = first.trim();
        let second = second.trim();
        if !first.is_empty() && !second.is_empty() {
            return vec![first.to_owned(), second.to_owned()];
        }
    }
    let measure = |text: &str| label_width(painter, text, size);
    let normalized = label.split_whitespace().collect::<Vec<_>>().join(" ");
    let label = normalized.as_str();
    let has_delimiters = label.chars().any(|c| c.is_whitespace() || c == '/');
    let mut end = 0;
    for (at, ch) in label.char_indices() {
        let next = at + ch.len_utf8();
        let is_break = next == label.len()
            || ch.is_whitespace()
            || ch == '/'
            || (!has_delimiters && cjk_word_break(label, next));
        if !is_break {
            continue;
        }
        if end > 0 && measure(label.get(..next).unwrap_or_default().trim()) > width {
            break;
        }
        end = next;
    }
    let (first, rest) = label.split_at(end);
    let mut lines = vec![first.trim().to_owned()];
    if !rest.trim().is_empty() {
        lines.push(rest.trim().to_owned());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(buttons: &[usize]) -> Vec<PanelSize> {
        buttons
            .iter()
            .map(|&b| PanelSize {
                buttons: vec![
                    ButtonSize {
                        width: BUTTON_MIN_WIDTH,
                        min_width: BUTTON_MIN_WIDTH
                    };
                    b
                ],
            })
            .collect()
    }

    fn used_with_more(plans: &[Plan]) -> f32 {
        used(plans)
            + if plans.iter().any(|p| p.fit == Fit::More) {
                MORE_ROOM
            } else {
                0.0
            }
    }

    #[test]
    fn panels_give_up_one_button_at_a_time_then_move_to_more_and_none_is_dropped() {
        // A panel with 14 buttons and three default ones.
        let panels = sizes(&[14, 4, 2, 2]);
        let full: f32 = [14, 4, 2, 2]
            .iter()
            .map(|&b| panel_width(&vec![BUTTON_MIN_WIDTH; b]) + PANEL_GAP)
            .sum();
        let all = |plans: &[Plan]| plans.iter().map(|p| (p.fit, p.shown)).collect::<Vec<_>>();
        assert_eq!(
            all(&fit(&panels, full)),
            [
                (Fit::Buttons, 14),
                (Fit::Buttons, 4),
                (Fit::Buttons, 2),
                (Fit::Buttons, 2)
            ]
        );
        // A little short: the widest panel hands one button to its drop-down; the others keep all theirs.
        assert_eq!(
            all(&fit(&panels, full - 10.0)),
            [
                (Fit::Buttons, 13),
                (Fit::Buttons, 4),
                (Fit::Buttons, 2),
                (Fit::Buttons, 2)
            ]
        );
        // Every panel down to one button (collapsed) fits.
        let collapsed = 4.0 * (COLLAPSED_WIDTH + PANEL_GAP);
        assert_eq!(all(&fit(&panels, collapsed)), [(Fit::Collapsed, 1); 4]);
        // Narrower: the last one goes into the » menu, and the room it frees goes back to buttons.
        let more = fit(&panels, collapsed - 1.0);
        assert_eq!(
            more.iter().map(|p| p.fit).collect::<Vec<_>>(),
            [Fit::Collapsed, Fit::Collapsed, Fit::Collapsed, Fit::More]
        );
        assert!(more.iter().take(3).all(|p| p.shown >= 1));
        let more = fit(
            &sizes(&[14, 4, 2, 2, 2, 2]),
            5.0 * (COLLAPSED_WIDTH + PANEL_GAP) + MORE_ROOM - 1.0,
        );
        assert_eq!(more.last().unwrap().fit, Fit::More);
        assert!(
            more.iter().any(|p| p.fit == Fit::Buttons && p.shown > 1),
            "overflow room restores buttons"
        );
        // Then all of them.
        assert!(fit(&panels, 0.0).iter().all(|p| p.fit == Fit::More));
        assert_eq!(fit(&panels, f32::NAN).len(), 4);
        // No cap: every additional button keeps its width and gap.
        assert_eq!(
            panel_width(&[BUTTON_MIN_WIDTH; 30]) - panel_width(&[BUTTON_MIN_WIDTH; 20]),
            10.0 * (BUTTON_MIN_WIDTH + BUTTON_GAP)
        );
    }

    /// #2108: whatever the room, the toolbar uses it. It never leaves more than one button's width
    /// blank while something is hidden, never runs past the room, and shrinks steadily as the
    /// room does (so a few pixels never flip it back and forth).
    #[test]
    fn panels_fill_the_room_they_have_at_every_width() {
        let layouts = [
            // SOLID: CREATE, MODIFY, ASSEMBLE, CONFIGURE, CONSTRUCT, INSPECT, INSERT, SELECT.
            vec![
                (4, false),
                (4, false),
                (3, false),
                (2, false),
                (2, false),
                (2, false),
                (2, false),
                (0, false),
            ],
            // SKETCH: labelled CREATE, then MODIFY … FINISH SKETCH.
            vec![
                (8, true),
                (2, false),
                (3, false),
                (6, false),
                (2, false),
                (2, false),
                (0, false),
                (1, false),
            ],
            // Many pins on one panel.
            vec![(14, false), (4, false), (2, false), (2, false)],
        ];
        for layout in layouts {
            let panels: Vec<PanelSize> = layout
                .iter()
                .map(|&(buttons, labelled)| PanelSize {
                    buttons: (0..buttons)
                        .map(|i| ButtonSize {
                            width: if labelled {
                                BUTTON_MAX_WIDTH - (i % 3) as f32 * 5.0
                            } else {
                                BUTTON_MIN_WIDTH
                            },
                            min_width: BUTTON_MIN_WIDTH,
                        })
                        .collect(),
                })
                .collect();
            let mut last: Option<(f32, usize)> = None;
            for room in (0..=2000).rev().map(|r| r as f32) {
                let plans = fit(&panels, room);
                let width = used_with_more(&plans);
                let hidden = plans.iter().zip(&panels).any(|(p, s)| {
                    p.fit != Fit::Buttons
                        || p.shown < s.buttons.len()
                        || p.widths.iter().zip(&s.buttons).any(|(w, b)| *w < b.width)
                });
                let more = plans.iter().filter(|p| p.fit == Fit::More).count();
                if more < panels.len() {
                    assert!(
                        width <= room + 0.01,
                        "{layout:?} at {room}: {width} overruns"
                    );
                }
                // One button: an icon's stride, or a collapsed panel's when the next panel waits in the » menu.
                let button = if more > 0 {
                    COLLAPSED_WIDTH + PANEL_GAP
                } else {
                    BUTTON_MIN_WIDTH + BUTTON_GAP
                };
                if hidden && more < panels.len() {
                    assert!(
                        room - width < button,
                        "{layout:?} at {room}: {} px blank while something is hidden",
                        room - width
                    );
                }
                // Fewer pixels never bring a panel back out of the » menu.
                if let Some((_, prev_more)) = last {
                    assert!(
                        more >= prev_more,
                        "{layout:?} at {room}: a panel came back out of the » menu"
                    );
                }
                last = Some((width, more));
                // A panel shows its icons: one at the very least.
                for (p, s) in plans.iter().zip(&panels) {
                    if p.fit != Fit::More && !s.buttons.is_empty() {
                        assert!(p.shown >= 1, "{layout:?} at {room}: a panel without icons");
                    }
                }
            }
        }
    }

    #[test]
    fn variable_width_buttons_narrow_before_rightmost_equal_panels_lose_buttons() {
        let panels = vec![PanelSize {
            buttons: vec![
                ButtonSize {
                    width: 76.0,
                    min_width: BUTTON_MIN_WIDTH,
                },
                ButtonSize {
                    width: 63.0,
                    min_width: BUTTON_MIN_WIDTH,
                },
                ButtonSize {
                    width: 54.0,
                    min_width: BUTTON_MIN_WIDTH,
                },
            ],
        }];
        let full = used(&panels.iter().map(Plan::full).collect::<Vec<_>>());
        let narrow = fit(&panels, full - 1.0);
        assert_eq!(narrow[0].shown, 3);
        assert_eq!(narrow[0].widths, [75.0, 62.0, 54.0]);
        let minimum = panel_width(&[BUTTON_MIN_WIDTH; 3]) + PANEL_GAP;
        let narrow = fit(&panels, minimum);
        assert_eq!(narrow[0].shown, 3);
        assert_eq!(narrow[0].widths, [BUTTON_MIN_WIDTH; 3]);
        assert_eq!(fit(&panels, minimum - 1.0)[0].shown, 2);

        let equal = sizes(&[3, 3]);
        let full = used(&equal.iter().map(Plan::full).collect::<Vec<_>>());
        assert_eq!(
            fit(&equal, full - 1.0)
                .iter()
                .map(|p| p.shown)
                .collect::<Vec<_>>(),
            [3, 2]
        );
    }
}
