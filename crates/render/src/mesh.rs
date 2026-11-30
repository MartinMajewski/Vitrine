use crate::PartStates;
use eframe::wgpu::{self, util::DeviceExt};
use vitrine_scene::{AlphaMode, Scene};

/// A texture decoded to RGBA8 with its mip chain (level 0 first). Decode off the UI thread.
pub struct DecodedTexture {
    pub size: [u32; 2],
    pub mips: Vec<Vec<u8>>,
}

/// Decodes every texture in the scene. Bytes come from plug-ins, so they are untrusted:
/// `image`'s default limits cap the allocation; failures leave that texture out.
pub fn decode_textures(scene: &Scene) -> Vec<Option<DecodedTexture>> {
    scene
        .textures
        .iter()
        .map(|t| {
            let mut img = image::load_from_memory(&t.data).ok()?.to_rgba8();
            let size = [img.width(), img.height()];
            let mut mips = vec![img.as_raw().clone()];
            while img.width() > 1 || img.height() > 1 {
                img = image::imageops::resize(
                    &img,
                    (img.width() / 2).max(1),
                    (img.height() / 2).max(1),
                    image::imageops::FilterType::Triangle,
                );
                mips.push(img.as_raw().clone());
            }
            Some(DecodedTexture { size, mips })
        })
        .collect()
}

struct GpuMesh {
    /// Position, normal, uv, colour.
    vertices: [wgpu::Buffer; 4],
    indices: wgpu::Buffer,
    index_count: u32,
    material: wgpu::BindGroup,
    blend: bool,
    key: vitrine_scene::PartKey,
    /// The part uniform, so selection and ghosting can be written into it.
    part: wgpu::Buffer,
    /// (selected, ghosted) as last written.
    flags: (bool, bool),
}

/// Byte offsets of `flags.w` (selected) and `emissive.w` (ghosted) in the part uniform.
const SELECTED_OFFSET: u64 = 44;
const GHOSTED_OFFSET: u64 = 60;

/// The scene's meshes on the GPU, positions in file world space (mm).
#[derive(Default)]
pub(crate) struct Meshes {
    meshes: Vec<GpuMesh>,
}

const fn layout(
    stride: u64,
    attributes: &'static [wgpu::VertexAttribute],
) -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: stride,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes,
    }
}

pub(crate) const POSITION_LAYOUT: wgpu::VertexBufferLayout<'static> =
    layout(12, &wgpu::vertex_attr_array![0 => Float32x3]);
/// Position, normal, uv, colour: one buffer each, so missing attributes cost one default buffer.
pub(crate) const MESH_LAYOUTS: [wgpu::VertexBufferLayout<'static>; 4] = [
    POSITION_LAYOUT,
    layout(12, &wgpu::vertex_attr_array![1 => Float32x3]),
    layout(8, &wgpu::vertex_attr_array![2 => Float32x2]),
    layout(16, &wgpu::vertex_attr_array![3 => Float32x4]),
];

/// Bind group layout of one part: uniform, five textures, sampler.
pub(crate) fn material_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let tex = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("material"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            tex(1),
            tex(2),
            tex(3),
            tex(4),
            tex(5),
            wgpu::BindGroupLayoutEntry {
                binding: 6,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

/// First mip level that fits the GPU's largest texture; bigger levels are left out rather than crash.
fn first_fitting_level(size: [u32; 2], max_dimension: u32) -> usize {
    (0..32)
        .find(|&l| (size[0] >> l).max(size[1] >> l) <= max_dimension)
        .unwrap_or(31)
}

fn upload_texture(device: &wgpu::Device, queue: &wgpu::Queue, t: &DecodedTexture) -> wgpu::Texture {
    let skip =
        first_fitting_level(t.size, device.limits().max_texture_dimension_2d).min(t.mips.len() - 1);
    let size = t.size.map(|d| (d >> skip).max(1));
    let mips = &t.mips[skip..];
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("material texture"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: mips.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        // Colour maps are read through an sRGB view, data maps (normal, roughness) linearly.
        view_formats: &[wgpu::TextureFormat::Rgba8UnormSrgb],
    });
    for (level, data) in mips.iter().enumerate() {
        let (w, h) = ((size[0] >> level).max(1), (size[1] >> level).max(1));
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: level as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }
    texture
}

fn view(texture: &wgpu::Texture, srgb: bool) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        format: Some(if srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        }),
        ..Default::default()
    })
}

impl Meshes {
    /// `default_color` is linear RGBA for parts without a material.
    pub fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        scene: &Scene,
        textures: &[Option<DecodedTexture>],
        default_color: [f32; 4],
    ) -> Self {
        let white = upload_texture(
            device,
            queue,
            &DecodedTexture {
                size: [1, 1],
                mips: vec![vec![255; 4]],
            },
        );
        let gpu_textures: Vec<Option<wgpu::Texture>> = textures
            .iter()
            .map(|t| t.as_ref().map(|t| upload_texture(device, queue, t)))
            .collect();
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("material"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let buffer = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let meshes = scene
            .placed()
            .into_iter()
            .filter(|p| p.mesh.triangle_count() > 0)
            .map(|p| {
                let m = p.mesh;
                let n = m.vertex_count();
                let normal_matrix = glam::Mat3::from_mat4(p.world).inverse().transpose();
                let world: Vec<f32> = m
                    .positions
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .flat_map(|v| {
                        p.world
                            .transform_point3(glam::Vec3::from_array(*v))
                            .to_array()
                    })
                    .collect();
                let normals: Vec<f32> = if m.normals.is_empty() {
                    vec![0.0; n * 3]
                } else {
                    m.normals
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .flat_map(|v| {
                            (normal_matrix * glam::Vec3::from_array(*v))
                                .normalize_or_zero()
                                .to_array()
                        })
                        .collect()
                };
                let uvs = if m.uvs.is_empty() {
                    vec![0.0; n * 2]
                } else {
                    m.uvs.clone()
                };
                let colors = if m.colors.is_empty() {
                    vec![1.0; n * 4]
                } else {
                    m.colors.clone()
                };
                let indices: Vec<u32> = if m.indices.is_empty() {
                    (0..n as u32).collect()
                } else {
                    m.indices.clone()
                };

                let material = m.material.and_then(|i| scene.materials.get(i as usize));
                let tex =
                    |slot: Option<u32>| slot.and_then(|t| gpu_textures.get(t as usize)?.as_ref());
                let color = material.map_or(default_color, |m| m.base_color);
                let (metallic, roughness, cutoff, mode) =
                    material.map_or((0.0, 0.55, 0.5, 0.0), |m| {
                        (
                            m.metallic,
                            m.roughness,
                            m.alpha_cutoff,
                            match m.alpha_mode {
                                AlphaMode::Opaque => 0.0,
                                AlphaMode::Mask => 1.0,
                                AlphaMode::Blend => 2.0,
                            },
                        )
                    });
                let has_uv = !m.uvs.is_empty();
                let normal_map = material
                    .and_then(|m| tex(m.normal_texture))
                    .filter(|_| has_uv && !m.normals.is_empty());
                let emissive = material.map_or([0.0; 3], |m| m.emissive);
                let part: [f32; 16] = [
                    color[0],
                    color[1],
                    color[2],
                    color[3],
                    metallic,
                    roughness,
                    cutoff,
                    mode,
                    !m.normals.is_empty() as u8 as f32,
                    has_uv as u8 as f32,
                    normal_map.is_some() as u8 as f32,
                    0.0,
                    emissive[0],
                    emissive[1],
                    emissive[2],
                    0.0,
                ];
                let part_buf = buffer(
                    "part",
                    bytemuck::cast_slice(&part),
                    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                );
                let slot = |t: Option<&wgpu::Texture>, srgb| {
                    view(t.filter(|_| has_uv).unwrap_or(&white), srgb)
                };
                let views = [
                    slot(material.and_then(|m| tex(m.base_color_texture)), true),
                    slot(
                        material.and_then(|m| tex(m.metallic_roughness_texture)),
                        false,
                    ),
                    slot(normal_map, false),
                    slot(material.and_then(|m| tex(m.occlusion_texture)), false),
                    slot(material.and_then(|m| tex(m.emissive_texture)), true),
                ];
                let mut entries = vec![wgpu::BindGroupEntry {
                    binding: 0,
                    resource: part_buf.as_entire_binding(),
                }];
                entries.extend(views.iter().enumerate().map(|(i, v)| wgpu::BindGroupEntry {
                    binding: i as u32 + 1,
                    resource: wgpu::BindingResource::TextureView(v),
                }));
                entries.push(wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                });
                GpuMesh {
                    vertices: [
                        buffer(
                            "positions",
                            bytemuck::cast_slice(&world),
                            wgpu::BufferUsages::VERTEX,
                        ),
                        buffer(
                            "normals",
                            bytemuck::cast_slice(&normals),
                            wgpu::BufferUsages::VERTEX,
                        ),
                        buffer(
                            "uvs",
                            bytemuck::cast_slice(&uvs),
                            wgpu::BufferUsages::VERTEX,
                        ),
                        buffer(
                            "colours",
                            bytemuck::cast_slice(&colors),
                            wgpu::BufferUsages::VERTEX,
                        ),
                    ],
                    indices: buffer(
                        "indices",
                        bytemuck::cast_slice(&indices),
                        wgpu::BufferUsages::INDEX,
                    ),
                    index_count: indices.len() as u32,
                    material: device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("material"),
                        layout,
                        entries: &entries,
                    }),
                    blend: mode == 2.0,
                    key: p.key,
                    part: part_buf,
                    flags: (false, false),
                }
            })
            .collect();
        Self { meshes }
    }

    pub fn is_empty(&self) -> bool {
        self.meshes.is_empty()
    }

    /// Writes each part's selected and ghosted flags where they changed.
    pub fn set_states(&mut self, queue: &wgpu::Queue, states: &PartStates) {
        for m in &mut self.meshes {
            let flags = (
                states.selected == Some(m.key),
                states.ghosted.contains(&m.key),
            );
            if flags != m.flags {
                queue.write_buffer(
                    &m.part,
                    SELECTED_OFFSET,
                    bytemuck::bytes_of(&(flags.0 as u8 as f32)),
                );
                queue.write_buffer(
                    &m.part,
                    GHOSTED_OFFSET,
                    bytemuck::bytes_of(&(flags.1 as u8 as f32)),
                );
                m.flags = flags;
            }
        }
    }

    /// Ghosted parts draw like blended ones: see-through, after the opaque ones.
    fn blended(m: &GpuMesh) -> bool {
        m.blend || m.flags.1
    }

    pub fn has_blended(&self, states: &PartStates) -> bool {
        self.meshes
            .iter()
            .any(|m| Self::blended(m) && !states.hidden.contains(&m.key))
    }

    /// Positions only, shown and solid parts (shadow pass: hidden and ghosted parts cast none).
    pub fn draw_positions(&self, pass: &mut wgpu::RenderPass<'_>, states: &PartStates) {
        for m in self
            .meshes
            .iter()
            .filter(|m| !m.flags.1 && !states.hidden.contains(&m.key))
        {
            pass.set_vertex_buffer(0, m.vertices[0].slice(..));
            pass.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..m.index_count, 0, 0..1);
        }
    }

    /// Full attributes and material at `group` for the shown parts; `blended` picks the
    /// opaque/mask or the blended and ghosted ones.
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        group: u32,
        blended: bool,
        states: &PartStates,
    ) {
        for m in self
            .meshes
            .iter()
            .filter(|m| Self::blended(m) == blended && !states.hidden.contains(&m.key))
        {
            pass.set_bind_group(group, &m.material, &[]);
            for (slot, b) in m.vertices.iter().enumerate() {
                pass.set_vertex_buffer(slot as u32, b.slice(..));
            }
            pass.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..m.index_count, 0, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::first_fitting_level;

    #[test]
    fn oversized_textures_start_at_a_level_that_fits() {
        assert_eq!(first_fitting_level([4096, 4096], 8192), 0);
        assert_eq!(first_fitting_level([16384, 8192], 8192), 1);
        assert_eq!(first_fitting_level([65536, 16], 8192), 3);
    }
}
