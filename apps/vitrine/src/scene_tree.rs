//! Scene tree (nodes → parts → material → shader and texture leaves) and the floating preview
//! card (owner's pick "B", 2026-11-30): texture maps with channel toggles, materials on a sphere.
//! Node and part rows carry eye and ghost toggles (009, owner's pick "C").

use eframe::egui::{self, Color32, ColorImage, RichText, TextureHandle, TextureOptions};
use std::collections::HashMap;
use vitrine_render::PartStates;
use vitrine_scene::{Material, PartKey, Scene};
use vitrine_theme::{color, icons};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Item {
    Node(u32),
    /// A placed part: (node, mesh).
    Mesh(u32, u32),
    Material(u32),
    Shader(u32),
    Texture(u32, &'static str),
}

const SLOTS: [&str; 5] = [
    "base colour",
    "metallic-roughness",
    "normal",
    "occlusion",
    "emissive",
];
const PREVIEW: usize = 200;

/// A change of the model's up axis (015). `Up` names one of the file's own axes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Orient {
    Up(glam::Vec3),
    Reset,
}

/// The Up Axis submenu and Reset Orientation, for the tree's root rows and the viewport.
pub fn orient_menu(ui: &mut egui::Ui) -> Option<Orient> {
    let mut picked = None;
    ui.menu_button("Up Axis", |ui| {
        for (label, up) in [
            ("+X", glam::Vec3::X),
            ("−X", -glam::Vec3::X),
            ("+Y", glam::Vec3::Y),
            ("−Y", -glam::Vec3::Y),
            ("+Z", glam::Vec3::Z),
            ("−Z", -glam::Vec3::Z),
        ] {
            if ui.button(label).clicked() {
                picked = Some(Orient::Up(up));
                ui.close();
            }
        }
    });
    if ui.button("Reset Orientation").clicked() {
        picked = Some(Orient::Reset);
        ui.close();
    }
    picked
}

/// Every part placed by a node and the nodes below it.
fn node_parts(scene: &Scene, index: u32, depth: usize) -> Vec<PartKey> {
    let Some(node) = scene
        .nodes
        .get(index as usize)
        .filter(|_| depth < MAX_DEPTH)
    else {
        return Vec::new();
    };
    let mut keys: Vec<PartKey> = node.meshes.iter().map(|&m| (index, m)).collect();
    for &c in &node.children {
        keys.extend(node_parts(scene, c, depth + 1));
    }
    keys
}

/// RGBA8 pixels and width × height.
type Decoded = (Vec<u8>, [usize; 2]);
/// Nodes deeper than this are not shown (and break cycles).
const MAX_DEPTH: usize = 64;

fn slot_texture(m: &Material, slot: &str) -> Option<u32> {
    match slot {
        "base colour" => m.base_color_texture,
        "metallic-roughness" => m.metallic_roughness_texture,
        "normal" => m.normal_texture,
        "occlusion" => m.occlusion_texture,
        _ => m.emissive_texture,
    }
}

#[derive(Default)]
pub struct SceneTree {
    selected: Option<Item>,
    /// Hidden, ghosted and selected parts; the renderer and picking read it.
    pub parts: PartStates,
    /// Up Axis or Reset Orientation picked on a root row; the app applies it.
    pub orient_request: Option<Orient>,
    /// RGBA8 decoded textures, by texture index; None when decoding failed.
    decoded: HashMap<u32, Option<Decoded>>,
    shown: Option<(Item, [bool; 4], TextureHandle)>,
    channels: [bool; 4],
}

impl SceneTree {
    pub fn new() -> Self {
        Self {
            channels: [true; 4],
            ..Default::default()
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, scene: &Scene) {
        egui::ScrollArea::vertical()
            .max_height(360.0)
            .show(ui, |ui| {
                for &root in &scene.roots {
                    self.node(ui, scene, root, 0);
                }
            });
    }

    fn leaf(&mut self, ui: &mut egui::Ui, item: Item, label: String) -> egui::Response {
        let r = ui.selectable_label(self.selected == Some(item), label);
        if r.clicked() {
            self.select(item);
        }
        r
    }

    fn select(&mut self, item: Item) {
        self.selected = Some(item);
        self.parts.selected = match item {
            Item::Mesh(node, mesh) => Some((node, mesh)),
            _ => None,
        };
    }

    /// The part picked in the viewport, or None for a click on empty space.
    pub fn pick(&mut self, key: Option<PartKey>) {
        match key {
            Some((node, mesh)) => self.select(Item::Mesh(node, mesh)),
            None => {
                self.selected = None;
                self.parts.selected = None;
            }
        }
    }

    /// Eye and ghost toggles acting on every part in `keys`.
    fn toggles(&mut self, ui: &mut egui::Ui, keys: &[PartKey]) {
        if keys.is_empty() {
            return;
        }
        let on = |c| color(if c { "core.line" } else { "ramp.graphite.500" });
        let shown = keys.iter().all(|k| !self.parts.hidden.contains(k));
        let ghosted = keys.iter().all(|k| self.parts.ghosted.contains(k));
        let button = |ui: &mut egui::Ui, glyph: &str, active: bool, tip: &str| {
            ui.add(
                egui::Button::new(RichText::new(glyph).size(15.0).color(on(active))).frame(false),
            )
            .on_hover_text(tip)
            .clicked()
        };
        if button(
            ui,
            if shown { icons::EYE } else { icons::EYE_SLASH },
            shown,
            if shown { "Hide" } else { "Show" },
        ) {
            for k in keys {
                if shown {
                    self.parts.hidden.insert(*k);
                } else {
                    self.parts.hidden.remove(k);
                }
            }
        }
        if button(
            ui,
            icons::GHOST,
            ghosted,
            if ghosted { "Solid" } else { "Ghost" },
        ) {
            for k in keys {
                if ghosted {
                    self.parts.ghosted.remove(k);
                } else {
                    self.parts.ghosted.insert(*k);
                }
            }
        }
    }

    fn node(&mut self, ui: &mut egui::Ui, scene: &Scene, index: u32, depth: usize) {
        let Some(node) = scene
            .nodes
            .get(index as usize)
            .filter(|_| depth < MAX_DEPTH)
        else {
            return;
        };
        let name = if node.name.is_empty() {
            format!("Node {index}")
        } else {
            node.name.clone()
        };
        let id = ui.make_persistent_id(("node", index, depth));
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, depth < 2)
            .show_header(ui, |ui| {
                let row = self.leaf(ui, Item::Node(index), name.clone());
                if depth == 0 {
                    row.context_menu(|ui| {
                        if let Some(o) = orient_menu(ui) {
                            self.orient_request = Some(o);
                        }
                    });
                }
                self.toggles(ui, &node_parts(scene, index, depth));
            })
            .body(|ui| {
                for &m in &node.meshes {
                    self.mesh(ui, scene, index, m);
                }
                for &c in &node.children {
                    self.node(ui, scene, c, depth + 1);
                }
            });
    }

    fn mesh(&mut self, ui: &mut egui::Ui, scene: &Scene, node: u32, index: u32) {
        let Some(mesh) = scene.meshes.get(index as usize) else {
            return;
        };
        let name = if mesh.name.is_empty() {
            format!("Part {index}")
        } else {
            mesh.name.clone()
        };
        let key = [(node, index)];
        let Some(mi) = mesh.material else {
            ui.horizontal(|ui| {
                self.leaf(ui, Item::Mesh(node, index), name.clone());
                self.toggles(ui, &key);
            });
            return;
        };
        let id = ui.make_persistent_id(("mesh", node, index));
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false)
            .show_header(ui, |ui| {
                self.leaf(ui, Item::Mesh(node, index), name.clone());
                self.toggles(ui, &key);
            })
            .body(|ui| {
                let Some(mat) = scene.materials.get(mi as usize) else {
                    return;
                };
                let mname = if mat.name.is_empty() {
                    format!("Material {mi}")
                } else {
                    mat.name.clone()
                };
                let id = ui.make_persistent_id(("material", index, mi));
                egui::collapsing_header::CollapsingState::load_with_default_open(
                    ui.ctx(),
                    id,
                    true,
                )
                .show_header(ui, |ui| {
                    self.leaf(ui, Item::Material(mi), format!("Material: {mname}"))
                })
                .body(|ui| {
                    self.leaf(ui, Item::Shader(mi), "Shader".into());
                    for slot in SLOTS {
                        if let Some(t) = slot_texture(mat, slot) {
                            self.leaf(ui, Item::Texture(t, slot), format!("Texture: {slot}"));
                        }
                    }
                });
            });
    }

    /// The floating preview card for the selected item.
    pub fn preview(&mut self, ctx: &egui::Context, scene: &Scene) {
        let Some(item) = self.selected else { return };
        let mut open = true;
        let title = RichText::new("PREVIEW")
            .size(11.0)
            .color(color("core.line"))
            .extra_letter_spacing(1.5);
        egui::Window::new(title)
            .open(&mut open)
            .default_pos([300.0, 12.0])
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_max_width(PREVIEW as f32);
                let muted = |t: String| RichText::new(t).color(color("core.muted"));
                match item {
                    Item::Node(i) => {
                        let n = &scene.nodes[i as usize];
                        let (s, r, t) = n.transform.to_scale_rotation_translation();
                        ui.label(RichText::new(&n.name).strong());
                        ui.label(muted(format!(
                            "{} parts · {} children",
                            n.meshes.len(),
                            n.children.len()
                        )));
                        ui.label(muted(format!("move {:.1} {:.1} {:.1}", t.x, t.y, t.z)));
                        ui.label(muted(format!("scale {:.3} {:.3} {:.3}", s.x, s.y, s.z)));
                        let (ax, angle) = r.to_axis_angle();
                        ui.label(muted(format!(
                            "turn {:.1}° about {:.2} {:.2} {:.2}",
                            angle.to_degrees(),
                            ax.x,
                            ax.y,
                            ax.z
                        )));
                    }
                    Item::Mesh(_, i) => {
                        let m = &scene.meshes[i as usize];
                        ui.label(
                            RichText::new(if m.name.is_empty() {
                                format!("Part {i}")
                            } else {
                                m.name.clone()
                            })
                            .strong(),
                        );
                        ui.label(muted(format!(
                            "{} vertices · {} triangles",
                            m.vertex_count(),
                            m.triangle_count()
                        )));
                        let has = |v: &Vec<f32>| if v.is_empty() { "–" } else { "✓" };
                        ui.label(muted(format!(
                            "normals {} · UVs {} · colours {}",
                            has(&m.normals),
                            has(&m.uvs),
                            has(&m.colors)
                        )));
                    }
                    Item::Shader(i) => {
                        let m = &scene.materials[i as usize];
                        ui.label(RichText::new("Vitrine PBR").strong());
                        ui.label(muted("Metallic-roughness, glTF 2.0 model.".into()));
                        ui.label(muted(format!(
                            "alpha {:?} · {}",
                            m.alpha_mode,
                            if m.double_sided {
                                "double-sided"
                            } else {
                                "single-sided"
                            }
                        )));
                        ui.label(muted(
                            "Full shading arrives with lighting (007) and materials (008).".into(),
                        ));
                    }
                    Item::Material(i) => {
                        let m = scene.materials[i as usize].clone();
                        let base = m
                            .base_color_texture
                            .and_then(|t| self.decode(scene, t).cloned());
                        let image =
                            sphere(&m, base.as_ref().map(|(p, s)| (p.as_slice(), *s)), PREVIEW);
                        self.show(ui, item, image);
                        ui.label(RichText::new(&m.name).strong());
                        let [r, g, b, a] = m.base_color;
                        ui.label(muted(format!("base {r:.2} {g:.2} {b:.2} {a:.2}")));
                        ui.label(muted(format!(
                            "metallic {:.2} · roughness {:.2}",
                            m.metallic, m.roughness
                        )));
                    }
                    Item::Texture(t, slot) => {
                        let Some((pixels, size)) = self.decode(scene, t).cloned() else {
                            ui.label(
                                RichText::new("Can't decode this image.")
                                    .color(color("semantic.danger")),
                            );
                            return;
                        };
                        let image = masked(&pixels, size, self.channels);
                        self.show(ui, item, image);
                        ui.horizontal(|ui| {
                            for (i, name) in ["R", "G", "B", "A"].iter().enumerate() {
                                ui.toggle_value(&mut self.channels[i], *name);
                            }
                        });
                        let tex = &scene.textures[t as usize];
                        ui.label(muted(format!(
                            "{slot} · {}×{} · {}",
                            size[0], size[1], tex.mime_type
                        )));
                    }
                }
            });
        if !open {
            self.selected = None;
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, item: Item, image: ColorImage) {
        let stale = self
            .shown
            .as_ref()
            .is_none_or(|(i, c, _)| *i != item || *c != self.channels);
        if stale {
            let handle = ui
                .ctx()
                .load_texture("preview", image, TextureOptions::LINEAR);
            self.shown = Some((item, self.channels, handle));
        }
        let (_, _, handle) = self.shown.as_ref().expect("set above");
        let size = handle.size_vec2();
        let scale = PREVIEW as f32 / size.x.max(size.y).max(1.0); // fit the card width
        ui.add(egui::Image::new((handle.id(), size * scale)).corner_radius(4));
    }

    fn decode(&mut self, scene: &Scene, t: u32) -> Option<&Decoded> {
        self.decoded
            .entry(t)
            .or_insert_with(|| {
                let tex = scene.textures.get(t as usize)?;
                // Untrusted bytes: image's default limits cap the allocation.
                let img = image::load_from_memory(&tex.data).ok()?.to_rgba8();
                let size = [img.width() as usize, img.height() as usize];
                Some((img.into_raw(), size))
            })
            .as_ref()
    }
}

/// Shows only the enabled channels; a single channel is shown as grey.
fn masked(rgba: &[u8], size: [usize; 2], on: [bool; 4]) -> ColorImage {
    let single = (on[..3].iter().filter(|&&c| c).count() == 1 && !on[3])
        .then(|| on.iter().position(|&c| c).unwrap_or(0));
    let only_alpha = on == [false, false, false, true];
    let pixels = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| match (single, only_alpha) {
            (_, true) => Color32::from_gray(p[3]),
            (Some(c), _) => Color32::from_gray(p[c]),
            _ => {
                let ch = |i: usize| if on[i] { p[i] } else { 0 };
                Color32::from_rgba_unmultiplied(ch(0), ch(1), ch(2), if on[3] { p[3] } else { 255 })
            }
        })
        .collect();
    ColorImage {
        size,
        pixels,
        source_size: egui::vec2(size[0] as f32, size[1] as f32),
    }
}

fn to_srgb(x: f32) -> u8 {
    let x = x.clamp(0.0, 1.0);
    let s = if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round() as u8
}

fn from_srgb(x: u8) -> f32 {
    let x = x as f32 / 255.0;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

/// A material shaded on a sphere on the CPU: Lambert + normalised Blinn-Phong, one key light.
/// shortcut: approximation of the real PBR shader; switch to an offscreen GPU render with 008.
pub fn sphere(m: &Material, base_tex: Option<(&[u8], [usize; 2])>, size: usize) -> ColorImage {
    let light = glam::Vec3::new(-0.45, 0.6, 0.66).normalize();
    let view = glam::Vec3::Z;
    let half = (light + view).normalize();
    let shininess = (2.0 / m.roughness.clamp(0.05, 1.0).powi(4) - 2.0).max(1.0);
    let pixels = (0..size * size)
        .map(|i| {
            let x = (i % size) as f32 / size as f32 * 2.0 - 1.0;
            let y = 1.0 - (i / size) as f32 / size as f32 * 2.0;
            let r2 = x * x + y * y;
            if r2 > 1.0 {
                return Color32::TRANSPARENT;
            }
            let n = glam::Vec3::new(x, y, (1.0 - r2).sqrt());
            let mut base = glam::Vec3::from_slice(&m.base_color[..3]);
            if let Some((px, [w, h])) = base_tex {
                let u = n.x.atan2(n.z) / std::f32::consts::TAU + 0.5;
                let v = n.y.clamp(-1.0, 1.0).acos() / std::f32::consts::PI;
                let (tx, ty) = (
                    ((u * w as f32) as usize).min(w - 1),
                    ((v * h as f32) as usize).min(h - 1),
                );
                let p = &px[(ty * w + tx) * 4..][..3];
                base *= glam::Vec3::new(from_srgb(p[0]), from_srgb(p[1]), from_srgb(p[2]));
            }
            let f0 = glam::Vec3::splat(0.04).lerp(base, m.metallic);
            let diffuse = base * (1.0 - m.metallic) * n.dot(light).max(0.0);
            let spec = f0 * n.dot(half).max(0.0).powf(shininess) * (shininess + 8.0) / 8.0
                * n.dot(light).max(0.0);
            let c = diffuse + spec + base * 0.06 + glam::Vec3::from(m.emissive);
            let edge = ((1.0 - r2.sqrt()) * size as f32 * 0.5).clamp(0.0, 1.0); // anti-aliased rim
            Color32::from_rgba_unmultiplied(
                to_srgb(c.x),
                to_srgb(c.y),
                to_srgb(c.z),
                (edge * 255.0) as u8,
            )
        })
        .collect();
    ColorImage {
        size: [size, size],
        pixels,
        source_size: egui::vec2(size as f32, size as f32),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vitrine_scene::AlphaMode;

    fn material(color: [f32; 4], metallic: f32) -> Material {
        Material {
            name: "m".into(),
            base_color: color,
            base_color_texture: None,
            metallic,
            roughness: 0.4,
            metallic_roughness_texture: None,
            normal_texture: None,
            occlusion_texture: None,
            emissive: [0.0; 3],
            emissive_texture: None,
            alpha_mode: AlphaMode::Opaque,
            alpha_cutoff: 0.5,
            double_sided: false,
        }
    }

    #[test]
    fn sphere_is_round_and_coloured() {
        let img = sphere(&material([0.8, 0.1, 0.1, 1.0], 0.0), None, 64);
        assert_eq!(
            img.pixels[0],
            Color32::TRANSPARENT,
            "corner outside the sphere"
        );
        let c = img.pixels[32 * 64 + 32];
        assert!(
            c.r() > c.g() && c.r() > c.b(),
            "red material looks red: {c:?}"
        );
    }

    #[test]
    fn channel_mask() {
        let px = [10, 20, 30, 40];
        assert_eq!(
            masked(&px, [1, 1], [true, true, true, true]).pixels[0],
            Color32::from_rgba_unmultiplied(10, 20, 30, 40)
        );
        assert_eq!(
            masked(&px, [1, 1], [false, true, false, false]).pixels[0],
            Color32::from_gray(20)
        );
        assert_eq!(
            masked(&px, [1, 1], [false, false, false, true]).pixels[0],
            Color32::from_gray(40)
        );
        assert_eq!(
            masked(&px, [1, 1], [true, false, true, false]).pixels[0],
            Color32::from_rgb(10, 0, 30)
        );
    }
}
