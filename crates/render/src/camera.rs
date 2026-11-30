use glam::{Mat4, Vec2, Vec3};

const MAX_PITCH: f32 = 89f32.to_radians();
const MIN_DISTANCE: f32 = 1.0;
const MAX_DISTANCE: f32 = 100_000.0;

/// Orbit camera around `target`. World is Z-up, units millimetres.
#[derive(Clone, Debug)]
pub struct OrbitCamera {
    pub target: Vec3,
    /// Radians around +Z, 0 looks from +X.
    pub yaw: f32,
    /// Radians above the XY plane.
    pub pitch: f32,
    pub distance: f32,
    pub fov_y: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            yaw: -55f32.to_radians(),
            pitch: 30f32.to_radians(),
            distance: 600.0,
            fov_y: 45f32.to_radians(),
        }
    }
}

impl OrbitCamera {
    pub fn eye(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        self.target + self.distance * Vec3::new(cp * cy, cp * sy, sp)
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye(), self.target, Vec3::Z)
    }

    pub fn proj(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh(
            self.fov_y,
            aspect.max(1e-3),
            self.distance * 0.01,
            self.distance * 1000.0,
        )
    }

    /// Drag delta in points.
    pub fn orbit(&mut self, delta: Vec2) {
        self.yaw -= delta.x * 0.008;
        self.pitch = (self.pitch + delta.y * 0.008).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// Drag delta in points; `viewport_height` in points so the target follows the cursor.
    pub fn pan(&mut self, delta: Vec2, viewport_height: f32) {
        let per_point = 2.0 * self.distance * (self.fov_y * 0.5).tan() / viewport_height.max(1.0);
        let view = self.view();
        let right = view.row(0).truncate();
        let up = view.row(1).truncate();
        self.target += (-delta.x * right + delta.y * up) * per_point;
    }

    /// Looks at the box from the current direction so all of it fits.
    pub fn frame(&mut self, lo: Vec3, hi: Vec3) {
        self.target = (lo + hi) * 0.5;
        let radius = ((hi - lo).length() * 0.5).max(MIN_DISTANCE);
        self.distance =
            (radius / (self.fov_y * 0.5).sin() * 1.15).clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    /// Scroll delta in points; positive zooms in.
    pub fn zoom(&mut self, scroll: f32) {
        self.distance = (self.distance * (-scroll * 0.002).exp()).clamp(MIN_DISTANCE, MAX_DISTANCE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eye_on_axes() {
        let mut c = OrbitCamera {
            yaw: 0.0,
            pitch: 0.0,
            distance: 10.0,
            ..Default::default()
        };
        assert!(c.eye().abs_diff_eq(Vec3::new(10.0, 0.0, 0.0), 1e-4));
        c.pitch = MAX_PITCH;
        assert!(c.eye().z > 9.9);
    }

    #[test]
    fn pitch_never_flips() {
        let mut c = OrbitCamera::default();
        c.orbit(Vec2::new(0.0, 1e6));
        assert_eq!(c.pitch, MAX_PITCH);
        c.orbit(Vec2::new(0.0, -1e6));
        assert_eq!(c.pitch, -MAX_PITCH);
    }

    #[test]
    fn frame_fits_box() {
        let mut c = OrbitCamera::default();
        c.frame(Vec3::ZERO, Vec3::splat(100.0));
        assert_eq!(c.target, Vec3::splat(50.0));
        // The bounding sphere fits in the vertical field of view.
        let radius = Vec3::splat(100.0).length() * 0.5;
        assert!(radius / c.distance <= (c.fov_y * 0.5).sin());
    }

    #[test]
    fn zoom_is_clamped() {
        let mut c = OrbitCamera::default();
        c.zoom(1e6);
        assert_eq!(c.distance, MIN_DISTANCE);
        c.zoom(-1e6);
        assert_eq!(c.distance, MAX_DISTANCE);
    }

    #[test]
    fn pan_moves_target_in_view_plane() {
        let mut c = OrbitCamera::default();
        let forward = (c.target - c.eye()).normalize();
        c.pan(Vec2::new(30.0, -20.0), 800.0);
        assert!(c.target.length() > 0.0);
        assert!(c.target.dot(forward).abs() < 1e-3);
    }
}
