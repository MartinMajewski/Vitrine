//! Wavefront OBJ import and export, with an MTL and diffuse textures beside the file.

wit_bindgen::generate!({ world: "format-plugin", path: "../../wit" });

use std::fmt::Write;
use std::io::Cursor;
use vitrine::format::types::{AlphaMode, Material, Mesh, Node, RelatedFile, Texture};

const IDENTITY: [f32; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

struct Obj;

impl Guest for Obj {
    fn info() -> PluginInfo {
        PluginInfo {
            id: "net.martinmajewski.vitrine.obj".into(),
            name: "OBJ".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            extensions: vec!["obj".into()],
            can_import: true,
            can_export: true,
        }
    }

    fn import_scene(data: Vec<u8>, file_name: String) -> Result<Scene, String> {
        let options = tobj::LoadOptions {
            triangulate: true,
            single_index: true,
            ..Default::default()
        };
        let (models, mtl) = tobj::load_obj_buf(&mut Cursor::new(data), &options, |p| {
            let bytes = p
                .to_str()
                .and_then(read_related_file)
                .ok_or(tobj::LoadError::OpenFileFailed)?;
            tobj::load_mtl_buf(&mut Cursor::new(bytes))
        })
        .map_err(|e| format!("not a valid OBJ file: {e}"))?;

        let mut textures = Vec::new();
        let materials = mtl
            .unwrap_or_default()
            .into_iter()
            .map(|m| {
                let [r, g, b] = m.diffuse.unwrap_or([0.8; 3]);
                let alpha = m.dissolve.unwrap_or(1.0);
                let base_color_texture = m.diffuse_texture.as_deref().and_then(|t| {
                    // `map_Kd -s 1 1 1 file.png`: options come first, the file name last.
                    let file = if t.starts_with('-') {
                        t.rsplit(' ').next().unwrap_or(t)
                    } else {
                        t
                    };
                    let data = read_related_file(file)?;
                    textures.push(Texture {
                        name: file.into(),
                        mime_type: mime(file),
                        data,
                    });
                    Some(textures.len() as u32 - 1)
                });
                Material {
                    name: m.name,
                    base_color: (r, g, b, alpha),
                    base_color_texture,
                    metallic: 0.0,
                    roughness: 1.0,
                    metallic_roughness_texture: None,
                    normal_texture: None,
                    occlusion_texture: None,
                    emissive: (0., 0., 0.),
                    emissive_texture: None,
                    alpha_mode: if alpha < 1.0 {
                        AlphaMode::Blend
                    } else {
                        AlphaMode::Opaque
                    },
                    alpha_cutoff: 0.5,
                    double_sided: false,
                }
            })
            .collect::<Vec<_>>();

        let meshes: Vec<Mesh> = models
            .into_iter()
            .map(|m| {
                let t = m.mesh;
                Mesh {
                    name: m.name,
                    colors: t
                        .vertex_color
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .flat_map(|c| [c[0], c[1], c[2], 1.0])
                        .collect(),
                    positions: t.positions,
                    normals: t.normals,
                    // OBJ puts the uv origin bottom-left, the contract top-left.
                    uvs: t
                        .texcoords
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .flat_map(|c| [c[0], 1.0 - c[1]])
                        .collect(),
                    indices: t.indices,
                    material: t
                        .material_id
                        .filter(|&i| i < materials.len())
                        .map(|i| i as u32),
                }
            })
            .collect();
        let name = file_name
            .rsplit('/')
            .next()
            .unwrap_or(&file_name)
            .to_string();
        Ok(Scene {
            name: name.clone(),
            unit_meters: 0.001, // OBJ has no unit; millimetres as for STL.
            roots: vec![0],
            nodes: vec![Node {
                name,
                transform: IDENTITY.to_vec(),
                meshes: (0..meshes.len() as u32).collect(),
                children: vec![],
            }],
            meshes,
            materials,
            textures,
        })
    }

    /// shortcut: geometry only, no MTL; write materials when the contract can return several files.
    fn export_scene(scene: Scene, file_name: String) -> Result<Exported, String> {
        let stem = file_name.rsplit_once('.').map_or(&*file_name, |(s, _)| s);
        let stem = if stem.is_empty() { "model" } else { stem };
        let mtl_file = format!("{}.mtl", no_spaces(stem));
        let materials = unique(
            scene.materials.iter().map(|m| no_spaces(&m.name)).collect(),
            &[],
            |i| format!("material_{i}"),
        );
        let images = unique(
            scene
                .textures
                .iter()
                .map(|t| no_spaces(t.name.rsplit(['/', '\\']).next().unwrap_or_default()))
                .map(|n| if n.starts_with('.') || !n.contains('.') { String::new() } else { n })
                .collect(),
            &[&file_name, &mtl_file],
            |i| format!("{}_{i}.{}", no_spaces(stem), image_ext(&scene.textures[i].mime_type)),
        );

        let mut out = String::from("# Vitrine OBJ export, millimetres\n");
        if !scene.materials.is_empty() {
            let _ = writeln!(out, "mtllib {mtl_file}");
        }
        let mut base = 1usize;
        for (mesh, world) in placed(&scene) {
            let n = mesh.positions.len() / 3;
            let (has_n, has_t) = (mesh.normals.len() == n * 3, mesh.uvs.len() == n * 2);
            let _ = writeln!(
                out,
                "o {}",
                if mesh.name.is_empty() {
                    "mesh"
                } else {
                    &mesh.name
                }
            );
            if let Some(name) = mesh.material.and_then(|m| materials.get(m as usize)) {
                let _ = writeln!(out, "usemtl {name}");
            }
            for p in mesh.positions.as_chunks::<3>().0 {
                let [x, y, z] = apply(&world, [p[0], p[1], p[2]], 1.0);
                let _ = writeln!(out, "v {x} {y} {z}");
            }
            if has_n {
                // shortcut: normals use the upper 3x3, not its inverse transpose; wrong under non-uniform scale.
                for v in mesh.normals.as_chunks::<3>().0 {
                    let [x, y, z] = normalize(apply(&world, [v[0], v[1], v[2]], 0.0));
                    let _ = writeln!(out, "vn {x} {y} {z}");
                }
            }
            if has_t {
                for t in mesh.uvs.as_chunks::<2>().0 {
                    let _ = writeln!(out, "vt {} {}", t[0], 1.0 - t[1]);
                }
            }
            let tris: Vec<usize> = if mesh.indices.is_empty() {
                (0..n).collect()
            } else {
                mesh.indices.iter().map(|&i| i as usize).collect()
            };
            for f in tris.as_chunks::<3>().0 {
                out.push('f');
                for &i in f {
                    let i = base + i;
                    let _ = match (has_t, has_n) {
                        (true, true) => write!(out, " {i}/{i}/{i}"),
                        (true, false) => write!(out, " {i}/{i}"),
                        (false, true) => write!(out, " {i}//{i}"),
                        (false, false) => write!(out, " {i}"),
                    };
                }
                out.push('\n');
            }
            base += n;
        }

        let mut related = Vec::new();
        if !scene.materials.is_empty() {
            let mut mtl = String::from("# Vitrine MTL export\n");
            for (m, name) in scene.materials.iter().zip(&materials) {
                let (r, g, b, a) = m.base_color;
                let _ = writeln!(mtl, "\nnewmtl {name}\nKd {r} {g} {b}");
                if a < 1.0 {
                    let _ = writeln!(mtl, "d {a}");
                }
                if let Some(t) = m.base_color_texture {
                    let _ = writeln!(mtl, "map_Kd {}", images[t as usize]);
                }
            }
            related.push(RelatedFile {
                name: mtl_file,
                data: mtl.into_bytes(),
            });
        }
        // Only diffuse maps: MTL import reads nothing else.
        let mut used: Vec<u32> = scene
            .materials
            .iter()
            .filter_map(|m| m.base_color_texture)
            .collect();
        used.sort_unstable();
        used.dedup();
        for t in used {
            related.push(RelatedFile {
                name: images[t as usize].clone(),
                data: scene.textures[t as usize].data.clone(),
            });
        }
        Ok(Exported {
            data: out.into_bytes(),
            related,
        })
    }
}

fn no_spaces(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join("_")
}

/// `names` with empty ones, duplicates and `taken` replaced by `alt(index)`.
fn unique(names: Vec<String>, taken: &[&str], alt: impl Fn(usize) -> String) -> Vec<String> {
    let mut seen: std::collections::HashSet<String> =
        taken.iter().map(|t| t.to_string()).collect();
    names
        .into_iter()
        .enumerate()
        .map(|(i, n)| {
            let n = if n.is_empty() || seen.contains(&n) {
                alt(i)
            } else {
                n
            };
            seen.insert(n.clone());
            n
        })
        .collect()
}

fn image_ext(mime: &str) -> &str {
    match mime.rsplit('/').next().unwrap_or_default() {
        "jpeg" => "jpg",
        "" => "png",
        ext => ext,
    }
}

fn mime(file: &str) -> String {
    match file
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => "image/jpeg".into(),
        ext => format!("image/{ext}"),
    }
}

/// Every mesh with its world transform in millimetres. Depth cap guards against node cycles.
fn placed(scene: &Scene) -> Vec<(&Mesh, [f32; 16])> {
    let s = scene.unit_meters * 1000.0;
    let mm = [s, 0., 0., 0., 0., s, 0., 0., 0., 0., s, 0., 0., 0., 0., 1.];
    let mut out = Vec::new();
    let mut stack: Vec<(u32, [f32; 16], u32)> = scene.roots.iter().map(|&r| (r, mm, 0)).collect();
    while let Some((i, parent, depth)) = stack.pop() {
        let Some(node) = scene.nodes.get(i as usize).filter(|_| depth < 64) else {
            continue;
        };
        let world = mul(
            &parent,
            node.transform.as_slice().try_into().unwrap_or(&IDENTITY),
        );
        out.extend(
            node.meshes
                .iter()
                .filter_map(|&m| scene.meshes.get(m as usize))
                .map(|m| (m, world)),
        );
        stack.extend(node.children.iter().map(|&c| (c, world, depth + 1)));
    }
    out
}

fn mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    std::array::from_fn(|k| (0..4).map(|i| a[i * 4 + k % 4] * b[(k / 4) * 4 + i]).sum())
}
/// `w` = 1 for points, 0 for directions.
fn apply(m: &[f32; 16], v: [f32; 3], w: f32) -> [f32; 3] {
    std::array::from_fn(|r| m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r] * w)
}
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 0.0 {
        v.map(|x| x / l)
    } else {
        [0., 0., 1.]
    }
}

export!(Obj);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_by_extension() {
        assert_eq!(mime("a/b.JPG"), "image/jpeg");
        assert_eq!(mime("t.png"), "image/png");
    }
}
