//! Picking a part with a ray from the camera (009): nearest hit among shown, non-ghosted parts.

use glam::Vec3;
use vitrine_render::PartStates;
use vitrine_scene::{PartKey, Scene};

/// The part the ray hits first, in scene space (mm, before the model's fall offset).
/// shortcut: tests every triangle (a few ms per million); add a BVH if picking huge scans lags.
pub fn pick(scene: &Scene, origin: Vec3, dir: Vec3, states: &PartStates) -> Option<PartKey> {
    let mut best: Option<(f32, PartKey)> = None;
    for p in scene.placed() {
        if states.hidden.contains(&p.key) || states.ghosted.contains(&p.key) {
            continue;
        }
        // Into the mesh's own space: the ray parameter t stays comparable across meshes.
        let inv = p.world.inverse();
        let (o, d) = (inv.transform_point3(origin), inv.transform_vector3(dir));
        for [a, b, c] in p.mesh.triangles() {
            if let Some(t) = hit(o, d, a, b, c)
                && best.is_none_or(|(bt, _)| t < bt)
            {
                best = Some((t, p.key));
            }
        }
    }
    best.map(|(_, key)| key)
}

/// Ray through a point of the viewport (`ndc`, -1..1, y up) for the matrix that took scene space
/// to the screen: origin on the near plane and unit direction.
pub fn ray(clip_from_scene: glam::Mat4, ndc: glam::Vec2) -> (Vec3, Vec3) {
    let inv = clip_from_scene.inverse();
    let near = inv.project_point3(ndc.extend(0.0));
    let far = inv.project_point3(ndc.extend(1.0));
    (near, (far - near).normalize())
}

/// Möller–Trumbore, two-sided: distance along the ray, or None.
fn hit(o: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = o - a;
    let u = s.dot(p) / det;
    let q = s.cross(e1);
    let v = d.dot(q) / det;
    let t = e2.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;
    use vitrine_scene::{Mesh, Node};

    /// Two 100 mm squares facing up, node 0 at z = 20, node 1 at z = 10.
    fn stacked() -> Scene {
        let quad = Mesh {
            positions: vec![-50., -50., 0., 50., -50., 0., 50., 50., 0., -50., 50., 0.],
            indices: vec![0, 1, 2, 0, 2, 3],
            ..Default::default()
        };
        let node = |z: f32| Node {
            name: String::new(),
            transform: Mat4::from_translation(Vec3::Z * z),
            meshes: vec![0],
            children: vec![],
        };
        Scene {
            name: "s".into(),
            unit_meters: 0.001,
            roots: vec![0, 1],
            nodes: vec![node(20.0), node(10.0)],
            meshes: vec![quad],
            materials: vec![],
            textures: vec![],
        }
    }

    #[test]
    fn centre_ray_of_a_framed_camera_hits() {
        let scene = stacked();
        let mut cam = vitrine_render::OrbitCamera::default();
        cam.frame(Vec3::new(-50.0, -50.0, 10.0), Vec3::new(50.0, 50.0, 20.0));
        let (o, d) = ray(cam.proj(1.6) * cam.view(), glam::Vec2::ZERO);
        assert_eq!(
            pick(&scene, o, d, &PartStates::default()),
            Some((0, 0)),
            "ray {o} {d}"
        );
    }

    #[test]
    fn nearest_shown_part_wins() {
        let scene = stacked();
        let down = (Vec3::new(5.0, 5.0, 100.0), -Vec3::Z);
        let mut states = PartStates::default();
        assert_eq!(
            pick(&scene, down.0, down.1, &states),
            Some((0, 0)),
            "top square, same mesh as below"
        );
        states.hidden.insert((0, 0));
        assert_eq!(
            pick(&scene, down.0, down.1, &states),
            Some((1, 0)),
            "hidden part is skipped"
        );
        states.hidden.clear();
        states.ghosted.insert((0, 0));
        assert_eq!(
            pick(&scene, down.0, down.1, &states),
            Some((1, 0)),
            "ghosted part lets clicks through"
        );
        assert_eq!(
            pick(&scene, Vec3::new(500.0, 0.0, 100.0), -Vec3::Z, &states),
            None,
            "miss"
        );
        assert_eq!(
            pick(&scene, down.0, Vec3::Z, &states),
            None,
            "nothing behind the camera"
        );
    }
}
