use crate::OrbitCamera;
use eframe::egui_wgpu::{self, wgpu};
use glam::Mat4;

/// Grid colours as sRGB RGBA in 0..1, from design tokens.
#[derive(Clone, Copy)]
pub struct GridColors {
    pub bg: [f32; 4],
    pub minor: [f32; 4],
    pub major: [f32; 4],
    pub axis_x: [f32; 4],
    pub axis_y: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    inv_view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    colors: [[f32; 4]; 5],
}

/// GPU resources, stored once in egui-wgpu's callback resources.
/// shortcut: one uniform buffer, so only one viewport per window; give each viewport its own when split views arrive.
pub struct GridPipeline {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    srgb_target: bool,
}

impl GridPipeline {
    pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("grid.wgsl"));
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("grid uniforms"),
            size: size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("grid"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("grid"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("grid"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("grid"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(target_format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            uniforms,
            bind_group,
            srgb_target: target_format.is_srgb(),
        }
    }
}

/// One frame's viewport draw, handed to egui as a paint callback.
pub struct ViewportCallback {
    pub camera: OrbitCamera,
    pub aspect: f32,
    pub colors: GridColors,
}

fn to_linear(c: [f32; 4]) -> [f32; 4] {
    let f = |x: f32| {
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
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
        let grid: &GridPipeline = resources.get().expect("GridPipeline registered at startup");
        let c = self.colors;
        let mut colors = [c.bg, c.minor, c.major, c.axis_x, c.axis_y];
        if grid.srgb_target {
            colors = colors.map(to_linear);
        }
        let view_proj = self.camera.proj(self.aspect) * self.camera.view();
        let u = Uniforms {
            inv_view_proj: Mat4::inverse(&view_proj).to_cols_array_2d(),
            eye: self.camera.eye().extend(1.0).to_array(),
            colors,
        };
        queue.write_buffer(&grid.uniforms, 0, bytemuck::bytes_of(&u));
        Vec::new()
    }

    fn paint(
        &self,
        _info: eframe::egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let grid: &GridPipeline = resources.get().expect("GridPipeline registered at startup");
        pass.set_pipeline(&grid.pipeline);
        pass.set_bind_group(0, &grid.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}
