use eframe::wgpu::{self, util::DeviceExt};
use vitrine_scene::Scene;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct FrameUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub model: [[f32; 4]; 4],
    pub eye: [f32; 4],
    pub flags: [f32; 4],
}

struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    part: wgpu::BindGroup,
}

pub(crate) struct Meshes {
    pipeline: wgpu::RenderPipeline,
    pub frame: wgpu::Buffer,
    frame_group: wgpu::BindGroup,
    part_layout: wgpu::BindGroupLayout,
    meshes: Vec<GpuMesh>,
}

impl Meshes {
    pub fn new(device: &wgpu::Device, target: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("mesh.wgsl"));
        let frame = crate::viewport::uniform_buffer::<FrameUniforms>(device, "mesh frame");
        let (frame_layout, frame_group) =
            crate::viewport::uniform_bind_group(device, &frame, "mesh frame");
        let part_layout = crate::viewport::uniform_layout(device, "mesh part");
        let vertex = wgpu::VertexBufferLayout {
            array_stride: 12,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3],
        };
        let pipeline = crate::viewport::pipeline(
            device,
            "mesh",
            &shader,
            &[&frame_layout, &part_layout],
            &[Some(vertex)],
            target,
            true,
            wgpu::CompareFunction::Less,
        );
        Self {
            pipeline,
            frame,
            frame_group,
            part_layout,
            meshes: Vec::new(),
        }
    }

    /// Replaces the GPU copy of the scene. `default_color` is linear RGBA.
    /// Positions are baked into file world space (mm); `ViewportCallback::model` moves the whole scene.
    pub fn upload(&mut self, device: &wgpu::Device, scene: &Scene, default_color: [f32; 4]) {
        self.meshes = scene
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
                let color = p
                    .mesh
                    .material
                    .and_then(|m| scene.materials.get(m as usize))
                    .map_or(default_color, |m| m.base_color);
                let buffer = |label, contents: &[u8], usage| {
                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(label),
                        contents,
                        usage,
                    })
                };
                let color_buf = buffer(
                    "part",
                    bytemuck::cast_slice(&color),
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
                        layout: &self.part_layout,
                        entries: &[wgpu::BindGroupEntry {
                            binding: 0,
                            resource: color_buf.as_entire_binding(),
                        }],
                    }),
                }
            })
            .collect();
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'static>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.frame_group, &[]);
        for m in &self.meshes {
            pass.set_bind_group(1, &m.part, &[]);
            pass.set_vertex_buffer(0, m.vertices.slice(..));
            pass.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..m.index_count, 0, 0..1);
        }
    }
}
