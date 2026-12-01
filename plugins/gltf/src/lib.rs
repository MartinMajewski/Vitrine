//! glTF 2.0 import (GLB and .gltf; buffers from the GLB blob, data URIs or files beside it)
//! and GLB export. glTF is Y-up metres; Vitrine is Z-up, so a root node rotates between them.

wit_bindgen::generate!({ world: "format-plugin", path: "../../wit" });

use base64::Engine as _;
use serde_json::{Value, json};
use std::borrow::Cow;
use vitrine::format::types::{AlphaMode, Material, Mesh, Node, Texture};

/// +90° about X: glTF's +Y becomes +Z.
const Y_UP_TO_Z_UP: [f32; 16] = [
    1., 0., 0., 0., 0., 0., 1., 0., 0., -1., 0., 0., 0., 0., 0., 1.,
];

struct Gltf;

impl Guest for Gltf {
    fn info() -> PluginInfo {
        PluginInfo {
            id: "net.martinmajewski.vitrine.gltf".into(),
            name: "glTF".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            extensions: vec!["glb".into(), "gltf".into()],
            can_import: true,
            can_export: true,
        }
    }

    fn import_scene(data: Vec<u8>, file_name: String) -> Result<Scene, String> {
        let gltf::Gltf { document, blob } =
            gltf::Gltf::from_slice(&data).map_err(|e| format!("not a valid glTF file: {e}"))?;
        let buffers = document
            .buffers()
            .map(|b| {
                let bytes = match b.source() {
                    gltf::buffer::Source::Bin => blob.clone(),
                    gltf::buffer::Source::Uri(uri) => load_uri(uri).map(|(d, _)| d),
                }
                .ok_or_else(|| format!("glTF: buffer {} not found", b.index()))?;
                if bytes.len() < b.length() {
                    return Err(format!("glTF: buffer {} is too short", b.index()));
                }
                Ok(bytes)
            })
            .collect::<Result<Vec<_>, String>>()?;

        // Image index → texture index; images that can't be loaded are left out.
        let mut textures = Vec::new();
        let image_tex: Vec<Option<u32>> = document
            .images()
            .map(|img| {
                let (data, mime) = match img.source() {
                    gltf::image::Source::View { view, mime_type } => {
                        let b = buffers.get(view.buffer().index())?;
                        let bytes = b.get(view.offset()..view.offset() + view.length())?;
                        (bytes.to_vec(), Some(mime_type.to_string()))
                    }
                    gltf::image::Source::Uri { uri, mime_type } => {
                        let (d, m) = load_uri(uri)?;
                        (d, mime_type.map(str::to_string).or(m))
                    }
                };
                let mime_type = mime.unwrap_or_else(|| sniff(&data).into());
                textures.push(Texture {
                    name: img.name().unwrap_or_default().into(),
                    mime_type,
                    data,
                });
                Some(textures.len() as u32 - 1)
            })
            .collect();
        let tex = |t: gltf::Texture| image_tex[t.source().index()];

        let materials: Vec<Material> = document
            .materials()
            .map(|m| {
                let pbr = m.pbr_metallic_roughness();
                let [r, g, b, a] = pbr.base_color_factor();
                let [er, eg, eb] = m.emissive_factor();
                Material {
                    name: m.name().unwrap_or_default().into(),
                    base_color: (r, g, b, a),
                    base_color_texture: pbr.base_color_texture().and_then(|i| tex(i.texture())),
                    metallic: pbr.metallic_factor(),
                    roughness: pbr.roughness_factor(),
                    metallic_roughness_texture: pbr
                        .metallic_roughness_texture()
                        .and_then(|i| tex(i.texture())),
                    normal_texture: m.normal_texture().and_then(|i| tex(i.texture())),
                    occlusion_texture: m.occlusion_texture().and_then(|i| tex(i.texture())),
                    emissive: (er, eg, eb),
                    emissive_texture: m.emissive_texture().and_then(|i| tex(i.texture())),
                    alpha_mode: match m.alpha_mode() {
                        gltf::material::AlphaMode::Opaque => AlphaMode::Opaque,
                        gltf::material::AlphaMode::Mask => AlphaMode::Mask,
                        gltf::material::AlphaMode::Blend => AlphaMode::Blend,
                    },
                    alpha_cutoff: m.alpha_cutoff().unwrap_or(0.5),
                    double_sided: m.double_sided(),
                }
            })
            .collect();

        // One scene mesh per triangle primitive; remember which belong to each glTF mesh.
        let mut meshes = Vec::new();
        let mut mesh_parts = Vec::new();
        for mesh in document.meshes() {
            let mut parts = Vec::new();
            for p in mesh.primitives() {
                // shortcut: points, lines, strips and fans are skipped; convert strips/fans if files need them.
                if p.mode() != gltf::mesh::Mode::Triangles {
                    continue;
                }
                let r = p.reader(|b| buffers.get(b.index()).map(Vec::as_slice));
                let Some(pos) = r.read_positions() else {
                    continue;
                };
                meshes.push(Mesh {
                    name: mesh.name().unwrap_or_default().into(),
                    positions: pos.flatten().collect(),
                    normals: r
                        .read_normals()
                        .map(|n| n.flatten().collect())
                        .unwrap_or_default(),
                    colors: r
                        .read_colors(0)
                        .map(|c| c.into_rgba_f32().flatten().collect())
                        .unwrap_or_default(),
                    uvs: r
                        .read_tex_coords(0)
                        .map(|t| t.into_f32().flatten().collect())
                        .unwrap_or_default(),
                    indices: r
                        .read_indices()
                        .map(|i| i.into_u32().collect())
                        .unwrap_or_default(),
                    material: p.material().index().map(|i| i as u32),
                });
                parts.push(meshes.len() as u32 - 1);
            }
            mesh_parts.push(parts);
        }

        let mut nodes: Vec<Node> = document
            .nodes()
            .map(|n| Node {
                name: n.name().unwrap_or_default().into(),
                transform: n.transform().matrix().into_iter().flatten().collect(),
                meshes: n
                    .mesh()
                    .map(|m| mesh_parts[m.index()].clone())
                    .unwrap_or_default(),
                children: n.children().map(|c| c.index() as u32).collect(),
            })
            .collect();
        let top: Vec<u32> = match document
            .default_scene()
            .or_else(|| document.scenes().next())
        {
            Some(s) => s.nodes().map(|n| n.index() as u32).collect(),
            None => {
                let mut child = vec![false; nodes.len()];
                nodes
                    .iter()
                    .flat_map(|n| &n.children)
                    .for_each(|&c| child[c as usize] = true);
                (0..nodes.len() as u32)
                    .filter(|&i| !child[i as usize])
                    .collect()
            }
        };
        nodes.push(Node {
            name: "Y-up to Z-up".into(),
            transform: Y_UP_TO_Z_UP.to_vec(),
            meshes: vec![],
            children: top,
        });
        Ok(Scene {
            name: file_name.rsplit('/').next().unwrap_or(&file_name).into(),
            unit_meters: 1.0,
            roots: vec![nodes.len() as u32 - 1],
            nodes,
            meshes,
            materials,
            textures,
        })
    }

    fn export_scene(scene: Scene, _file_name: String) -> Result<Exported, String> {
        let mut out = Bin::default();
        let mut meshes = Vec::new();
        for m in &scene.meshes {
            let mut attrs = json!({"POSITION": out.accessor(&m.positions, "VEC3", 3, true)});
            if !m.normals.is_empty() {
                attrs["NORMAL"] = json!(out.accessor(&m.normals, "VEC3", 3, false));
            }
            if !m.colors.is_empty() {
                attrs["COLOR_0"] = json!(out.accessor(&m.colors, "VEC4", 4, false));
            }
            if !m.uvs.is_empty() {
                attrs["TEXCOORD_0"] = json!(out.accessor(&m.uvs, "VEC2", 2, false));
            }
            let mut prim = json!({"attributes": attrs, "mode": 4});
            if !m.indices.is_empty() {
                let bytes: Vec<u8> = m.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
                let v = out.view(&bytes);
                out.accessors.push(json!({"bufferView": v, "componentType": 5125, "count": m.indices.len(), "type": "SCALAR"}));
                prim["indices"] = json!(out.accessors.len() - 1);
            }
            if let Some(mat) = m.material {
                prim["material"] = json!(mat);
            }
            meshes.push(json!({"name": m.name, "primitives": [prim]}));
        }

        let images: Vec<Value> = scene
            .textures
            .iter()
            .map(|t| json!({"name": t.name, "mimeType": t.mime_type, "bufferView": out.view(&t.data)}))
            .collect();
        let textures: Vec<Value> = (0..images.len()).map(|i| json!({"source": i})).collect();
        let materials: Vec<Value> = scene.materials.iter().map(material_json).collect();

        // glTF nodes hold one mesh each; extra meshes go to child nodes appended after the scene's.
        let mut nodes: Vec<Value> = Vec::new();
        let mut extra = Vec::new();
        for n in &scene.nodes {
            let mut node = json!({"name": n.name, "matrix": n.transform});
            let mut children: Vec<usize> = n.children.iter().map(|&c| c as usize).collect();
            match n.meshes.as_slice() {
                [] => {}
                [m] => node["mesh"] = json!(m),
                many => {
                    for &m in many {
                        children.push(scene.nodes.len() + extra.len());
                        extra.push(json!({"mesh": m}));
                    }
                }
            }
            if !children.is_empty() {
                node["children"] = json!(children);
            }
            nodes.push(node);
        }
        nodes.extend(extra);
        // Back to Y-up metres: inverse rotation (-90° about X) times the unit scale.
        let u = scene.unit_meters;
        nodes.push(json!({
            "name": "Z-up to Y-up",
            "matrix": [u, 0., 0., 0., 0., 0., -u, 0., 0., u, 0., 0., 0., 0., 0., 1.],
            "children": scene.roots,
        }));

        let Bin {
            mut bin,
            views,
            accessors,
        } = out;
        bin.resize(bin.len().next_multiple_of(4), 0);
        let mut root = json!({
            "asset": {"version": "2.0", "generator": "Vitrine"},
            "scene": 0,
            "scenes": [{"nodes": [nodes.len() - 1]}],
            "nodes": nodes,
            "meshes": meshes,
            "materials": materials,
            "accessors": accessors,
            "bufferViews": views,
            "buffers": [{"byteLength": bin.len()}],
        });
        if !images.is_empty() {
            root["images"] = json!(images);
            root["textures"] = json!(textures);
        }
        let json = serde_json::to_vec(&root).map_err(|e| e.to_string())?;
        gltf::binary::Glb {
            header: gltf::binary::Header {
                magic: *b"glTF",
                version: 2,
                length: 0,
            },
            json: Cow::Owned(json),
            bin: Some(Cow::Owned(bin)),
        }
        .to_vec()
        .map(|data| Exported {
            data,
            related: vec![],
        })
        .map_err(|e| e.to_string())
    }
}

/// The GLB binary chunk with its buffer views and accessors.
#[derive(Default)]
struct Bin {
    bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Bin {
    /// Appends bytes as a 4-aligned buffer view and returns its index.
    fn view(&mut self, bytes: &[u8]) -> usize {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        self.views
            .push(json!({"buffer": 0, "byteOffset": self.bin.len(), "byteLength": bytes.len()}));
        self.bin.extend_from_slice(bytes);
        self.views.len() - 1
    }

    /// Float accessor with `n` components per element; positions need min/max.
    fn accessor(&mut self, data: &[f32], ty: &str, n: usize, minmax: bool) -> usize {
        let bytes: Vec<u8> = data.iter().flat_map(|f| f.to_le_bytes()).collect();
        let v = self.view(&bytes);
        let mut a =
            json!({"bufferView": v, "componentType": 5126, "count": data.len() / n, "type": ty});
        if minmax {
            let range = |f: fn(f32, f32) -> f32, init| {
                (0..n)
                    .map(|k| data.iter().skip(k).step_by(n).copied().fold(init, f))
                    .collect::<Vec<_>>()
            };
            a["min"] = json!(range(f32::min, f32::INFINITY));
            a["max"] = json!(range(f32::max, f32::NEG_INFINITY));
        }
        self.accessors.push(a);
        self.accessors.len() - 1
    }
}

fn material_json(m: &Material) -> Value {
    let (r, g, b, a) = m.base_color;
    let mut pbr = json!({"baseColorFactor": [r, g, b, a], "metallicFactor": m.metallic, "roughnessFactor": m.roughness});
    if let Some(t) = m.base_color_texture {
        pbr["baseColorTexture"] = json!({"index": t});
    }
    if let Some(t) = m.metallic_roughness_texture {
        pbr["metallicRoughnessTexture"] = json!({"index": t});
    }
    let (er, eg, eb) = m.emissive;
    let mut out = json!({
        "name": m.name,
        "pbrMetallicRoughness": pbr,
        "emissiveFactor": [er, eg, eb],
        "alphaMode": match m.alpha_mode { AlphaMode::Opaque => "OPAQUE", AlphaMode::Mask => "MASK", AlphaMode::Blend => "BLEND" },
        "doubleSided": m.double_sided,
    });
    if m.alpha_mode == AlphaMode::Mask {
        out["alphaCutoff"] = json!(m.alpha_cutoff);
    }
    for (key, t) in [
        ("normalTexture", m.normal_texture),
        ("occlusionTexture", m.occlusion_texture),
        ("emissiveTexture", m.emissive_texture),
    ] {
        if let Some(t) = t {
            out[key] = json!({"index": t});
        }
    }
    out
}

/// A `data:` URI or a file beside the glTF; returns the bytes and the URI's mime type if any.
fn load_uri(uri: &str) -> Option<(Vec<u8>, Option<String>)> {
    if let Some(rest) = uri.strip_prefix("data:") {
        let (head, body) = rest.split_once(',')?;
        let mime = head.strip_suffix(";base64")?;
        let data = base64::engine::general_purpose::STANDARD
            .decode(body)
            .ok()?;
        return Some((data, (!mime.is_empty()).then(|| mime.to_string())));
    }
    Some((read_related_file(&percent_decode(uri)?)?, None))
}

fn percent_decode(s: &str) -> Option<String> {
    let mut out = Vec::new();
    let mut b = s.bytes();
    while let Some(c) = b.next() {
        if c == b'%' {
            let hex = [b.next()?, b.next()?];
            out.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
        } else {
            out.push(c);
        }
    }
    String::from_utf8(out).ok()
}

fn sniff(data: &[u8]) -> &'static str {
    if data.starts_with(b"\x89PNG") {
        "image/png"
    } else if data.starts_with(&[0xFF, 0xD8]) {
        "image/jpeg"
    } else {
        "application/octet-stream"
    }
}

export!(Gltf);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uris() {
        assert_eq!(percent_decode("a%20b.bin").as_deref(), Some("a b.bin"));
        assert_eq!(percent_decode("bad%2"), None);
        let (d, m) = load_uri("data:application/octet-stream;base64,AAEC").unwrap();
        assert_eq!(
            (d, m.as_deref()),
            (vec![0, 1, 2], Some("application/octet-stream"))
        );
    }
}
