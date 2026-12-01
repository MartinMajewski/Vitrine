//! Format-neutral scene model. Mirrors `wit/format.wit`; the plug-in host converts.

use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlphaMode {
    #[default]
    Opaque,
    Mask,
    Blend,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    pub base_color: [f32; 4],
    pub base_color_texture: Option<u32>,
    pub metallic: f32,
    pub roughness: f32,
    pub metallic_roughness_texture: Option<u32>,
    pub normal_texture: Option<u32>,
    pub occlusion_texture: Option<u32>,
    pub emissive: [f32; 3],
    pub emissive_texture: Option<u32>,
    pub alpha_mode: AlphaMode,
    pub alpha_cutoff: f32,
    pub double_sided: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    pub name: String,
    pub mime_type: String,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub name: String,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub colors: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub material: Option<u32>,
}

impl Mesh {
    pub fn vertex_count(&self) -> usize {
        self.positions.len() / 3
    }

    pub fn triangle_count(&self) -> usize {
        if self.indices.is_empty() {
            self.vertex_count() / 3
        } else {
            self.indices.len() / 3
        }
    }

    /// Triangle corner positions, resolving indices.
    pub fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        let p = |i: usize| Vec3::from_slice(&self.positions[i * 3..i * 3 + 3]);
        (0..self.triangle_count()).map(move |t| {
            let i = |c: usize| {
                if self.indices.is_empty() {
                    t * 3 + c
                } else {
                    self.indices[t * 3 + c] as usize
                }
            };
            [p(i(0)), p(i(1)), p(i(2))]
        })
    }

    /// Checks lengths and index bounds. Plug-ins are untrusted.
    pub fn validate(&self) -> Result<(), String> {
        let n = self.vertex_count();
        let bad = |what: &str| Err(format!("mesh '{}': {what}", self.name));
        if !self.positions.len().is_multiple_of(3) {
            return bad("positions not a multiple of 3");
        }
        for (len, per, what) in [
            (self.normals.len(), 3, "normals"),
            (self.colors.len(), 4, "colors"),
            (self.uvs.len(), 2, "uvs"),
        ] {
            if len != 0 && len != n * per {
                return bad(&format!("{what} length does not match vertex count"));
            }
        }
        if self.indices.is_empty() {
            if !n.is_multiple_of(3) {
                return bad("vertex count not a multiple of 3");
            }
        } else if !self.indices.len().is_multiple_of(3)
            || self.indices.iter().any(|&i| i as usize >= n)
        {
            return bad("indices out of range or not a multiple of 3");
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub name: String,
    pub transform: Mat4,
    pub meshes: Vec<u32>,
    pub children: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub name: String,
    pub unit_meters: f32,
    pub roots: Vec<u32>,
    pub nodes: Vec<Node>,
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
}

/// A mesh placed in the world, in millimetres.
pub struct Placed<'a> {
    pub mesh: &'a Mesh,
    pub world: Mat4,
    /// Which placement this is: (node index, mesh index). A mesh used by several nodes has one
    /// key per node.
    pub key: PartKey,
}

/// A part as placed in the scene: (node index, mesh index).
pub type PartKey = (u32, u32);

impl Scene {
    /// Checks every reference so the rest of the app can index without bounds worries.
    pub fn validate(&self) -> Result<(), String> {
        if !(self.unit_meters.is_finite() && self.unit_meters > 0.0) {
            return Err("unit must be a positive number".into());
        }
        let (nn, nm, nmat, ntex) = (
            self.nodes.len(),
            self.meshes.len(),
            self.materials.len(),
            self.textures.len(),
        );
        let out = |i: u32, n: usize| i as usize >= n;
        if self.roots.iter().any(|&r| out(r, nn)) {
            return Err("root index out of range".into());
        }
        for node in &self.nodes {
            if node.meshes.iter().any(|&m| out(m, nm)) || node.children.iter().any(|&c| out(c, nn))
            {
                return Err(format!(
                    "node '{}' references a missing mesh or child",
                    node.name
                ));
            }
        }
        for mesh in &self.meshes {
            mesh.validate()?;
            if mesh.material.is_some_and(|m| out(m, nmat)) {
                return Err(format!(
                    "mesh '{}' references a missing material",
                    mesh.name
                ));
            }
        }
        for m in &self.materials {
            let refs = [
                m.base_color_texture,
                m.metallic_roughness_texture,
                m.normal_texture,
                m.occlusion_texture,
                m.emissive_texture,
            ];
            if refs.into_iter().flatten().any(|t| out(t, ntex)) {
                return Err(format!(
                    "material '{}' references a missing texture",
                    m.name
                ));
            }
        }
        Ok(())
    }

    /// Every mesh with its world transform (scaled to millimetres). Cycles in the node graph are cut.
    pub fn placed(&self) -> Vec<Placed<'_>> {
        let mm = Mat4::from_scale(Vec3::splat(self.unit_meters * 1000.0));
        let mut out = Vec::new();
        let mut visited = vec![false; self.nodes.len()];
        let mut stack: Vec<(u32, Mat4)> = self.roots.iter().map(|&r| (r, mm)).collect();
        while let Some((i, parent)) = stack.pop() {
            let Some(seen) = visited.get_mut(i as usize) else {
                continue;
            };
            if std::mem::replace(seen, true) {
                continue;
            }
            let node = &self.nodes[i as usize];
            let world = parent * node.transform;
            out.extend(
                node.meshes
                    .iter()
                    .filter_map(|&m| Some((m, self.meshes.get(m as usize)?)))
                    .map(|(m, mesh)| Placed {
                        mesh,
                        world,
                        key: (i, m),
                    }),
            );
            stack.extend(node.children.iter().map(|&c| (c, world)));
        }
        out
    }

    /// Turns the whole model so its own `up` axis points along +Z (rotates every root node).
    pub fn reorient(&mut self, up: Vec3) {
        let turn = Mat4::from_quat(glam::Quat::from_rotation_arc(up.normalize(), Vec3::Z));
        for &r in &self.roots {
            if let Some(node) = self.nodes.get_mut(r as usize) {
                node.transform = turn * node.transform;
            }
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.placed().iter().map(|p| p.mesh.triangle_count()).sum()
    }

    /// World-space bounds in millimetres, or None when empty.
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let mut b: Option<(Vec3, Vec3)> = None;
        for p in self.placed() {
            for v in p.mesh.positions.as_chunks::<3>().0 {
                let w = p.world.transform_point3(Vec3::from_slice(v));
                b = Some(b.map_or((w, w), |(lo, hi)| (lo.min(w), hi.max(w))));
            }
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri_scene(unit_meters: f32) -> Scene {
        Scene {
            name: "t".into(),
            unit_meters,
            roots: vec![0],
            nodes: vec![Node {
                name: "root".into(),
                transform: Mat4::IDENTITY,
                meshes: vec![0],
                children: vec![],
            }],
            meshes: vec![Mesh {
                positions: vec![0., 0., 0., 1., 0., 0., 0., 1., 0.],
                ..Default::default()
            }],
            materials: vec![],
            textures: vec![],
        }
    }

    #[test]
    fn bounds_in_millimetres() {
        let s = tri_scene(1.0); // metres
        assert_eq!(s.bounds(), Some((Vec3::ZERO, Vec3::new(1000., 1000., 0.))));
        assert_eq!(s.triangle_count(), 1);
    }

    #[test]
    fn rejects_bad_references() {
        let mut s = tri_scene(0.001);
        assert!(s.validate().is_ok());
        s.meshes[0].indices = vec![0, 1, 7];
        assert!(s.validate().is_err());
        let mut s = tri_scene(0.001);
        s.roots = vec![3];
        assert!(s.validate().is_err());
        let mut s = tri_scene(0.0);
        s.unit_meters = f32::NAN;
        assert!(s.validate().is_err());
    }

    #[test]
    fn reorient_stands_the_model_up() {
        let mut s = tri_scene(0.001);
        // The triangle's corner (0, 1, 0) mm lies on the file's +Y.
        s.reorient(Vec3::Y);
        let p = s.placed()[0].world.transform_point3(Vec3::Y);
        assert!(p.abs_diff_eq(Vec3::Z, 1e-5), "+Y now points up: {p}");
        assert_eq!(s.triangle_count(), 1);
        assert!(s.validate().is_ok());
        let mut down = tri_scene(0.001);
        down.reorient(-Vec3::Z);
        assert!(
            down.placed()[0]
                .world
                .transform_point3(-Vec3::Z)
                .abs_diff_eq(Vec3::Z, 1e-5),
            "−Z flips over"
        );
    }

    #[test]
    fn node_cycles_do_not_hang() {
        let mut s = tri_scene(0.001);
        s.nodes[0].children = vec![0];
        assert_eq!(s.placed().len(), 1);
    }
}
