use crate::grid::{Grid, GridUniforms};
use crate::mesh::{FrameUniforms, Meshes};
use crate::{DEPTH_FORMAT, srgb_to_linear};
use eframe::egui_wgpu::{self, RenderState, wgpu};
use glam::{Mat4, Vec3};
use vitrine_scene::Scene;

/// Viewport colours as sRGB RGBA in 0..1, from design tokens.
#[derive(Clone, Copy)]
pub struct Colors {
    pub bg: [f32; 4],
    pub grid_minor: [f32; 4],
    pub grid_major: [f32; 4],
    pub axis_x: [f32; 4],
    pub axis_y: [f32; 4],
    pub model: [f32; 4],
}

/// GPU resources, stored once in egui-wgpu's callback resources.
/// shortcut: one set of uniform buffers, so one viewport per window; give each its own for split views.
pub struct ViewportRenderer {
    grid: Grid,
    meshes: Meshes,
    srgb_target: bool,
}

impl ViewportRenderer {
    /// Creates the renderer and registers it with egui-wgpu.
    pub fn install(rs: &RenderState) {
        let renderer = Self {
            grid: Grid::new(&rs.device, rs.target_format),
            meshes: Meshes::new(&rs.device, rs.target_format),
            srgb_target: rs.target_format.is_srgb(),
        };
        rs.renderer.write().callback_resources.insert(renderer);
    }

    /// Uploads a scene for drawing, replacing the previous one. `model_color` is sRGB.
    pub fn set_scene(rs: &RenderState, scene: &Scene, model_color: [f32; 4]) {
        let mut renderer = rs.renderer.write();
        let me: &mut Self = renderer
            .callback_resources
            .get_mut()
            .expect("ViewportRenderer installed");
        me.meshes
            .upload(&rs.device, scene, srgb_to_linear(model_color));
    }
}

/// One frame's viewport draw, handed to egui as a paint callback.
pub struct ViewportCallback {
    pub view: Mat4,
    pub proj: Mat4,
    pub eye: Vec3,
    /// Moves the whole scene (e.g. the model falling onto the ground).
    pub model: Mat4,
    pub colors: Colors,
}

impl egui_wgpu::CallbackTrait for ViewportCallback {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let r: &ViewportRenderer = resources.get().expect("ViewportRenderer installed");
        let c = self.colors;
        let mut colors = [c.bg, c.grid_minor, c.grid_major, c.axis_x, c.axis_y];
        if r.srgb_target {
            colors = colors.map(srgb_to_linear);
        }
        let view_proj = self.proj * self.view;
        let eye = self.eye.extend(1.0).to_array();
        let grid = GridUniforms {
            view_proj: view_proj.to_cols_array_2d(),
            inv_view_proj: view_proj.inverse().to_cols_array_2d(),
            eye,
            colors,
        };
        queue.write_buffer(&r.grid.uniforms, 0, bytemuck::bytes_of(&grid));
        let frame = FrameUniforms {
            view_proj: view_proj.to_cols_array_2d(),
            model: self.model.to_cols_array_2d(),
            eye,
            flags: [if r.srgb_target { 0.0 } else { 1.0 }, 0.0, 0.0, 0.0],
        };
        queue.write_buffer(&r.meshes.frame, 0, bytemuck::bytes_of(&frame));
        Vec::new()
    }

    fn paint(
        &self,
        _info: eframe::egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let r: &ViewportRenderer = resources.get().expect("ViewportRenderer installed");
        r.grid.draw(pass);
        r.meshes.draw(pass);
    }
}

pub(crate) fn uniform_buffer<T>(device: &wgpu::Device, label: &str) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size_of::<T>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(crate) fn uniform_layout(device: &wgpu::Device, label: &str) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    })
}

pub(crate) fn uniform_bind_group(
    device: &wgpu::Device,
    buffer: &wgpu::Buffer,
    label: &str,
) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
    let layout = uniform_layout(device, label);
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout: &layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    (layout, group)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pipeline(
    device: &wgpu::Device,
    label: &str,
    shader: &wgpu::ShaderModule,
    layouts: &[&wgpu::BindGroupLayout],
    buffers: &[Option<wgpu::VertexBufferLayout>],
    target: wgpu::TextureFormat,
    depth_write: bool,
    depth_compare: wgpu::CompareFunction,
) -> wgpu::RenderPipeline {
    let layouts: Vec<_> = layouts.iter().map(|l| Some(*l)).collect();
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &layouts,
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers,
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(target.into())],
        }),
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(depth_write),
            depth_compare: Some(depth_compare),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}
