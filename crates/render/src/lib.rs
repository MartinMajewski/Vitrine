//! Viewport rendering: cameras, lighting and the wgpu passes drawn inside egui.

mod camera;
mod lighting;
mod mesh;
mod viewport;

pub use camera::{OrbitCamera, first_person_proj, first_person_view};
pub use lighting::{Light, Lighting, Preset, Shadows};
pub use mesh::{DecodedTexture, decode_textures};
pub use viewport::{Colors, Display, ViewportCallback, ViewportRenderer};

const DEPTH_FORMAT: eframe::wgpu::TextureFormat = eframe::wgpu::TextureFormat::Depth32Float;

/// sRGB (0..1) to linear.
pub fn srgb_to_linear(c: [f32; 4]) -> [f32; 4] {
    let f = |x: f32| {
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
}

/// Per-placement view state chosen in the scene tree and by picking.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartStates {
    pub hidden: std::collections::HashSet<vitrine_scene::PartKey>,
    pub ghosted: std::collections::HashSet<vitrine_scene::PartKey>,
    pub selected: Option<vitrine_scene::PartKey>,
}
