//! Viewport rendering: cameras and the wgpu passes drawn inside egui.

mod camera;
mod grid;
mod mesh;
mod viewport;

pub use camera::{OrbitCamera, first_person_proj, first_person_view};
pub use viewport::{Colors, ViewportCallback, ViewportRenderer};

/// Must match `NativeOptions::depth_buffer = 32` (egui-wgpu then uses Depth32Float).
pub const DEPTH_BITS: u8 = 32;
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
