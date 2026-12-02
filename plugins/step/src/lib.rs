//! STEP (AP203/AP214/AP242) import: B-rep solids meshed to the host's precision, as an
//! assembly tree with part names, colours and the file's length unit. Import only (028).

wit_bindgen::generate!({ world: "format-plugin", path: "../../wit" });

mod flatten;
// Vendored foxtrot code (see NOTICE): kept close to upstream, so not reformatted or linted.
#[rustfmt::skip]
#[allow(clippy::all, deprecated, dead_code)]
mod triangulate;
mod units;

use vitrine::format::types::{Mesh, Node};

struct Step;

impl Guest for Step {
    fn info() -> PluginInfo {
        PluginInfo {
            id: "net.martinmajewski.vitrine.step".into(),
            name: "STEP".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            extensions: vec!["step".into(), "stp".into()],
            can_import: true,
            can_export: false,
        }
    }

    fn import_scene(data: Vec<u8>, file_name: String) -> Result<Scene, String> {
        let (deviation_mm, angle_deg) = mesh_precision();
        let (scene, warnings) = build(&data, &file_name, deviation_mm, angle_deg)?;
        for w in warnings {
            report_warning(&w);
        }
        Ok(scene)
    }

    fn export_scene(_scene: Scene, _file_name: String) -> Result<Exported, String> {
        Err("STEP files can't be written from a mesh".into())
    }
}

export!(Step);

/// Reads a STEP file into a scene, meshed so no triangle strays more than `deviation_mm` from
/// the exact surfaces and no corner turns more than `angle_deg`. Returns the warnings too.
fn build(
    data: &[u8],
    file_name: &str,
    deviation_mm: f32,
    angle_deg: f32,
) -> Result<(Scene, Vec<String>), String> {
    let text = String::from_utf8_lossy(data);
    if !text.trim_start().starts_with("ISO-10303-21") {
        return Err("not a STEP file".into());
    }
    if !text.contains("END-ISO-10303-21") {
        return Err("the STEP file is incomplete (it ends early)".into());
    }
    let unit_meters = units::unit_meters(&text);
    let deviation = f64::from(deviation_mm) * 0.001 / f64::from(unit_meters);
    triangulate::set_tolerance(deviation, f64::from(angle_deg).to_radians());

    let flat = flatten::flatten(data);
    let file = step::step_file::StepFile::parse(&flat);
    let model = triangulate::triangulate::triangulate(&file);

    let name = file_name
        .rsplit('/')
        .next()
        .unwrap_or(file_name)
        .to_string();
    let mut meshes = Vec::new();
    let mut triangles = 0;
    for (i, body) in model.meshes.iter().enumerate() {
        triangles += body.mesh.triangles.len();
        meshes.push(wit_mesh(format!("Body {}", i + 1), body));
    }
    let stats = &model.stats;
    if triangles == 0 {
        return Err(if stats.num_faces == 0 {
            "no 3D geometry found".into()
        } else {
            format!("none of the {} faces could be meshed", stats.num_faces)
        });
    }
    let mut warnings = Vec::new();
    if stats.num_errors > 0 {
        warnings.push(format!(
            "{} of {} faces could not be shown",
            stats.num_errors, stats.num_faces
        ));
    }
    let nodes = model
        .parts
        .iter()
        .map(|p| Node {
            name: p.name.clone(),
            transform: p.transform.as_slice().iter().map(|&v| v as f32).collect(),
            meshes: p.meshes.iter().map(|&m| m as u32).collect(),
            children: p.children.iter().map(|&c| c as u32).collect(),
        })
        .collect();
    let scene = Scene {
        name,
        unit_meters,
        roots: model.roots.iter().map(|&r| r as u32).collect(),
        nodes,
        meshes,
        materials: vec![],
        textures: vec![],
    };
    Ok((scene, warnings))
}

fn wit_mesh(name: String, body: &triangulate::triangulate::BodyMesh) -> Mesh {
    let verts = &body.mesh.verts;
    let positions = verts
        .iter()
        .flat_map(|v| [v.pos.x, v.pos.y, v.pos.z].map(|c| c as f32))
        .collect();
    let normals: Vec<f32> = verts
        .iter()
        .flat_map(|v| {
            let n = v.norm.normalize();
            [n.x, n.y, n.z].map(|c| c as f32)
        })
        .collect();
    // A vertex nothing uses or a degenerate normal: let the host shade the body flat.
    let normals = if normals.iter().all(|c| c.is_finite()) {
        normals
    } else {
        vec![]
    };
    let colors = match body.color {
        Some(c) => {
            let rgba = [
                srgb_to_linear(c.x),
                srgb_to_linear(c.y),
                srgb_to_linear(c.z),
                1.0,
            ];
            verts.iter().flat_map(|_| rgba).collect()
        }
        None => vec![],
    };
    Mesh {
        name,
        positions,
        normals,
        colors,
        uvs: vec![],
        indices: body
            .mesh
            .triangles
            .iter()
            .flat_map(|t| [t.verts.x, t.verts.y, t.verts.z])
            .collect(),
        material: None,
    }
}

/// STEP colours are display (sRGB) values; the scene wants linear ones.
fn srgb_to_linear(c: f64) -> f32 {
    let c = c.clamp(0.0, 1.0) as f32;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRESETS: [(f32, f32); 3] = [(0.1, 30.0), (0.05, 15.0), (0.01, 5.0)];

    fn sample(name: &str) -> Vec<u8> {
        std::fs::read(format!(
            "{}/../../samples/step/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    }

    fn open(name: &str, (d, a): (f32, f32)) -> (Scene, Vec<String>) {
        build(&sample(name), name, d, a).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    fn triangle_count(s: &Scene) -> usize {
        s.meshes.iter().map(|m| m.indices.len() / 3).sum()
    }

    /// World-space bounding box in metres (one level of node transforms is enough for the samples).
    fn bbox_m(s: &Scene) -> ([f32; 3], [f32; 3]) {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        let mut visit = vec![(0usize, glm_identity())];
        visit.clear();
        for &r in &s.roots {
            visit.push((r as usize, glm_identity()));
        }
        while let Some((n, parent)) = visit.pop() {
            let node = &s.nodes[n];
            let m = mul(&parent, &node.transform);
            for &mi in &node.meshes {
                for p in s.meshes[mi as usize].positions.chunks(3) {
                    for k in 0..3 {
                        let w = m[k] * p[0] + m[4 + k] * p[1] + m[8 + k] * p[2] + m[12 + k];
                        lo[k] = lo[k].min(w * s.unit_meters);
                        hi[k] = hi[k].max(w * s.unit_meters);
                    }
                }
            }
            for &c in &node.children {
                visit.push((c as usize, m.clone()));
            }
        }
        (lo, hi)
    }

    fn glm_identity() -> Vec<f32> {
        vec![
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ]
    }

    fn mul(a: &[f32], b: &[f32]) -> Vec<f32> {
        let mut out = vec![0.0; 16];
        for c in 0..4 {
            for r in 0..4 {
                out[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
            }
        }
        out
    }

    #[test]
    fn every_sample_opens_at_every_preset() {
        for name in [
            "bracket.step",
            "bracket-inch.step",
            "assembly.step",
            "freeform.step",
        ] {
            for p in PRESETS {
                let (s, warnings) = open(name, p);
                assert!(triangle_count(&s) > 0, "{name}");
                assert!(warnings.is_empty(), "{name} {p:?}: {warnings:?}");
            }
        }
    }

    #[test]
    fn bracket_has_real_size_and_name() {
        let (s, _) = open("bracket.step", PRESETS[1]);
        assert_eq!(s.unit_meters, 0.001);
        let (lo, hi) = bbox_m(&s);
        for (got, want) in lo
            .iter()
            .chain(&hi)
            .zip([-0.04, -0.025, 0.0, 0.04, 0.025, 0.021])
        {
            assert!((got - want).abs() < 1e-5, "{lo:?} {hi:?}");
        }
        assert_eq!(s.nodes[s.roots[0] as usize].name, "bracket");
    }

    #[test]
    fn inch_file_opens_at_the_same_size() {
        let (mm, _) = open("bracket.step", PRESETS[1]);
        let (inch, _) = open("bracket-inch.step", PRESETS[1]);
        assert_eq!(inch.unit_meters, 0.0254);
        let (a, b) = (bbox_m(&mm), bbox_m(&inch));
        for (x, y) in a.0.iter().chain(&a.1).zip(b.0.iter().chain(&b.1)) {
            assert!((x - y).abs() < 1e-5, "{a:?} vs {b:?}");
        }
    }

    #[test]
    fn assembly_has_named_coloured_parts() {
        let (s, _) = open("assembly.step", PRESETS[1]);
        let names: Vec<&str> = s.nodes.iter().map(|n| n.name.as_str()).collect();
        for want in [
            "Base", "Post", "Post (2)", "Post (3)", "Post (4)", "Lid", "Knob",
        ] {
            assert!(names.contains(&want), "{names:?}");
        }
        assert!(
            s.meshes.iter().all(|m| !m.colors.is_empty()),
            "every body has a colour"
        );
        let (lo, hi) = bbox_m(&s);
        assert!(
            (lo[2] - 0.0).abs() < 1e-5 && (hi[2] - 0.055).abs() < 1e-5,
            "{lo:?} {hi:?}"
        );
    }

    #[test]
    fn finer_presets_make_more_triangles() {
        for name in ["bracket.step", "freeform.step"] {
            let counts: Vec<usize> = PRESETS
                .iter()
                .map(|&p| triangle_count(&open(name, p).0))
                .collect();
            assert!(
                counts[0] < counts[1] && counts[1] < counts[2],
                "{name}: {counts:?}"
            );
            assert!(counts[2] >= 3 * counts[0], "{name}: {counts:?}");
        }
    }

    #[test]
    fn deviation_stays_within_the_limit() {
        for name in ["bracket.step", "assembly.step", "freeform.step"] {
            let text = String::from_utf8(sample(name)).unwrap();
            for (d, a) in PRESETS {
                triangulate::set_tolerance(f64::from(d), f64::from(a).to_radians());
                let flat = flatten::flatten(text.as_bytes());
                let model =
                    triangulate::triangulate::triangulate(&step::step_file::StepFile::parse(&flat));
                assert!(
                    model.stats.max_deviation <= f64::from(d) * 1.05,
                    "{name} at {d} mm: {}",
                    model.stats.max_deviation
                );
            }
        }
    }

    #[test]
    fn boss_cylinder_triangles_stay_within_the_limit() {
        // Independent of the mesher's own bookkeeping: the bracket's Ø20 boss (axis Z, z 6..18).
        for (d, a) in PRESETS {
            let (s, _) = open("bracket.step", (d, a));
            let mut checked = 0;
            for m in &s.meshes {
                let p = |i: u32| &m.positions[i as usize * 3..i as usize * 3 + 3];
                for t in m.indices.chunks(3) {
                    let v = [p(t[0]), p(t[1]), p(t[2])];
                    // all corners on the Ø20 side wall, and the triangle not flat in z (not the plate top)
                    let on_boss = v.iter().all(|q| {
                        ((q[0] * q[0] + q[1] * q[1]).sqrt() - 10.0).abs() < 1e-3
                            && q[2] > 5.99
                            && q[2] < 18.01
                    }) && v.iter().map(|q| q[2]).fold(f32::MIN, f32::max)
                        - v.iter().map(|q| q[2]).fold(f32::MAX, f32::min)
                        > 1e-3;
                    if on_boss {
                        let c: Vec<f32> = (0..3)
                            .map(|k| (v[0][k] + v[1][k] + v[2][k]) / 3.0)
                            .collect();
                        let off = 10.0 - (c[0] * c[0] + c[1] * c[1]).sqrt();
                        assert!(
                            off <= d * 1.05,
                            "centroid {off} mm inside the boss at {d} mm"
                        );
                        checked += 1;
                    }
                }
            }
            assert!(checked > 0, "found boss triangles at {d}");
        }
    }

    #[test]
    fn triangles_face_outwards() {
        // Winding must agree with the surface normals, or the renderer shows faces inside out.
        for name in ["bracket.step", "assembly.step", "freeform.step"] {
            let (s, _) = open(name, PRESETS[1]);
            let (mut agree, mut total) = (0, 0);
            for m in &s.meshes {
                let p = |i: u32| glm_v(&m.positions, i);
                let n = |i: u32| glm_v(&m.normals, i);
                for t in m.indices.chunks(3) {
                    let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
                    let face = cross(sub(b, a), sub(c, a));
                    let vn = add(add(n(t[0]), n(t[1])), n(t[2]));
                    if dot(face, face) > 1e-12 {
                        total += 1;
                        agree += usize::from(dot(face, vn) > 0.0);
                    }
                }
            }
            assert!(
                agree as f32 >= 0.99 * total as f32,
                "{name}: {agree} of {total}"
            );
        }
    }

    fn glm_v(v: &[f32], i: u32) -> [f32; 3] {
        let i = i as usize * 3;
        [v[i], v[i + 1], v[i + 2]]
    }
    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }
    fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }
    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    #[test]
    fn broken_files_are_errors_not_crashes() {
        assert!(
            build(&sample("truncated.step"), "truncated.step", 0.05, 15.0)
                .unwrap_err()
                .contains("incomplete")
        );
        assert!(
            build(b"solid cube\nendsolid", "x.step", 0.05, 15.0)
                .unwrap_err()
                .contains("not a STEP")
        );
        assert!(build(&[0xff, 0x00, 0x13], "x.stp", 0.05, 15.0).is_err());
    }

    #[test]
    fn step_strings_are_decoded() {
        use triangulate::triangulate::decode_step_string as d;
        assert_eq!(d("Geh\\X2\\00E4\\X0\\use"), "Gehäuse");
        assert_eq!(d("M\\X\\FCller"), "Müller");
        assert_eq!(d("it''s"), "it's");
    }
}

#[cfg(test)]
mod bench {
    /// `STEP_BENCH=<file list, one per line> cargo test --release -p vitrine-plugin-step bench -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn bench() {
        let list = std::fs::read_to_string(std::env::var("STEP_BENCH").unwrap()).unwrap();
        for path in list.lines().filter(|l| !l.is_empty()) {
            let data = std::fs::read(path).unwrap();
            let mut line = format!("{:>6} KB", data.len() / 1024);
            for (d, a) in [(0.1, 30.0), (0.05, 15.0), (0.01, 5.0)] {
                let t = std::time::Instant::now();
                let r = std::panic::catch_unwind(|| super::build(&data, "x.step", d, a));
                let secs = t.elapsed().as_secs_f32();
                line += &match r {
                    Ok(Ok((s, w))) => format!(
                        " | {secs:5.2}s {:>7} tris{}",
                        s.meshes.iter().map(|m| m.indices.len() / 3).sum::<usize>(),
                        if w.is_empty() {
                            String::new()
                        } else {
                            format!(" [{}]", w[0])
                        }
                    ),
                    Ok(Err(e)) => format!(" | ERR {e}"),
                    Err(_) => " | PANIC".into(),
                };
            }
            println!("{line}");
        }
    }
}
