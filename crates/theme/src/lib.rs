//! Corporate design tokens (`assets/design-tokens.json`) applied to egui.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Shadow, Stroke};
use serde_json::Value;
use std::sync::{Arc, LazyLock};

const TOKENS_JSON: &str = include_str!("../../../assets/design-tokens.json");

static TOKENS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(TOKENS_JSON).expect("assets/design-tokens.json is valid JSON")
});

/// Parses `#rrggbb` or `#rrggbbaa`.
pub fn parse_hex(hex: &str) -> Option<Color32> {
    let h = hex.strip_prefix('#')?;
    if !matches!(h.len(), 6 | 8) || !h.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    let a = if h.len() == 8 { byte(6)? } else { 255 };
    Some(Color32::from_rgba_unmultiplied(
        byte(0)?,
        byte(2)?,
        byte(4)?,
        a,
    ))
}

/// A colour token by path, e.g. `color("core.line")`, `color("ramp.red.600")`.
/// Panics on a missing token: tokens are compiled in, so this is a programming error.
pub fn color(path: &str) -> Color32 {
    let mut v = &TOKENS["color"];
    for key in path.split('.') {
        v = &v[key];
    }
    let hex = v.get("value").unwrap_or(v).as_str();
    hex.and_then(parse_hex)
        .unwrap_or_else(|| panic!("missing or invalid colour token {path}"))
}

/// A numeric token, e.g. `number("radius.lg")`.
pub fn number(path: &str) -> f32 {
    let mut v = &*TOKENS;
    for key in path.split('.') {
        v = &v[key];
    }
    v.as_f64()
        .unwrap_or_else(|| panic!("missing number token {path}")) as f32
}

fn radius(path: &str) -> CornerRadius {
    CornerRadius::same(number(path) as u8)
}

/// Applies colours, radii and fonts to the context.
pub fn apply(ctx: &egui::Context) {
    let text = color("core.text");
    let border = color("semantic.border");
    let hover = color("semantic.hover");
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(text);
    v.window_fill = color("core.panel");
    v.panel_fill = color("core.bg");
    v.extreme_bg_color = color("core.bg");
    v.faint_bg_color = color("core.surface");
    v.window_stroke = Stroke::new(1.0, border);
    v.window_corner_radius = radius("radius.lg");
    v.menu_corner_radius = radius("radius.md");
    v.window_shadow = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.hyperlink_color = color("core.line");
    v.selection.bg_fill = color("ramp.red.600");
    v.selection.stroke = Stroke::new(1.0, text);
    v.warn_fg_color = color("semantic.warning");
    v.error_fg_color = color("semantic.danger");
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = radius("radius.md");
        w.bg_stroke = Stroke::new(1.0, border);
    }
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, color("core.muted"));
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.hovered.weak_bg_fill = hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, color("core.line"));
    v.widgets.active.weak_bg_fill = hover;
    ctx.set_visuals(v);
    ctx.set_fonts(fonts());
}

/// Icon characters from the embedded Phosphor font (regular weight).
pub mod icons {
    pub const EYE: &str = "\u{e220}";
    pub const EYE_SLASH: &str = "\u{e224}";
    pub const GHOST: &str = "\u{e62a}";
    pub const HOUSE: &str = "\u{e2c2}";
    pub const SUN: &str = "\u{e472}";
    pub const CLOUD: &str = "\u{e1aa}";
    pub const MOON: &str = "\u{e330}";
    pub const SQUARE: &str = "\u{e45e}";
    pub const CIRCLE_HALF: &str = "\u{e18c}";
    pub const CUBE: &str = "\u{e1da}";
    pub const GRID_FOUR: &str = "\u{e296}";
    pub const FRAME_CORNERS: &str = "\u{e626}";
    pub const CHART_BAR: &str = "\u{e150}";
    pub const PALETTE: &str = "\u{e6c8}";
    pub const POLYGON: &str = "\u{e6d0}";
    pub const CARET_UP: &str = "\u{e13c}";
    pub const CARET_DOWN: &str = "\u{e136}";
    pub const CARET_LEFT: &str = "\u{e138}";
    pub const CARET_RIGHT: &str = "\u{e13a}";
    pub const SIDEBAR_SIMPLE: &str = "\u{ec24}";
    pub const LIGHTBULB: &str = "\u{e2dc}";
    pub const CIRCLE_DASHED: &str = "\u{e602}";
    pub const CUBE_FOCUS: &str = "\u{ed0a}";
    pub const GEAR: &str = "\u{e270}";
    pub const SLIDERS: &str = "\u{e432}";
    pub const X: &str = "\u{e4f6}";
}

/// Arial from the system (the brand font), egui's defaults, then Phosphor icons as fallbacks.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "phosphor".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/Phosphor.ttf"
        ))),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .push("phosphor".into());
    let arial = [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial.ttf",
    ]
    .iter()
    .find_map(|p| std::fs::read(p).ok());
    if let Some(bytes) = arial {
        fonts
            .font_data
            .insert("arial".into(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "arial".into());
    }
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parsing() {
        assert_eq!(parse_hex("#c7eeff"), Some(Color32::from_rgb(199, 238, 255)));
        assert_eq!(
            parse_hex("#c7eeff14"),
            Some(Color32::from_rgba_unmultiplied(199, 238, 255, 0x14))
        );
        assert_eq!(parse_hex("c7eeff"), None);
        assert_eq!(parse_hex("#c7eef"), None);
        assert_eq!(parse_hex("#zzzzzz"), None);
    }

    #[test]
    fn tokens_resolve() {
        assert_eq!(color("core.accent"), Color32::from_rgb(0xe5, 0, 0));
        assert_eq!(icons::GEAR, "\u{e270}");
        assert_eq!(color("ramp.ice.200"), color("core.line"));
        assert_eq!(number("radius.lg"), 14.0);
        // Every colour the app uses must exist.
        for p in [
            "core.bg",
            "core.panel",
            "semantic.border",
            "viewport.grid-minor",
            "viewport.grid-major",
            "viewport.axis-x",
            "viewport.axis-y",
        ] {
            color(p);
        }
    }
}
