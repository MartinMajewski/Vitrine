//! Scale bar beside the axis indicator and length labels along the ground axes.
use eframe::egui::{self, Align2, FontId, Painter, Pos2, Rect, Stroke};
use glam::{Mat4, Vec3};
use vitrine_theme::{color, number};

/// Widest the scale bar may get, in points.
const MAX_BAR: f32 = 125.;
/// The grid's major spacing (`lit.wgsl`), in millimetres.
const MAJOR_MM: f32 = 100.;

/// Largest 1, 2 or 5 × 10ⁿ that is not above `max`.
pub fn nice_length(max: f32) -> f32 {
    let power = 10f32.powf(max.log10().floor());
    let step = [5., 2., 1.]
        .into_iter()
        .find(|s| s * power <= max * 1.0001)
        .unwrap_or(1.);
    step * power
}

/// "0.5 mm", "200 mm", "1 m", "20 m".
pub fn format_length(mm: f32) -> String {
    let (value, unit) = if mm >= 1000. {
        (mm / 1000., "m")
    } else {
        (mm, "mm")
    };
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{text} {unit}")
}

/// Bar with end ticks and its length above, right of the axis indicator.
pub fn bar(painter: &Painter, viewport: Rect, mm_per_point: f32) {
    if !(mm_per_point.is_finite() && mm_per_point > 0.) {
        return;
    }
    let mm = nice_length(MAX_BAR * mm_per_point);
    let width = mm / mm_per_point;
    let s = number("space.4");
    let left = viewport.left_bottom() + egui::vec2(s * 4., -s * 2.);
    let right = left + egui::vec2(width, 0.);
    let stroke = Stroke::new(1., color("core.muted"));
    let tick = egui::vec2(0., s * 0.25);
    painter.line_segment([left, right], stroke);
    painter.line_segment([left - tick, left + tick], stroke);
    painter.line_segment([right - tick, right + tick], stroke);
    painter.text(
        left + egui::vec2(width * 0.5, -s * 0.4),
        Align2::CENTER_BOTTOM,
        format_length(mm),
        FontId::proportional(number("typography.size.xs")),
        color("core.muted"),
    );
}

/// Labels at the first ten major grid lines along +X and +Y.
pub fn axis_labels(painter: &Painter, rect: Rect, view_proj: Mat4) {
    let font = FontId::proportional(number("typography.size.xs"));
    let to_screen = |p: Vec3| -> Option<Pos2> {
        let c = view_proj * p.extend(1.);
        (c.w > 1e-3).then(|| {
            let n = c.truncate() / c.w;
            egui::pos2(
                rect.left() + (n.x + 1.) * 0.5 * rect.width(),
                rect.top() + (1. - n.y) * 0.5 * rect.height(),
            )
        })
    };
    for (axis, token) in [(Vec3::X, "viewport.axis-x"), (Vec3::Y, "viewport.axis-y")] {
        let mut last: Option<Rect> = None;
        for i in 1..=10 {
            let Some(at) = to_screen(axis * MAJOR_MM * i as f32) else {
                continue;
            };
            if !rect.contains(at) {
                continue;
            }
            let galley = painter.layout_no_wrap(
                format_length(MAJOR_MM * i as f32),
                font.clone(),
                color(token),
            );
            let label = Align2::CENTER_TOP
                .anchor_size(at + egui::vec2(0., 2.), galley.size())
                .expand(2.);
            if last.is_some_and(|l| l.intersects(label)) {
                continue;
            }
            painter.galley(label.shrink(2.).min, galley, color(token));
            last = Some(label);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_lengths() {
        assert_eq!(nice_length(125.), 100.);
        assert_eq!(nice_length(99.), 50.);
        assert_eq!(nice_length(30.), 20.);
        assert_eq!(nice_length(1.9), 1.);
        assert!((nice_length(0.7) - 0.5).abs() < 1e-6);
        assert_eq!(nice_length(5000.), 5000.);
    }
    #[test]
    fn readable_units() {
        assert_eq!(format_length(0.5), "0.5 mm");
        assert_eq!(format_length(200.), "200 mm");
        assert_eq!(format_length(1000.), "1 m");
        assert_eq!(format_length(20000.), "20 m");
        assert_eq!(format_length(2500.), "2.5 m");
    }
}
