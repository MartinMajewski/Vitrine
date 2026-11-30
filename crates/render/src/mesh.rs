use eframe::wgpu::{self, util::DeviceExt};
use vitrine_scene::Scene;

struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    part: wgpu::BindGroup,
}

/// The scene's meshes on the GPU, positions in file world space (mm).
#[derive(Default)]
pub(crate) struct Meshes {
    meshes: Vec<GpuMesh>,
}

pub(crate) const VERTEX_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: 12,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &wgpu::vertex_attr_array![0 => Float32x3],
};

impl Meshes {
    /// `default_color` is linear RGBA for parts without a material.
    pub fn upload(
        device: &wgpu::Device,
        part_layout: &wgpu::BindGroupLayout,
        scene: &Scene,
        default_color: [f32; 4],
    ) -> Self {
        let meshes = scene
            .placed()
            .into_iter()
            .filter(|p| p.mesh.triangle_count() > 0)
            .map(|p| {
                let world: Vec<f32> = p
                    .mesh
                    .positions
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .flat_map(|v| {
                        p.world
                            .transform_point3(glam::Vec3::from_slice(v))
                            .to_array()
                    })
                    .collect();
                let indices: Vec<u32> = if p.mesh.indices.is_empty() {
                    (0..p.mesh.vertex_count() as u32).collect()
                } else {
                    p.mesh.indices.clone()
                };
                let material = p
                    .mesh
                    .material
                    .and_then(|m| scene.materials.get(m as usize));
                let color = material.map_or(default_color, |m| m.base_color);
                let (metallic, roughness) =
                    material.map_or((0.0, 0.55), |m| (m.metallic, m.roughness));
                let part = [
                    color[0], color[1], color[2], color[3], metallic, roughness, 0.0, 0.0,
                ];
                let buffer = |label, contents: &[u8], usage| {
                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(label),
                        contents,
                        usage,
                    })
                };
                let part_buf = buffer(
                    "part",
                    bytemuck::cast_slice(&part),
                    wgpu::BufferUsages::UNIFORM,
                );
                GpuMesh {
                    vertices: buffer(
                        "vertices",
                        bytemuck::cast_slice(&world),
                        wgpu::BufferUsages::VERTEX,
                    ),
                    indices: buffer(
                        "indices",
                        bytemuck::cast_slice(&indices),
                        wgpu::BufferUsages::INDEX,
                    ),
                    index_count: indices.len() as u32,
                    part: device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("part"),
                        layout: part_layout,
                        entries: &[wgpu::BindGroupEntry {
                            binding: 0,
                            resource: part_buf.as_entire_binding(),
                        }],
                    }),
                }
            })
            .collect();
        Self { meshes }
    }

    pub fn is_empty(&self) -> bool {
        self.meshes.is_empty()
    }

    /// Draws every mesh; `part_group` is the bind group slot of the part uniform, if the pipeline uses it.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, part_group: Option<u32>) {
        for m in &self.meshes {
            if let Some(g) = part_group {
                pass.set_bind_group(g, &m.part, &[]);
            }
            pass.set_vertex_buffer(0, m.vertices.slice(..));
            pass.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..m.index_count, 0, 0..1);
        }
    }
}
