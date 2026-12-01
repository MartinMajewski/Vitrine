use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

const MAX_PITCH: f32 = 89f32.to_radians();
const MIN_DISTANCE: f32 = 1.0;
const MAX_DISTANCE: f32 = 100_000.0;
const RAD_PER_POINT: f32 = 0.008;

/// Camera around `target`. World is Z-up, millimetres.
/// Local axes of `orientation`: camera looks along -Z, +Y is up on screen, eye sits on +Z.
#[derive(Clone, Debug)]
pub struct OrbitCamera {
    pub target: Vec3,
    pub orientation: Quat,
    pub distance: f32,
    pub fov_y: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        let mut c = Self {
            target: Vec3::ZERO,
            orientation: Quat::IDENTITY,
            distance: 600.0,
            fov_y: 45f32.to_radians(),
        };
        c.set_yaw_pitch(-55f32.to_radians(), 30f32.to_radians());
        c
    }
}

impl OrbitCamera {
    /// Eye-side direction. Exact poles: from above, +Y (back) is screen up; from below, −Y
    /// (front) is screen up, as CAD bottom views are drawn.
    pub fn look_along(&mut self, dir: Vec3) {
        let Some(z) = dir.try_normalize() else { return };
        let up = if z.z.abs() > 0.9999 {
            Vec3::Y * z.z.signum()
        } else {
            Vec3::Z
        };
        let x = up.cross(z).normalize();
        self.orientation = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z));
    }

    /// Apply a world rotation to eye, target and camera frame about a fixed pivot.
    pub fn orbit_about(&mut self, pivot: Vec3, turn: Quat) {
        self.target = pivot + turn * (self.target - pivot);
        self.orientation = (turn * self.orientation).normalize();
    }

    /// Retarget on the ground while preserving eye and orientation.
    pub fn retarget_ground(&mut self) -> bool {
        let eye = self.eye();
        let forward = -(self.orientation * Vec3::Z);
        if forward.z.abs() < 1e-6 {
            return false;
        }
        let distance = -eye.z / forward.z;
        if !distance.is_finite() || !(MIN_DISTANCE..=MAX_DISTANCE).contains(&distance) {
            return false;
        }
        self.target = eye + forward * distance;
        self.distance = distance;
        true
    }

    pub fn eye(&self) -> Vec3 {
        self.target + self.orientation * Vec3::Z * self.distance
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye(), self.target, self.orientation * Vec3::Y)
    }

    pub fn proj(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh(
            self.fov_y,
            aspect.max(1e-3),
            self.distance * 0.01,
            self.distance * 1000.0,
        )
    }

    /// Yaw around +Z (0 = eye on +X) and pitch above the XY plane of the eye direction.
    pub fn yaw_pitch(&self) -> (f32, f32) {
        let d = self.orientation * Vec3::Z;
        (d.y.atan2(d.x), d.z.clamp(-1.0, 1.0).asin())
    }

    /// Upright orientation (screen up follows +Z).
    pub fn set_yaw_pitch(&mut self, yaw: f32, pitch: f32) {
        let pitch = pitch.clamp(-MAX_PITCH, MAX_PITCH);
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let z = Vec3::new(cp * cy, cp * sy, sp);
        let x = Vec3::Z.cross(z).normalize();
        self.orientation = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z));
    }

    /// Free rotation like a trackball: the view may roll.
    pub fn trackball(&mut self, delta: Vec2) {
        let up = self.orientation * Vec3::Y;
        let right = self.orientation * Vec3::X;
        let turn = Quat::from_axis_angle(up, -delta.x * RAD_PER_POINT)
            * Quat::from_axis_angle(right, -delta.y * RAD_PER_POINT);
        self.orientation = (turn * self.orientation).normalize();
    }

    /// Upright rotation around world Z; never flips over the poles.
    pub fn turntable(&mut self, delta: Vec2) {
        let (yaw, pitch) = self.yaw_pitch();
        self.set_yaw_pitch(
            yaw - delta.x * RAD_PER_POINT,
            pitch + delta.y * RAD_PER_POINT,
        );
    }

    /// Drag delta in points; `viewport_height` in points so the target follows the cursor.
    pub fn pan(&mut self, delta: Vec2, viewport_height: f32) {
        let per_point = 2.0 * self.distance * (self.fov_y * 0.5).tan() / viewport_height.max(1.0);
        self.target += (-delta.x * (self.orientation * Vec3::X)
            + delta.y * (self.orientation * Vec3::Y))
            * per_point;
    }

    /// Moves the target along the view's right and up axes, in scene millimetres.
    pub fn slide(&mut self, right_up_mm: Vec2) {
        self.target += self.orientation * Vec3::new(right_up_mm.x, right_up_mm.y, 0.0);
    }

    /// Moves the eye towards the target by `mm` (negative backs away), clamped.
    pub fn dolly(&mut self, mm: f32) {
        self.distance = (self.distance - mm).clamp(MIN_DISTANCE, MAX_DISTANCE);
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

/// First-person view from `eye` along yaw/pitch (same convention as `OrbitCamera::yaw_pitch`, but
/// for the look direction).
pub fn first_person_view(eye: Vec3, look_dir: Vec3) -> Mat4 {
    Mat4::look_to_rh(eye, look_dir, Vec3::Z)
}

pub fn first_person_proj(fov_y: f32, aspect: f32, player_height: f32) -> Mat4 {
    Mat4::perspective_rh(
        fov_y,
        aspect.max(1e-3),
        player_height * 0.02,
        player_height * 2000.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam(yaw: f32, pitch: f32) -> OrbitCamera {
        let mut c = OrbitCamera {
            distance: 10.0,
            ..Default::default()
        };
        c.set_yaw_pitch(yaw, pitch);
        c
    }

    #[test]
    fn eye_on_axes_and_yaw_pitch_round_trip() {
        let c = cam(0.0, 0.0);
        assert!(c.eye().abs_diff_eq(Vec3::new(10.0, 0.0, 0.0), 1e-4));
        let c = cam(1.0, 0.5);
        let (y, p) = c.yaw_pitch();
        assert!((y - 1.0).abs() < 1e-4 && (p - 0.5).abs() < 1e-4);
        assert!((c.orientation * Vec3::Y).z > 0.0, "upright");
    }

    #[test]
    fn turntable_never_flips() {
        let mut c = cam(0.0, 0.0);
        c.turntable(Vec2::new(0.0, 1e6));
        assert!((c.yaw_pitch().1 - MAX_PITCH).abs() < 1e-3);
        assert!((c.orientation * Vec3::Y).z > 0.0);
    }

    #[test]
    fn trackball_can_go_over_the_top() {
        let mut c = cam(0.0, 0.0);
        // 180 degrees of vertical drag.
        c.trackball(Vec2::new(0.0, std::f32::consts::PI / RAD_PER_POINT));
        assert!(
            c.eye().abs_diff_eq(Vec3::new(-10.0, 0.0, 0.0), 1e-3),
            "eye {:?}",
            c.eye()
        );
        assert!((c.orientation * Vec3::Y).z < -0.99, "upside down");
    }

    #[test]
    fn frame_fits_box() {
        let mut c = OrbitCamera::default();
        c.frame(Vec3::ZERO, Vec3::splat(100.0));
        assert_eq!(c.target, Vec3::splat(50.0));
        let radius = Vec3::splat(100.0).length() * 0.5;
        assert!(radius / c.distance <= (c.fov_y * 0.5).sin());
    }

    #[test]
    fn slide_and_dolly_move_exact_millimetres() {
        let mut c = OrbitCamera::default();
        let (eye, right) = (c.eye(), c.orientation * Vec3::X);
        c.slide(Vec2::new(25.0, 0.0));
        assert!(
            c.target.abs_diff_eq(right * 25.0, 1e-3)
                && (c.eye() - eye).abs_diff_eq(right * 25.0, 1e-3)
        );
        let d = c.distance;
        c.dolly(100.0);
        assert!((c.distance - (d - 100.0)).abs() < 1e-3);
        c.dolly(1e9);
        assert_eq!(c.distance, MIN_DISTANCE);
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

#[cfg(test)]
mod focus_tests {
    use super::*;
    #[test]
    fn all_direction_snaps() {
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let d = Vec3::new(x as f32, y as f32, z as f32);
                    if d == Vec3::ZERO {
                        continue;
                    }
                    let mut c = OrbitCamera {
                        target: Vec3::new(13., 42., -5.),
                        ..Default::default()
                    };
                    let (target, distance) = (c.target, c.distance);
                    c.look_along(d);
                    assert!((c.orientation * Vec3::Z).abs_diff_eq(d.normalize(), 1e-5));
                    assert_eq!(c.target, target);
                    assert_eq!(c.distance, distance);
                    assert!(c.view().is_finite());
                }
            }
        }
    }
    #[test]
    fn pole_views_keep_front_towards_the_viewer_side() {
        let mut c = OrbitCamera::default();
        c.look_along(Vec3::Z);
        assert!(
            (c.orientation * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-5),
            "top: back is up"
        );
        c.look_along(-Vec3::Z);
        assert!(
            (c.orientation * Vec3::Y).abs_diff_eq(-Vec3::Y, 1e-5),
            "bottom: front is up"
        );
        assert!(
            (c.orientation * Vec3::X).abs_diff_eq(Vec3::X, 1e-5),
            "bottom: right is right"
        );
    }
    #[test]
    fn pivot_stays_on_screen() {
        let mut c = OrbitCamera::default();
        let pivot = Vec3::new(30., 45., 12.);
        let before = c.view().project_point3(pivot);
        c.orbit_about(pivot, Quat::from_rotation_z(0.7));
        assert!(c.view().project_point3(pivot).abs_diff_eq(before, 1e-3));
    }
    #[test]
    fn ground_retarget_preserves_view() {
        let mut c = OrbitCamera::default();
        c.pan(Vec2::new(40., 12.), 800.);
        let (eye, view) = (c.eye(), c.view());
        assert!(c.retarget_ground());
        assert!(c.target.z.abs() < 1e-3);
        assert!(c.eye().abs_diff_eq(eye, 1e-3));
        assert!(c.view().abs_diff_eq(view, 1e-3));
        c.look_along(Vec3::X);
        assert!(!c.retarget_ground());
        c.target.z = 1000.;
        c.look_along(-Vec3::Z);
        assert!(!c.retarget_ground());
    }
}
