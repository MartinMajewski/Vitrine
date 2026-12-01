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
    /// Outward normal of the polygon: back faces are skipped, tests look along it.
    normal: Vec3,
    /// Direction the camera looks from when the zone is clicked.
    dir: Vec3,
    label: Label,
    /// How much the polygon faces the viewer, 0..1.
    facing: f32,
}
/// Face text and its up vector on the face.
type Label = Option<(&'static str, Vec3)>;

/// Half-extent of a face square; the rest of each face edge is bevel.
const A: f32 = 0.62;
const FACES: [(Vec3, Vec3, &str); 6] = [
    (Vec3::X, Vec3::Z, "RIGHT"),
    (Vec3::NEG_X, Vec3::Z, "LEFT"),
    (Vec3::NEG_Y, Vec3::Z, "FRONT"),
    (Vec3::Y, Vec3::Z, "BACK"),
    (Vec3::Z, Vec3::Y, "TOP"),
    (Vec3::NEG_Z, Vec3::NEG_Y, "BOTTOM"),
];

fn size() -> f32 {
    number("space.8") + number("space.6") + number("space.4")
}

/// Top-right corner of the viewport.
pub fn bounds(viewport: Rect) -> Rect {
    Rect::from_min_size(
        egui::pos2(
            viewport.right() - size() - number("space.4"),
            viewport.top() + number("space.4"),
        ),
        egui::Vec2::splat(size()),
    )
}

/// Distance from the viewport top to just below the cube, for panels on the right.
pub fn below() -> f32 {
    size() + number("space.4") * 2.
}

fn project(p: Vec3, rotation: Quat, rect: Rect) -> Pos2 {
    let p = rotation.inverse() * p;
    rect.center() + egui::vec2(p.x, -p.y) * rect.width() * 0.27
}

/// Polygons of a cube with bevelled edges and one chamfer triangle per corner.
fn polygons() -> Vec<(Vec<Vec3>, Vec3, Vec3, Label)> {
    let mut out = Vec::new();
    for (n, up, label) in FACES {
        let right = up.cross(n);
        let corner = |a: f32, b: f32| n + right * a * A + up * b * A;
        out.push((
            vec![
                corner(-1., -1.),
                corner(1., -1.),
                corner(1., 1.),
                corner(-1., 1.),
            ],
            n,
            n,
            Some((label, up)),
        ));
    }
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    for i in 0..3 {
        for j in i + 1..3 {
            let k = axes[3 - i - j];
            for si in [-1., 1.] {
                for sj in [-1., 1.] {
                    let (a, b) = (axes[i] * si, axes[j] * sj);
                    out.push((
                        vec![
                            a + b * A - k * A,
                            a + b * A + k * A,
                            a * A + b + k * A,
                            a * A + b - k * A,
                        ],
                        a + b,
                        a + b,
                        None,
                    ));
                }
            }
        }
    }
    for sx in [-1., 1.] {
        for sy in [-1., 1.] {
            for sz in [-1., 1.] {
                let s = Vec3::new(sx, sy, sz);
                out.push((
                    vec![
                        s * Vec3::new(1., A, A),
                        s * Vec3::new(A, 1., A),
                        s * Vec3::new(A, A, 1.),
                    ],
                    s,
                    // 45° latitude, 45° longitude in this octant.
                    s * Vec3::new(0.5, 0.5, std::f32::consts::FRAC_1_SQRT_2),
                    None,
                ));
            }
        }
    }
    out
}

fn zones(rotation: Quat, rect: Rect) -> Vec<Zone> {
    let mut result = Vec::new();
    for (vertices, normal, dir, label) in polygons() {
        // A convex solid: the polygons facing the viewer never overlap. Nearly edge-on ones
        // are skipped; drawn, they become slivers with anti-aliasing spikes.
        let facing = (rotation.inverse() * normal.normalize()).z;
        if facing < 0.05 {
            continue;
        }
        let mut points: Vec<Pos2> = vertices
            .iter()
            .map(|&p| project(p, rotation, rect))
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
            normal,
            dir,
            label,
            facing,
        });
    }
    result
}

/// Text laid flat on the face with outward normal `n`, as a textured mesh.
fn label_mesh(
    painter: &egui::Painter,
    text: &str,
    n: Vec3,
    up: Vec3,
    rotation: Quat,
    rect: Rect,
    tint: egui::Color32,
) -> egui::Mesh {
    let font = FontId::proportional(number("typography.size.xs"));
    let widest = FACES
        .iter()
        .map(|f| {
            painter
                .layout_no_wrap(f.2.into(), font.clone(), tint)
                .size()
                .x
        })
        .fold(1., f32::max);
    let galley = painter.layout_no_wrap(text.into(), font, tint);
    let [w, h] = painter.fonts(|f| f.font_image_size()).map(|x| x as f32);
    // Cube units per text point: the widest label fills 85 % of the face square.
    let k = 1.7 * A / widest;
    let right = up.cross(n);
    let middle = galley.size() * 0.5;
    let mut mesh = egui::Mesh::default();
    for row in &galley.rows {
        let base = mesh.vertices.len() as u32;
        mesh.indices
            .extend(row.visuals.mesh.indices.iter().map(|i| i + base));
        mesh.vertices
            .extend(row.visuals.mesh.vertices.iter().map(|v| {
                let g = row.pos + v.pos.to_vec2() - middle;
                egui::epaint::Vertex {
                    pos: project(n + right * g.x * k - up * g.y * k, rotation, rect),
                    uv: egui::pos2(v.uv.x / w, v.uv.y / h),
                    color: tint,
                }
            }));
    }
    mesh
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

/// X/Y/Z indicator in the viewport's bottom-left corner.
pub fn axes(painter: &egui::Painter, viewport: Rect, rotation: Quat) {
    let origin = viewport.left_bottom() + egui::vec2(1., -1.) * number("space.4") * 2.;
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
    // One mesh without anti-aliasing, so neighbouring polygons leave no seams between them.
    let mut fill = egui::Mesh::default();
    for (index, z) in zones.iter().enumerate() {
        let shade = if hit == Some(index) {
            color("viewport.hover")
        } else {
            color("ramp.graphite.100").lerp_to_gamma(color("ramp.graphite.400"), z.facing)
        };
        let base = fill.vertices.len() as u32;
        for &p in &z.points {
            fill.colored_vertex(p, shade);
        }
        for i in 1..z.points.len() as u32 - 1 {
            fill.add_triangle(base, base + i, base + i + 1);
        }
    }
    painter.add(fill);
    for (index, z) in zones.iter().enumerate() {
        if z.label.is_some() {
            painter.add(egui::Shape::closed_line(
                z.points.clone(),
                Stroke::new(1., color("semantic.border")),
            ));
        }
        if let Some((text, up)) = z.label
            && (rotation.inverse() * z.normal).z > 0.25
        {
            let tint = color(if hit == Some(index) {
                "core.bg"
            } else {
                "core.text"
            });
            painter.add(label_mesh(
                &painter, text, z.normal, up, rotation, rect, tint,
            ));
        }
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
                    assert_eq!(hit.normal, dir);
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
            let zone = zones.iter().find(|z| z.normal == dir).unwrap();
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
                    .normal,
                dir
            );
        }
        assert!(!zones.iter().any(|z| contains(&z.points, Pos2::ZERO)));
    }
    #[test]
    fn nearly_edge_on_parts_are_not_drawn() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::splat(112.));
        for dir in [
            Vec3::Y,
            Vec3::new(1., -1., 1.),
            Vec3::new(1., -0.02, 0.3),
            Vec3::new(0.3, -1., 0.01),
        ] {
            let mut camera = vitrine_render::OrbitCamera::default();
            camera.look_along(dir);
            for z in zones(camera.orientation, rect) {
                assert!(
                    z.facing >= 0.05,
                    "{:?} drawn at facing {}",
                    z.normal,
                    z.facing
                );
            }
        }
        // Straight at a face, the bevels and corners with no tilt towards the viewer are exactly
        // edge-on and must be gone; those tilted towards it stay.
        let mut camera = vitrine_render::OrbitCamera::default();
        camera.look_along(Vec3::Y);
        let shown = zones(camera.orientation, rect);
        assert!(shown.iter().all(|z| z.normal.y > 0.));
        assert_eq!(shown.len(), 1 + 4 + 4, "face, its 4 bevels, its 4 corners");
    }
    #[test]
    fn labels_read_upright_on_their_faces() {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::splat(112.));
        for (n, up, text) in FACES {
            let mut camera = vitrine_render::OrbitCamera::default();
            camera.look_along(n);
            let r = camera.orientation;
            let centre = project(n, r, rect);
            // The same right vector label_mesh() lays the text along.
            let right = up.cross(n);
            assert!(
                project(n + right * 0.1, r, rect).x > centre.x + 1.,
                "{text} mirrored"
            );
            assert!(
                project(n + up * 0.1, r, rect).y < centre.y - 1.,
                "{text} upside down"
            );
        }
        let bottom = FACES.iter().find(|f| f.2 == "BOTTOM").unwrap();
        assert_eq!(
            bottom.1,
            Vec3::NEG_Y,
            "BOTTOM reads with FRONT at its top edge"
        );
    }
    #[test]
    fn look_panel_starts_below_the_cube() {
        let viewport = Rect::from_min_size(Pos2::ZERO, egui::vec2(800., 500.));
        let cube = bounds(viewport);
        assert!(cube.bottom() - viewport.top() < below());
        assert!(cube.right() <= viewport.right() && cube.top() >= viewport.top());
    }
    #[test]
    fn corners_are_one_chamfer_looking_from_45_45() {
        let corners: Vec<_> = polygons().into_iter().filter(|p| p.0.len() == 3).collect();
        assert_eq!(corners.len(), 8);
        let (_, normal, dir, _) = corners
            .iter()
            .find(|c| c.1 == Vec3::new(1., -1., 1.))
            .unwrap();
        assert!((dir.length() - 1.).abs() < 1e-6);
        assert!((dir.z.asin().to_degrees() - 45.).abs() < 1e-3);
        assert!((dir.y.atan2(dir.x).to_degrees() + 45.).abs() < 1e-3);
        // Looking from there, the corner is what sits in the middle of the cube.
        let mut camera = vitrine_render::OrbitCamera::default();
        camera.look_along(*dir);
        let rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::splat(112.));
        let zones = zones(camera.orientation, rect);
        let hit = zones.iter().find(|z| contains(&z.points, rect.center()));
        assert_eq!(hit.unwrap().normal, *normal);
    }
}
