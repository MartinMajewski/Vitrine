//! Lighting settings and presets. Colours here are physical light and sky values (linear),
//! not UI colours, so they live with the renderer rather than in the design tokens.

use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    Studio,
    Sky,
    Night,
    Flat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shadows {
    Off,
    Hard,
    Soft,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Light {
    /// Degrees around +Z. With `follow_camera`, 0 is the camera's side.
    pub azimuth: f32,
    /// Degrees above the ground.
    pub elevation: f32,
    pub intensity: f32,
    /// Linear RGB.
    pub color: [f32; 3],
}

impl Light {
    /// Unit vector from the scene towards the light; `base_azimuth` in radians.
    pub fn direction(&self, base_azimuth: f32) -> Vec3 {
        let az = base_azimuth + self.azimuth.to_radians();
        let el = self.elevation.clamp(-89.0, 89.0).to_radians();
        Vec3::new(el.cos() * az.cos(), el.cos() * az.sin(), el.sin())
    }

    fn new(azimuth: f32, elevation: f32, intensity: f32, color: [f32; 3]) -> Self {
        Self {
            azimuth,
            elevation,
            intensity,
            color,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Lighting {
    pub preset: Preset,
    pub key: Light,
    pub fill: Light,
    pub rim: Light,
    /// Lights turn with the camera (studio) instead of staying in the world (sun).
    pub follow_camera: bool,
    /// Draw the sky as background (otherwise the brand background).
    pub sky: bool,
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    /// Light bouncing up from below.
    pub ground_bounce: [f32; 3],
    pub ambient: f32,
    pub shadows: Shadows,
    /// Soft-shadow filter radius in shadow-map texels.
    pub softness: f32,
    pub ao: bool,
    /// Fraction of the model's size.
    pub ao_radius: f32,
    pub ao_strength: f32,
    /// Stops; 0 = no change.
    pub exposure: f32,
}

impl Default for Lighting {
    fn default() -> Self {
        Self::preset(Preset::Studio)
    }
}

impl Lighting {
    pub fn preset(preset: Preset) -> Self {
        let off = Light::new(0.0, 45.0, 0.0, [1.0; 3]);
        let base = Self {
            preset,
            key: Light::new(40.0, 50.0, 3.0, [1.0, 0.96, 0.9]),
            fill: Light::new(-70.0, 20.0, 0.7, [0.8, 0.88, 1.0]),
            rim: Light::new(170.0, 35.0, 1.6, [1.0, 1.0, 1.0]),
            follow_camera: true,
            sky: false,
            zenith: [0.22, 0.24, 0.27],
            horizon: [0.12, 0.13, 0.15],
            ground_bounce: [0.04, 0.04, 0.045],
            ambient: 0.45,
            shadows: Shadows::Soft,
            softness: 3.0,
            ao: true,
            ao_radius: 0.06,
            ao_strength: 0.9,
            exposure: 0.0,
        };
        match preset {
            Preset::Studio => base,
            Preset::Sky => Self {
                key: Light::new(35.0, 42.0, 4.0, [1.0, 0.94, 0.84]),
                fill: off,
                rim: off,
                follow_camera: false,
                sky: true,
                zenith: [0.16, 0.34, 0.78],
                horizon: [0.62, 0.74, 0.92],
                ground_bounce: [0.14, 0.12, 0.1],
                ambient: 0.9,
                ..base
            },
            Preset::Night => Self {
                key: Light::new(-40.0, 30.0, 0.9, [0.55, 0.65, 1.0]),
                fill: Light::new(120.0, 10.0, 0.15, [1.0, 0.7, 0.45]),
                rim: Light::new(180.0, 25.0, 0.7, [0.6, 0.7, 1.0]),
                follow_camera: false,
                sky: true,
                zenith: [0.01, 0.015, 0.04],
                horizon: [0.04, 0.06, 0.13],
                ground_bounce: [0.01, 0.01, 0.015],
                ambient: 0.5,
                exposure: 0.7,
                ..base
            },
            Preset::Flat => Self {
                key: off,
                fill: off,
                rim: off,
                zenith: [1.0; 3],
                horizon: [1.0; 3],
                ground_bounce: [1.0; 3],
                ambient: 0.85,
                shadows: Shadows::Off,
                ao: false,
                ..base
            },
        }
    }
}

/// Orthographic light camera that covers a sphere (`center`, `radius`), looking along `-to_light`.
pub fn light_view_proj(to_light: Vec3, center: Vec3, radius: f32) -> glam::Mat4 {
    let r = radius.max(1.0);
    let up = if to_light.z.abs() > 0.99 {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let view = glam::Mat4::look_at_rh(center + to_light * r * 2.0, center, up);
    glam::Mat4::orthographic_rh(-r, r, -r, r, 0.0, r * 4.0) * view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_directions() {
        let l = Light::new(0.0, 0.0, 1.0, [1.0; 3]);
        assert!(l.direction(0.0).abs_diff_eq(Vec3::X, 1e-5));
        let up = Light::new(0.0, 90.0, 1.0, [1.0; 3]).direction(1.0);
        assert!(up.z > 0.99 && (up.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn shadow_camera_covers_the_sphere() {
        let m = light_view_proj(
            Light::new(30.0, 50.0, 1.0, [1.0; 3]).direction(0.0),
            Vec3::new(10.0, 20.0, 5.0),
            50.0,
        );
        for corner in [
            Vec3::new(-25., -5., -20.),
            Vec3::new(45., 55., 30.),
            Vec3::new(10., 20., 55.),
        ] {
            let p = m.project_point3(corner);
            assert!(
                p.x.abs() <= 1.0 && p.y.abs() <= 1.0 && (0.0..=1.0).contains(&p.z),
                "{corner} → {p}"
            );
        }
    }

    #[test]
    fn presets_differ() {
        assert_ne!(
            Lighting::preset(Preset::Studio),
            Lighting::preset(Preset::Sky)
        );
        assert_eq!(Lighting::preset(Preset::Flat).shadows, Shadows::Off);
    }
}
