//! The viewport: shadow map → lit HDR scene (ground/sky + meshes, colour + view normals + depth)
//! → SSAO → composite (AO, exposure, PBR Neutral tone mapping) into egui's target.

use crate::lighting::{Lighting, Shadows, light_view_proj};
use crate::mesh::{Meshes, VERTEX_LAYOUT};
use crate::{DEPTH_FORMAT, srgb_to_linear};
use eframe::egui_wgpu::{self, RenderState, wgpu};
use glam::{Mat4, Vec3};
use std::borrow::Cow;
use vitrine_scene::Scene;

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const AO: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
const SHADOW_SIZE: u32 = 2048;

/// Viewport colours as sRGB RGBA in 0..1, from design tokens.
#[derive(Clone, Copy)]
pub struct Colors {
    pub bg: [f32; 4],
    pub grid_minor: [f32; 4],
    pub grid_major: [f32; 4],
    pub axis_x: [f32; 4],
    pub axis_y: [f32; 4],
    pub model: [f32; 4],
    pub ground: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct FrameUniforms {
    matrices: [[[f32; 4]; 4]; 7],
    vectors: [[f32; 4]; 19],
}

struct Targets {
    size: [u32; 2],
    color: wgpu::TextureView,
    normal: wgpu::TextureView,
    depth: wgpu::TextureView,
    ao: wgpu::TextureView,
    ssao_group: wgpu::BindGroup,
    composite_group: wgpu::BindGroup,
}

/// GPU resources, stored once in egui-wgpu's callback resources.
/// shortcut: one set of targets and uniforms, so one viewport per window; give each its own for split views.
pub struct ViewportRenderer {
    frame: wgpu::Buffer,
    frame_group: wgpu::BindGroup,
    shadow_view: wgpu::TextureView,
    lit_group: wgpu::BindGroup,
    part_layout: wgpu::BindGroupLayout,
    ssao_layout: wgpu::BindGroupLayout,
    composite_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    shadow_pipe: wgpu::RenderPipeline,
    ground_pipe: wgpu::RenderPipeline,
    mesh_pipe: wgpu::RenderPipeline,
    ssao_pipe: wgpu::RenderPipeline,
    composite_pipe: wgpu::RenderPipeline,
    targets: Option<Targets>,
    meshes: Meshes,
    srgb_target: bool,
}

fn layout_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    }
}

fn texture(sample_type: wgpu::TextureSampleType) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type,
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

const UNIFORM: wgpu::BindingType = wgpu::BindingType::Buffer {
    ty: wgpu::BufferBindingType::Uniform,
    has_dynamic_offset: false,
    min_binding_size: None,
};

fn target(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

struct PipelineDesc<'a> {
    label: &'a str,
    module: &'a wgpu::ShaderModule,
    vs: &'a str,
    fs: Option<&'a str>,
    layouts: &'a [&'a wgpu::BindGroupLayout],
    vertex: bool,
    targets: &'a [wgpu::TextureFormat],
    depth: Option<(bool, wgpu::CompareFunction)>,
}

fn pipeline(device: &wgpu::Device, d: PipelineDesc) -> wgpu::RenderPipeline {
    let layouts: Vec<_> = d.layouts.iter().map(|l| Some(*l)).collect();
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(d.label),
        bind_group_layouts: &layouts,
        immediate_size: 0,
    });
    let targets: Vec<_> = d.targets.iter().map(|f| Some((*f).into())).collect();
    let buffers = if d.vertex {
        vec![Some(VERTEX_LAYOUT)]
    } else {
        vec![]
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(d.label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: d.module,
            entry_point: Some(d.vs),
            compilation_options: Default::default(),
            buffers: &buffers,
        },
        fragment: d.fs.map(|fs| wgpu::FragmentState {
            module: d.module,
            entry_point: Some(fs),
            compilation_options: Default::default(),
            targets: &targets,
        }),
        primitive: Default::default(),
        depth_stencil: d.depth.map(|(write, compare)| wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(write),
            depth_compare: Some(compare),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

impl ViewportRenderer {
    pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let module = |label, src: &'static str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(src)),
            })
        };
        let lit = module(
            "lit",
            concat!(include_str!("common.wgsl"), include_str!("lit.wgsl")),
        );
        let post = module(
            "post",
            concat!(include_str!("common.wgsl"), include_str!("post.wgsl")),
        );

        let bgl = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries,
            })
        };
        let frame_layout = bgl("frame", &[layout_entry(0, UNIFORM)]);
        let lit_layout = bgl(
            "lit",
            &[
                layout_entry(0, texture(wgpu::TextureSampleType::Depth)),
                layout_entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                ),
            ],
        );
        let part_layout = bgl("part", &[layout_entry(0, UNIFORM)]);
        let ssao_layout = bgl(
            "ssao",
            &[
                layout_entry(0, texture(wgpu::TextureSampleType::Depth)),
                layout_entry(
                    1,
                    texture(wgpu::TextureSampleType::Float { filterable: false }),
                ),
            ],
        );
        let composite_layout = bgl(
            "composite",
            &[
                layout_entry(
                    2,
                    texture(wgpu::TextureSampleType::Float { filterable: true }),
                ),
                layout_entry(
                    3,
                    texture(wgpu::TextureSampleType::Float { filterable: true }),
                ),
                layout_entry(
                    4,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        );

        let frame = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame"),
            size: size_of::<FrameUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame"),
            layout: &frame_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame.as_entire_binding(),
            }],
        });
        let shadow_view = target(device, "shadow map", [SHADOW_SIZE; 2], DEPTH_FORMAT);
        let compare = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let lit_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lit"),
            layout: &lit_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&compare),
                },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let lit_targets = [HDR, HDR];
        let shadow_pipe = pipeline(
            device,
            PipelineDesc {
                label: "shadow",
                module: &lit,
                vs: "vs_shadow",
                fs: None,
                layouts: &[&frame_layout],
                vertex: true,
                targets: &[],
                depth: Some((true, wgpu::CompareFunction::Less)),
            },
        );
        let ground_pipe = pipeline(
            device,
            PipelineDesc {
                label: "ground",
                module: &lit,
                vs: "vs_full",
                fs: Some("fs_ground"),
                layouts: &[&frame_layout, &lit_layout],
                vertex: false,
                targets: &lit_targets,
                depth: Some((true, wgpu::CompareFunction::Always)),
            },
        );
        let mesh_pipe = pipeline(
            device,
            PipelineDesc {
                label: "mesh",
                module: &lit,
                vs: "vs_mesh",
                fs: Some("fs_mesh"),
                layouts: &[&frame_layout, &lit_layout, &part_layout],
                vertex: true,
                targets: &lit_targets,
                depth: Some((true, wgpu::CompareFunction::Less)),
            },
        );
        let ssao_pipe = pipeline(
            device,
            PipelineDesc {
                label: "ssao",
                module: &post,
                vs: "vs_full",
                fs: Some("fs_ssao"),
                layouts: &[&frame_layout, &ssao_layout],
                vertex: false,
                targets: &[AO],
                depth: None,
            },
        );
        let composite_pipe = pipeline(
            device,
            PipelineDesc {
                label: "composite",
                module: &post,
                vs: "vs_full",
                fs: Some("fs_composite"),
                layouts: &[&frame_layout, &composite_layout],
                vertex: false,
                targets: &[target_format],
                depth: None,
            },
        );
        Self {
            frame,
            frame_group,
            shadow_view,
            lit_group,
            part_layout,
            ssao_layout,
            composite_layout,
            sampler,
            shadow_pipe,
            ground_pipe,
            mesh_pipe,
            ssao_pipe,
            composite_pipe,
            targets: None,
            meshes: Meshes::default(),
            srgb_target: target_format.is_srgb(),
        }
    }

    /// Creates the renderer and registers it with egui-wgpu.
    pub fn install(rs: &RenderState) {
        rs.renderer
            .write()
            .callback_resources
            .insert(Self::new(&rs.device, rs.target_format));
    }

    /// Uploads a scene for drawing, replacing the previous one. `model_color` is sRGB.
    pub fn set_scene(rs: &RenderState, scene: &Scene, model_color: [f32; 4]) {
        let mut renderer = rs.renderer.write();
        let me: &mut Self = renderer
            .callback_resources
            .get_mut()
            .expect("ViewportRenderer installed");
        me.upload(&rs.device, scene, model_color);
    }

    pub fn upload(&mut self, device: &wgpu::Device, scene: &Scene, model_color: [f32; 4]) {
        self.meshes = Meshes::upload(
            device,
            &self.part_layout,
            scene,
            srgb_to_linear(model_color),
        );
    }

    fn ensure_targets(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let color = target(device, "hdr colour", size, HDR);
        let normal = target(device, "view normals", size, HDR);
        let depth = target(device, "depth", size, DEPTH_FORMAT);
        let ao = target(device, "ao", size, AO);
        let view = wgpu::BindingResource::TextureView;
        let ssao_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ssao"),
            layout: &self.ssao_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: view(&depth),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: view(&normal),
                },
            ],
        });
        let composite_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("composite"),
            layout: &self.composite_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: view(&color),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: view(&ao),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.targets = Some(Targets {
            size,
            color,
            normal,
            depth,
            ao,
            ssao_group,
            composite_group,
        });
    }

    /// Records the shadow, scene and SSAO passes for one frame.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        f: &ViewportCallback,
    ) {
        let size = [f.size_px[0].max(1), f.size_px[1].max(1)];
        self.ensure_targets(device, size);
        let l = &f.lighting;
        let lin = |c: [f32; 4]| srgb_to_linear(c);
        let base_azimuth = if l.follow_camera {
            let back = f.view.inverse().col(2).truncate();
            back.y.atan2(back.x)
        } else {
            0.0
        };
        let key_dir = l.key.direction(base_azimuth);
        let (center, radius) = f.focus;
        let shadow_radius = radius * 1.6;
        let shadows_on =
            l.shadows != Shadows::Off && !self.meshes.is_empty() && l.key.intensity > 0.0;
        let mode = match (shadows_on, l.shadows) {
            (false, _) | (_, Shadows::Off) => 0.0,
            (_, Shadows::Hard) => 1.0,
            (_, Shadows::Soft) => 2.0,
        };
        let light = |d: Vec3, i: f32| [d.x, d.y, d.z, i];
        let rgb = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        let view_proj = f.proj * f.view;
        let u = FrameUniforms {
            matrices: [
                view_proj,
                view_proj.inverse(),
                f.view,
                f.proj,
                f.proj.inverse(),
                f.model,
                light_view_proj(key_dir, center, shadow_radius),
            ]
            .map(|m| m.to_cols_array_2d()),
            vectors: [
                f.eye.extend(1.0).to_array(),
                light(key_dir, l.key.intensity),
                rgb(l.key.color, 1.0),
                light(l.fill.direction(base_azimuth), l.fill.intensity),
                rgb(l.fill.color, 1.0),
                light(l.rim.direction(base_azimuth), l.rim.intensity),
                rgb(l.rim.color, 1.0),
                rgb(l.zenith, if l.sky { 1.0 } else { 0.0 }),
                rgb(l.horizon, 1.0),
                rgb(l.ground_bounce, l.ambient),
                lin(f.colors.ground),
                lin(f.colors.bg),
                lin(f.colors.grid_minor),
                lin(f.colors.grid_major),
                lin(f.colors.axis_x),
                lin(f.colors.axis_y),
                [
                    mode,
                    l.softness,
                    2.0 * shadow_radius / SHADOW_SIZE as f32,
                    SHADOW_SIZE as f32,
                ],
                [
                    if l.ao { 1.0 } else { 0.0 },
                    (radius * 2.0 * l.ao_radius).max(0.5),
                    l.ao_strength,
                    0.0,
                ],
                [
                    2f32.powf(l.exposure),
                    if self.srgb_target { 0.0 } else { 1.0 },
                    size[0] as f32,
                    size[1] as f32,
                ],
            ],
        };
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&u));
        let t = self.targets.as_ref().expect("ensured above");

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if shadows_on {
                pass.set_pipeline(&self.shadow_pipe);
                pass.set_bind_group(0, &self.frame_group, &[]);
                self.meshes.draw(&mut pass, None);
            }
        }
        {
            let clear = |view| {
                Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[clear(&t.color), clear(&t.normal)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.frame_group, &[]);
            pass.set_bind_group(1, &self.lit_group, &[]);
            pass.set_pipeline(&self.ground_pipe);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.mesh_pipe);
            self.meshes.draw(&mut pass, Some(2));
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ssao"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.ao,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.ssao_pipe);
            pass.set_bind_group(0, &self.frame_group, &[]);
            pass.set_bind_group(1, &t.ssao_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    /// Draws the finished frame into the current pass (egui's, or a test target).
    pub fn composite(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some(t) = &self.targets else { return };
        pass.set_pipeline(&self.composite_pipe);
        pass.set_bind_group(0, &self.frame_group, &[]);
        pass.set_bind_group(1, &t.composite_group, &[]);
        pass.draw(0..3, 0..1);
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
    pub lighting: Lighting,
    /// Centre and radius of what shadows and AO should cover (the model).
    pub focus: (Vec3, f32),
    /// Viewport size in physical pixels.
    pub size_px: [u32; 2],
}

impl egui_wgpu::CallbackTrait for ViewportCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &egui_wgpu::ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let r: &mut ViewportRenderer = resources.get_mut().expect("ViewportRenderer installed");
        r.render(device, queue, encoder, self);
        Vec::new()
    }

    fn paint(
        &self,
        _info: eframe::egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let r: &ViewportRenderer = resources.get().expect("ViewportRenderer installed");
        r.composite(pass);
    }
}
