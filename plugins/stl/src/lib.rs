//! STL (ASCII and binary) import, binary export.

wit_bindgen::generate!({ world: "format-plugin", path: "../../wit" });

use std::io::Cursor;
use vitrine::format::types::{Mesh, Node};

const IDENTITY: [f32; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

struct Stl;

impl Guest for Stl {
    fn info() -> PluginInfo {
        PluginInfo {
            id: "net.martinmajewski.vitrine.stl".into(),
            name: "STL".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            extensions: vec!["stl".into()],
            can_import: true,
            can_export: true,
        }
    }

    fn import_scene(data: Vec<u8>, file_name: String) -> Result<Scene, String> {
        let stl = stl_io::read_stl(&mut Cursor::new(data))
            .map_err(|e| format!("not a valid STL file: {e}"))?;
        let positions = stl
            .vertices
            .iter()
            .flat_map(|v| [v[0], v[1], v[2]])
            .collect();
        let indices = stl
            .faces
            .iter()
            .flat_map(|f| f.vertices.map(|i| i as u32))
            .collect();
        let name = file_name
            .rsplit('/')
            .next()
            .unwrap_or(&file_name)
            .to_string();
        Ok(Scene {
            name: name.clone(),
            unit_meters: 0.001, // STL has no unit; millimetres is the 3D-printing convention.
            roots: vec![0],
            nodes: vec![Node {
                name: name.clone(),
                transform: IDENTITY.to_vec(),
                meshes: vec![0],
                children: vec![],
            }],
            meshes: vec![Mesh {
                name,
                positions,
                normals: vec![],
                colors: vec![],
                uvs: vec![],
                indices,
                material: None,
            }],
            materials: vec![],
            textures: vec![],
        })
    }

    fn export_scene(scene: Scene, _file_name: String) -> Result<Exported, String> {
        let triangles = world_triangles(&scene)
            .map(|[a, b, c]| {
                let n = normalize(cross(sub(b, a), sub(c, a)));
                stl_io::Triangle {
                    normal: stl_io::Normal::new(n),
                    vertices: [a, b, c].map(stl_io::Vertex::new),
                }
            })
            .collect::<Vec<_>>();
        let mut out = Vec::new();
        stl_io::write_stl(&mut out, triangles.iter()).map_err(|e| e.to_string())?;
        Ok(Exported {
            data: out,
            related: vec![],
        })
    }
}

/// Every triangle in millimetres, with node transforms applied.
fn world_triangles(scene: &Scene) -> impl Iterator<Item = [[f32; 3]; 3]> + '_ {
    let mm = scene.unit_meters * 1000.0;
    let mut placed = Vec::new();
    let mut stack: Vec<(u32, [f32; 16], u32)> =
        scene.roots.iter().map(|&r| (r, scale(mm), 0)).collect();
    while let Some((i, parent, depth)) = stack.pop() {
        // Depth cap instead of a visited set: the host validated indices but not acyclicity.
        let Some(node) = scene.nodes.get(i as usize).filter(|_| depth < 64) else {
            continue;
        };
        let world = mul(
            &parent,
            node.transform.as_slice().try_into().unwrap_or(&IDENTITY),
        );
        placed.extend(
            node.meshes
                .iter()
                .filter_map(|&m| scene.meshes.get(m as usize))
                .map(|m| (m, world)),
        );
        stack.extend(node.children.iter().map(|&c| (c, world, depth + 1)));
    }
    placed.into_iter().flat_map(|(m, w)| {
        let p = move |i: usize| {
            apply(
                &w,
                [
                    m.positions[i * 3],
                    m.positions[i * 3 + 1],
                    m.positions[i * 3 + 2],
                ],
            )
        };
        let tris = if m.indices.is_empty() {
            m.positions.len() / 9
        } else {
            m.indices.len() / 3
        };
        (0..tris).map(move |t| {
            let i = |c: usize| {
                if m.indices.is_empty() {
                    t * 3 + c
                } else {
                    m.indices[t * 3 + c] as usize
                }
            };
            [p(i(0)), p(i(1)), p(i(2))]
        })
    })
}

fn scale(s: f32) -> [f32; 16] {
    [s, 0., 0., 0., 0., s, 0., 0., 0., 0., s, 0., 0., 0., 0., 1.]
}
fn mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    std::array::from_fn(|k| (0..4).map(|i| a[i * 4 + k % 4] * b[(k / 4) * 4 + i]).sum())
}
fn apply(m: &[f32; 16], v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|r| m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r])
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 0.0 {
        v.map(|x| x / l)
    } else {
        [0., 0., 1.]
    }
}

export!(Stl);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_major_mul_and_apply() {
        let t = [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 5., 6., 7., 1.,
        ];
        assert_eq!(apply(&mul(&scale(2.0), &t), [1., 1., 1.]), [12., 14., 16.]);
    }
}
