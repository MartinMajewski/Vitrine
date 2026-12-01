//! Orientation cube: geometry is shared by drawing and picking.
use eframe::egui::{self, Align2, FontId, Pos2, Rect, Stroke};
use glam::{Quat, Vec3};
use vitrine_theme::{color, icons, number};

pub enum Action {
    Direction(Vec3),
    Home,
}
struct Zone {
    points: Vec<Pos2>,
    dir: Vec3,
    label: Option<&'static str>,
    depth: f32,
}

pub fn bounds(viewport: Rect) -> Rect {
    let size = number("space.8") + number("space.6") + number("space.4");
    Rect::from_min_size(
        egui::pos2(
            viewport.left() + number("space.4"),
            viewport.bottom() - size - number("space.4"),
        ),
        egui::vec2(size, size),
    )
}
fn project(p: Vec3, rotation: Quat, rect: Rect) -> (Pos2, f32) {
    let p = rotation.inverse() * p;
    (
        rect.center() + egui::vec2(p.x, -p.y) * rect.width() * 0.27,
        p.z,
    )
}
fn zones(rotation: Quat, rect: Rect) -> Vec<Zone> {
    let mut result = Vec::new();
    for (normal, u, v, label) in [
        (Vec3::X, Vec3::Y, Vec3::Z, "Right"),
        (-Vec3::X, Vec3::Y, Vec3::Z, "Left"),
        (-Vec3::Y, Vec3::X, Vec3::Z, "Front"),
        (Vec3::Y, Vec3::X, Vec3::Z, "Back"),
        (Vec3::Z, Vec3::X, Vec3::Y, "Top"),
        (-Vec3::Z, Vec3::X, Vec3::Y, "Bottom"),
    ] {
        if (rotation.inverse() * normal).z <= 1e-5 {
            continue;
        }
        let a = 0.55;
        let b = (1. + a) * 0.5;
        let mut polygons = vec![(
            vec![(-b, -b), (b, -b), (b, b), (-b, b)],
            normal,
            Some(label),
        )];
        for sign in [-1., 1.] {
            polygons.push((
                vec![(-b, sign * b), (b, sign * b), (a, sign), (-a, sign)],
                normal + v * sign,
                None,
            ));
            polygons.push((
                vec![(sign * b, -b), (sign * b, b), (sign, a), (sign, -a)],
                normal + u * sign,
                None,
            ));
            for other in [-1., 1.] {
                polygons.push((
                    vec![(sign, other), (sign, other * a), (sign * a, other)],
                    normal + u * sign + v * other,
                    None,
                ));
            }
        }
        for (vertices, dir, label) in polygons {
            let mut points: Vec<Pos2> = vertices
                .iter()
                .map(|&(a, b)| project(normal + u * a + v * b, rotation, rect).0)
                .collect();
            // egui fills convex polygons with clockwise screen-space winding.
            let area: f32 = (0..points.len())
                .map(|i| {
                    let a = points[i];
                    let b = points[(i + 1) % points.len()];
                    a.x * b.y - b.x * a.y
                })
                .sum();
            if area < 0. {
                points.reverse();
            }
            result.push(Zone {
                points,
                dir,
                label,
                depth: project(normal, rotation, rect).1,
            });
        }
    }
    result.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    result
}
fn contains(points: &[Pos2], p: Pos2) -> bool {
    let mut sign = 0.;
    for i in 0..points.len() {
        let a = points[(i + 1) % points.len()] - points[i];
        let b = p - points[i];
        let cross = a.x * b.y - a.y * b.x;
        if cross.abs() < 1e-4 {
            continue;
        }
        if sign != 0. && cross * sign < 0. {
            return false;
        }
        sign = cross;
    }
    sign != 0.
}

fn direction_name(dir: Vec3) -> String {
    let mut names = Vec::new();
    if dir.z != 0. {
        names.push(if dir.z > 0. { "Top" } else { "Bottom" });
    }
    if dir.y != 0. {
        names.push(if dir.y < 0. { "Front" } else { "Back" });
    }
    if dir.x != 0. {
        names.push(if dir.x > 0. { "Right" } else { "Left" });
    }
    names.join(" · ")
}

/// Pointer input in this rectangle is reserved by the caller before viewport input.
pub fn show(ui: &mut egui::Ui, rect: Rect, rotation: Quat) -> Option<Action> {
    let response = ui.interact(
        rect,
        egui::Id::unique("view-cube"),
        egui::Sense::click_and_drag(),
    );
    let painter = ui.painter_at(rect);
    let home = Rect::from_min_size(
        rect.right_top() - egui::vec2(number("space.5"), 0.),
        egui::Vec2::splat(number("space.5")),
    );
    let pointer = ui
        .input(|i| i.pointer.latest_pos())
        .filter(|_| response.hovered());
    let zones = zones(rotation, rect);
    let hit = pointer.and_then(|p| zones.iter().rposition(|z| contains(&z.points, p)));
    for (index, z) in zones.iter().enumerate() {
        painter.add(egui::Shape::convex_polygon(
            z.points.clone(),
            color(if hit == Some(index) {
                "viewport.hover"
            } else {
                "core.surface"
            }),
            Stroke::new(1., color("semantic.border")),
        ));
        if let Some(label) = z.label
            && Rect::from_points(&z.points).width()
                >= label.len() as f32 * number("typography.size.xs") * 0.5
            && Rect::from_points(&z.points).height() >= number("typography.size.xs")
        {
            let center = z
                .points
                .iter()
                .fold(egui::Vec2::ZERO, |a, p| a + p.to_vec2())
                / z.points.len() as f32;
            painter.text(
                center.to_pos2(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(number("typography.size.xs")),
                color(if hit == Some(index) {
                    "core.bg"
                } else {
                    "core.text"
                }),
            );
        }
    }
    let origin = rect.left_bottom() + egui::vec2(number("space.4"), -number("space.4"));
    for (axis, name, token) in [
        (Vec3::X, "X", "viewport.axis-x"),
        (Vec3::Y, "Y", "viewport.axis-y"),
        (Vec3::Z, "Z", "viewport.axis-z"),
    ] {
        let p = rotation.inverse() * axis;
        let d = egui::vec2(p.x, -p.y) * number("space.4");
        painter.arrow(origin, d, Stroke::new(1., color(token)));
        painter.text(
            origin + d,
            Align2::CENTER_CENTER,
            name,
            FontId::proportional(number("typography.size.xs")),
            color(token),
        );
    }
    painter.text(
        home.center(),
        Align2::CENTER_CENTER,
        icons::HOUSE,
        FontId::proportional(number("typography.size.lg")),
        color("core.line"),
    );
    let over_home = pointer.is_some_and(|p| home.contains(p));
    if over_home {
        response
            .clone()
            .on_hover_text("Home: origin and default view, keeping zoom");
    } else if let Some(i) = hit {
        response.clone().on_hover_text(direction_name(zones[i].dir));
    }
    if response.clicked() {
        if over_home {
            return Some(Action::Home);
        }
        if let Some(i) = hit {
            return Some(Action::Direction(zones[i].dir));
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_click_dispatches_direction_and_home() {
        let ctx = egui::Context::default();
        let rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::splat(112.));
        let mut camera = vitrine_render::OrbitCamera::default();
        camera.look_along(Vec3::Z);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = show(ui, rect, camera.orientation);
        });
        output.textures_delta.clear();
        for (pos, home) in [
            (rect.center(), false),
            (rect.right_top() + egui::vec2(-12., 12.), true),
        ] {
            for pressed in [true, false] {
                let raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(400., 400.))),
                    events: vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                };
                let mut action = None;
                let mut output = ctx.run_ui(raw, |ui| {
                    action = show(ui, rect, camera.orientation);
                });
                output.textures_delta.clear();
                if !pressed {
                    match action {
                        Some(Action::Home) => assert!(home),
                        Some(Action::Direction(dir)) => {
                            assert!(!home);
                            assert_eq!(dir, Vec3::Z);
                        }
                        None => panic!("click was lost: home={home}"),
                    }
                }
            }
        }
    }
    #[test]
    fn all_twenty_six_zones_are_reachable() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::splat(112.));
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let dir = Vec3::new(x as f32, y as f32, z as f32);
                    if dir == Vec3::ZERO {
                        continue;
                    }
                    let mut camera = vitrine_render::OrbitCamera::default();
                    camera.look_along(dir);
                    let zones = zones(camera.orientation, rect);
                    let hit = zones
                        .iter()
                        .rev()
                        .find(|zone| contains(&zone.points, rect.center()))
                        .unwrap();
                    assert_eq!(hit.dir, dir);
                }
            }
        }
    }
    #[test]
    fn face_edges_corners_and_misses() {
        let mut camera = vitrine_render::OrbitCamera::default();
        camera.look_along(Vec3::new(1., -1., 1.));
        let rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::splat(112.));
        let zones = zones(camera.orientation, rect);
        for dir in [Vec3::Z, Vec3::new(1., -1., 0.), Vec3::new(1., -1., 1.)] {
            let zone = zones.iter().find(|z| z.dir == dir).unwrap();
            let center = (zone
                .points
                .iter()
                .fold(egui::Vec2::ZERO, |a, p| a + p.to_vec2())
                / zone.points.len() as f32)
                .to_pos2();
            assert_eq!(
                zones
                    .iter()
                    .rev()
                    .find(|z| contains(&z.points, center))
                    .unwrap()
                    .dir,
                dir
            );
        }
        assert!(!zones.iter().any(|z| contains(&z.points, Pos2::ZERO)));
    }
}
