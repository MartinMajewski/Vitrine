//! 3MF import (units, objects, components, build items, base materials, colour groups)
//! and export (one object per mesh, world transform baked, millimetres).

wit_bindgen::generate!({ world: "format-plugin", path: "../../wit" });

use quick_xml::events::{BytesStart, Event};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Cursor, Read, Write};
use vitrine::format::types::{AlphaMode, Material, Mesh, Node};

const IDENTITY: [f32; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
/// Guards against component graphs that fan out exponentially.
const MAX_NODES: usize = 100_000;

struct ThreeMf;

impl Guest for ThreeMf {
    fn info() -> PluginInfo {
        PluginInfo {
            id: "net.martinmajewski.vitrine.3mf".into(),
            name: "3MF".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            extensions: vec!["3mf".into()],
            can_import: true,
            can_export: true,
        }
    }

    fn import_scene(data: Vec<u8>, file_name: String) -> Result<Scene, String> {
        let mut zip = zip::ZipArchive::new(Cursor::new(data))
            .map_err(|e| format!("not a valid 3MF file: {e}"))?;
        let model_path = read_entry(&mut zip, "_rels/.rels")
            .ok()
            .and_then(|rels| start_part(&rels))
            .unwrap_or_else(|| "3D/3dmodel.model".into());
        let xml = read_entry(&mut zip, &model_path)?;
        let name = file_name.rsplit('/').next().unwrap_or(&file_name);
        parse_model(&xml, name)
    }

    fn export_scene(scene: Scene, _file_name: String) -> Result<Exported, String> {
        let model = write_model(&scene);
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (path, body) in [
            ("[Content_Types].xml", CONTENT_TYPES),
            ("_rels/.rels", RELS),
            ("3D/3dmodel.model", model.as_str()),
        ] {
            zip.start_file(path, opts).map_err(|e| e.to_string())?;
            zip.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
        }
        Ok(Exported {
            data: zip.finish().map_err(|e| e.to_string())?.into_inner(),
            related: vec![],
        })
    }
}

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/></Relationships>"#;

fn read_entry(zip: &mut zip::ZipArchive<Cursor<Vec<u8>>>, path: &str) -> Result<String, String> {
    let mut s = String::new();
    zip.by_name(path)
        .map_err(|e| format!("3MF: {path}: {e}"))?
        .read_to_string(&mut s)
        .map_err(|e| format!("3MF: {path}: {e}"))?;
    Ok(s)
}

/// The model part named by the package's 3D-model relationship.
fn start_part(rels: &str) -> Option<String> {
    let mut r = quick_xml::Reader::from_str(rels);
    loop {
        match r.read_event().ok()? {
            Event::Eof => return None,
            Event::Start(e) | Event::Empty(e)
                if e.local_name().as_ref() == b"Relationship"
                    && attr(&e, "Type").is_some_and(|t| t.ends_with("/3dmodel")) =>
            {
                return attr(&e, "Target").map(|t| t.trim_start_matches('/').to_string());
            }
            _ => {}
        }
    }
}

fn attr(e: &BytesStart, name: &str) -> Option<String> {
    e.attributes().flatten().find_map(|a| {
        (a.key.local_name().as_ref() == name.as_bytes())
            .then(|| a.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok())
            .flatten()
            .map(|v| v.into_owned())
    })
}

fn num<T: std::str::FromStr>(e: &BytesStart, name: &str) -> Result<Option<T>, String> {
    attr(e, name)
        .map(|v| {
            v.trim()
                .parse()
                .map_err(|_| format!("3MF: bad {name}=\"{v}\""))
        })
        .transpose()
}

fn need<T: std::str::FromStr>(e: &BytesStart, name: &str) -> Result<T, String> {
    num(e, name)?.ok_or_else(|| format!("3MF: missing {name}"))
}

/// `m00 m01 m02 m10 … m32` (row vectors) → column-major 4x4.
fn transform(e: &BytesStart) -> Result<[f32; 16], String> {
    let Some(t) = attr(e, "transform") else {
        return Ok(IDENTITY);
    };
    let v: Vec<f32> = t
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| format!("3MF: bad transform \"{t}\""))?;
    let v: [f32; 12] = v
        .try_into()
        .map_err(|_| "3MF: transform needs 12 numbers".to_string())?;
    Ok([
        v[0], v[1], v[2], 0., v[3], v[4], v[5], 0., v[6], v[7], v[8], 0., v[9], v[10], v[11], 1.,
    ])
}

/// `#RRGGBB` or `#RRGGBBAA` (sRGB) → linear RGBA.
fn color(s: &str) -> Result<[f32; 4], String> {
    let hex = s.trim().trim_start_matches('#');
    let byte = |i: usize| {
        hex.get(i..i + 2)
            .and_then(|h| u8::from_str_radix(h, 16).ok())
            .ok_or_else(|| format!("3MF: bad colour \"{s}\""))
    };
    let a = if hex.len() == 8 { byte(6)? } else { 255 };
    if hex.len() != 6 && hex.len() != 8 {
        return Err(format!("3MF: bad colour \"{s}\""));
    }
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Ok([
        lin(byte(0)?),
        lin(byte(2)?),
        lin(byte(4)?),
        a as f32 / 255.0,
    ])
}

/// Vertex indices, then the linear RGBA of each corner if the triangle has a colour.
type Triangle = ([u32; 3], Option<[[f32; 4]; 3]>);

#[derive(Default)]
struct Object {
    name: String,
    positions: Vec<f32>,
    triangles: Vec<Triangle>,
    /// (object id, transform)
    components: Vec<(u32, [f32; 16])>,
    is_mesh: bool,
}

fn parse_model(xml: &str, file_name: &str) -> Result<Scene, String> {
    let mut r = quick_xml::Reader::from_str(xml);
    let mut unit = 0.001;
    // Property groups: base materials and colour groups both map an index to a colour.
    let mut groups: HashMap<u32, Vec<[f32; 4]>> = HashMap::new();
    let mut group: Option<(u32, Vec<[f32; 4]>)> = None;
    let mut objects: HashMap<u32, Object> = HashMap::new();
    // The open object: id, data, default (pid, pindex).
    let mut object: Option<(u32, Object, Option<(u32, u32)>)> = None;
    let mut items: Vec<(u32, [f32; 16])> = Vec::new();
    loop {
        let ev = r.read_event().map_err(|e| format!("3MF: XML error: {e}"))?;
        let (e, empty) = match &ev {
            Event::Eof => break,
            Event::Start(e) => (e, false),
            Event::Empty(e) => (e, true),
            Event::End(e) => {
                match e.local_name().as_ref() {
                    b"basematerials" | b"colorgroup" => {
                        if let Some((id, g)) = group.take() {
                            groups.insert(id, g);
                        }
                    }
                    b"object" => {
                        if let Some((id, o, _)) = object.take() {
                            objects.insert(id, o);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            _ => continue,
        };
        match e.local_name().as_ref() {
            b"model" => {
                unit = match attr(e, "unit").as_deref().unwrap_or("millimeter") {
                    "micron" => 1e-6,
                    "millimeter" => 1e-3,
                    "centimeter" => 1e-2,
                    "inch" => 0.0254,
                    "foot" => 0.3048,
                    "meter" => 1.0,
                    u => return Err(format!("3MF: unknown unit \"{u}\"")),
                }
            }
            b"basematerials" | b"colorgroup" if !empty => group = Some((need(e, "id")?, vec![])),
            b"base" => {
                if let Some((_, g)) = &mut group {
                    g.push(
                        attr(e, "displaycolor").map_or(Ok([0.8, 0.8, 0.8, 1.0]), |c| color(&c))?,
                    );
                }
            }
            b"color" => {
                if let Some((_, g)) = &mut group {
                    g.push(color(&attr(e, "color").unwrap_or_default())?);
                }
            }
            b"object" => {
                let id = need(e, "id")?;
                let o = Object {
                    name: attr(e, "name").unwrap_or_else(|| format!("object {id}")),
                    ..Default::default()
                };
                let props = num(e, "pid")?.zip(num(e, "pindex")?.or(Some(0)));
                if empty {
                    objects.insert(id, o);
                } else {
                    object = Some((id, o, props));
                }
            }
            b"mesh" => {
                if let Some((_, o, _)) = &mut object {
                    o.is_mesh = true;
                }
            }
            b"vertex" => {
                if let Some((_, o, _)) = &mut object {
                    o.positions
                        .extend([need::<f32>(e, "x")?, need(e, "y")?, need(e, "z")?]);
                }
            }
            b"triangle" => {
                if let Some((_, o, default)) = &mut object {
                    let v = [need(e, "v1")?, need(e, "v2")?, need(e, "v3")?];
                    let n = (o.positions.len() / 3) as u32;
                    if v.iter().any(|&i| i >= n) {
                        return Err("3MF: triangle vertex index out of range".into());
                    }
                    let pid = num(e, "pid")?.or(default.map(|d| d.0));
                    let p1 = num(e, "p1")?.or(default.map(|d| d.1));
                    let corners = match (pid, p1) {
                        (Some(pid), Some(p1)) => {
                            let g = groups
                                .get(&pid)
                                .ok_or("3MF: triangle uses a missing property group")?;
                            let at = |i: u32| {
                                g.get(i as usize)
                                    .copied()
                                    .ok_or("3MF: property index out of range")
                            };
                            let (p2, p3) =
                                (num(e, "p2")?.unwrap_or(p1), num(e, "p3")?.unwrap_or(p1));
                            Some([at(p1)?, at(p2)?, at(p3)?])
                        }
                        _ => None,
                    };
                    o.triangles.push((v, corners));
                }
            }
            b"component" => {
                if let Some((_, o, _)) = &mut object {
                    o.components.push((need(e, "objectid")?, transform(e)?));
                }
            }
            b"item" => items.push((need(e, "objectid")?, transform(e)?)),
            _ => {}
        }
    }

    let mut out = Scene {
        name: file_name.into(),
        unit_meters: unit,
        roots: vec![],
        nodes: vec![],
        meshes: vec![],
        materials: vec![],
        textures: vec![],
    };
    let mut mesh_of: HashMap<u32, u32> = HashMap::new();
    for (id, t) in items {
        let root = place(&mut out, &objects, &mut mesh_of, id, t, 0)?;
        out.roots.push(root);
    }
    Ok(out)
}

/// Adds a node for `id` (and its components) and returns its index. Mesh data is shared.
fn place(
    out: &mut Scene,
    objects: &HashMap<u32, Object>,
    mesh_of: &mut HashMap<u32, u32>,
    id: u32,
    transform: [f32; 16],
    depth: u32,
) -> Result<u32, String> {
    let o = objects
        .get(&id)
        .ok_or_else(|| format!("3MF: missing object {id}"))?;
    if depth > 32 || out.nodes.len() >= MAX_NODES {
        return Err("3MF: components nested too deep or too many".into());
    }
    let meshes = if o.is_mesh {
        let m = match mesh_of.get(&id) {
            Some(&m) => m,
            None => {
                let m = mesh(out, o);
                mesh_of.insert(id, m);
                m
            }
        };
        vec![m]
    } else {
        vec![]
    };
    let index = out.nodes.len() as u32;
    out.nodes.push(Node {
        name: o.name.clone(),
        transform: transform.to_vec(),
        meshes,
        children: vec![],
    });
    for &(child, t) in &o.components {
        let c = place(out, objects, mesh_of, child, t, depth + 1)?;
        out.nodes[index as usize].children.push(c);
    }
    Ok(index)
}

/// One colour for the whole mesh → indexed mesh + material; several → un-indexed with vertex colours.
fn mesh(out: &mut Scene, o: &Object) -> u32 {
    let first = o.triangles.first().and_then(|t| t.1).map(|c| c[0]);
    let uniform = o
        .triangles
        .iter()
        .all(|t| t.1.is_none_or(|c| c.iter().all(|&x| Some(x) == first)));
    let mut m = Mesh {
        name: o.name.clone(),
        positions: vec![],
        normals: vec![],
        colors: vec![],
        uvs: vec![],
        indices: vec![],
        material: None,
    };
    if uniform {
        m.positions = o.positions.clone();
        m.indices = o.triangles.iter().flat_map(|t| t.0).collect();
        if let Some(c) = first {
            out.materials.push(Material {
                name: o.name.clone(),
                base_color: (c[0], c[1], c[2], c[3]),
                base_color_texture: None,
                metallic: 0.0,
                roughness: 1.0,
                metallic_roughness_texture: None,
                normal_texture: None,
                occlusion_texture: None,
                emissive: (0., 0., 0.),
                emissive_texture: None,
                alpha_mode: if c[3] < 1.0 {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                alpha_cutoff: 0.5,
                double_sided: false,
            });
            m.material = Some(out.materials.len() as u32 - 1);
        }
    } else {
        for (v, corners) in &o.triangles {
            for k in 0..3 {
                let i = v[k] as usize * 3;
                m.positions.extend_from_slice(&o.positions[i..i + 3]);
                m.colors
                    .extend(corners.map_or([0.8, 0.8, 0.8, 1.0], |c| c[k]));
            }
        }
    }
    out.meshes.push(m);
    out.meshes.len() as u32 - 1
}

/// shortcut: geometry only (no colours or materials); add a colorgroup when someone needs coloured 3MF out.
fn write_model(scene: &Scene) -> String {
    let mut x = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<model unit=\"millimeter\" xml:lang=\"en-US\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\">\n<resources>\n",
    );
    let placed = placed(scene);
    for (id, (mesh, world)) in placed.iter().enumerate() {
        let _ = writeln!(
            x,
            "<object id=\"{}\" type=\"model\" name=\"{}\"><mesh><vertices>",
            id + 1,
            escape(&mesh.name)
        );
        for p in mesh.positions.as_chunks::<3>().0 {
            let [a, b, c] = apply(world, [p[0], p[1], p[2]]);
            let _ = writeln!(x, "<vertex x=\"{a}\" y=\"{b}\" z=\"{c}\"/>");
        }
        x.push_str("</vertices><triangles>\n");
        let n = (mesh.positions.len() / 3) as u32;
        let idx: Vec<u32> = if mesh.indices.is_empty() {
            (0..n).collect()
        } else {
            mesh.indices.clone()
        };
        for t in idx.as_chunks::<3>().0 {
            let _ = writeln!(
                x,
                "<triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>",
                t[0], t[1], t[2]
            );
        }
        x.push_str("</triangles></mesh></object>\n");
    }
    x.push_str("</resources>\n<build>\n");
    for id in 1..=placed.len() {
        let _ = writeln!(x, "<item objectid=\"{id}\"/>");
    }
    x.push_str("</build>\n</model>\n");
    x
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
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
fn apply(m: &[f32; 16], v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|r| m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r])
}

export!(ThreeMf);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_round_trip_through_linear() {
        let c = color("#FF800040").unwrap();
        assert_eq!(c[0], 1.0);
        assert!((c[1] - 0.2158).abs() < 1e-3);
        assert!((c[3] - 64.0 / 255.0).abs() < 1e-6);
        assert!(color("#12").is_err());
    }

    #[test]
    fn row_vector_transform_to_column_major() {
        let xml = r#"<model><resources><object id="1"><mesh><vertices><vertex x="1" y="0" z="0"/></vertices></mesh></object></resources>
            <build><item objectid="1" transform="1 0 0 0 1 0 0 0 1 5 6 7"/></build></model>"#;
        let s = parse_model(xml, "t").unwrap();
        assert_eq!(
            apply(
                &s.nodes[0].transform.clone().try_into().unwrap(),
                [1., 0., 0.]
            ),
            [6., 6., 7.]
        );
    }
}
