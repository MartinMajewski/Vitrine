//! Per-axis 3D mouse settings (006, User Stories 4 and 5): what each physical axis does, reverse,
//! speed at full deflection and response curve. Axes in device order: X, Y, Z, Rx, Ry, Rz.

use glam::Vec2;
use serde::{Deserialize, Serialize};

pub const AXIS_NAMES: [&str; 6] = [
    "X  left / right",
    "Y  away / towards",
    "Z  up / down",
    "Rx  tilt",
    "Ry  roll",
    "Rz  twist",
];

/// Turns a device axis into its natural direction: X right, Y away from you, Z up (the device
/// reports Y towards you and Z down); rotations as the device reports them.
const NATURAL: [f32; 6] = [1.0, -1.0, -1.0, 1.0, 1.0, 1.0];

/// What a physical axis does to the camera. Moves are along the camera's own axes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Action {
    None,
    MoveRight,
    MoveUp,
    MoveForward,
    Pitch,
    Yaw,
    Roll,
}

impl Action {
    pub const ALL: [Action; 7] = [
        Action::MoveRight,
        Action::MoveUp,
        Action::MoveForward,
        Action::Pitch,
        Action::Yaw,
        Action::Roll,
        Action::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Action::None => "None",
            Action::MoveRight => "Move right",
            Action::MoveUp => "Move up",
            Action::MoveForward => "Move forward",
            Action::Pitch => "Pitch",
            Action::Yaw => "Yaw",
            Action::Roll => "Roll",
        }
    }

    /// Turns take °/s, moves m/s.
    pub fn is_turn(self) -> bool {
        matches!(self, Action::Pitch | Action::Yaw | Action::Roll)
    }

    /// Full-deflection speed a fresh axis gets for this action.
    pub fn default_speed(self) -> f32 {
        if self.is_turn() { 143.0 } else { 0.5 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Curve {
    Linear,
    /// Slow near the centre, full speed at full deflection.
    Progressive,
    /// Quick off the centre, gentle near full deflection.
    Degressive,
}

/// Shapes a deflection in -1..1, keeping its sign.
pub fn shape(curve: Curve, v: f32) -> f32 {
    let m = v.abs().min(1.0);
    v.signum()
        * match curve {
            Curve::Linear => m,
            Curve::Progressive => m * m,
            Curve::Degressive => m.sqrt(),
        }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct AxisSettings {
    pub action: Action,
    pub reversed: bool,
    /// At full deflection: m/s for moves, °/s for turns.
    pub full_speed: f32,
    pub curve: Curve,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SpeedScale {
    /// The m/s value is the speed in the world.
    Absolute,
    /// The m/s value is the speed with the camera 1 m from its target; proportional to distance.
    PerMetre,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct CapSettings {
    pub axes: [AxisSettings; 6],
    pub scale: SpeedScale,
}

impl Default for CapSettings {
    /// X moves right, Y (pushed away) forward, Z (lifted) up; tilt pitches, roll rolls, twist yaws.
    fn default() -> Self {
        let axis = |action: Action, full_speed| AxisSettings {
            action,
            reversed: false,
            full_speed,
            curve: Curve::Linear,
        };
        Self {
            axes: [
                axis(Action::MoveRight, 0.5),
                axis(Action::MoveForward, 1.0),
                axis(Action::MoveUp, 0.5),
                axis(Action::Pitch, 143.0),
                axis(Action::Roll, 143.0),
                axis(Action::Yaw, 143.0),
            ],
            scale: SpeedScale::PerMetre,
        }
    }
}

/// One frame of camera motion from the cap.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Motion {
    /// Camera moves along its right and up axes, mm.
    pub slide: Vec2,
    /// Camera moves along its forward axis (towards the target), mm.
    pub forward: f32,
    /// Radians.
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
    /// Game mode: full-size-person speed to the right and forward, m/s.
    pub walk: Vec2,
    /// Game mode: how far the axes mapped to Move up are deflected upwards, -1..1.
    pub lift: f32,
}

impl Motion {
    pub fn turns(&self) -> bool {
        self.pitch != 0.0 || self.yaw != 0.0 || self.roll != 0.0
    }
}

impl CapSettings {
    /// Clamps axis speeds to valid finite ranges after deserializing saved preferences.
    pub fn sanitized(mut self) -> Self {
        for a in &mut self.axes {
            let (lo, hi) = if a.action.is_turn() {
                (1.0, 720.0)
            } else {
                (0.001, 20.0)
            };
            if !a.full_speed.is_finite() {
                a.full_speed = a.action.default_speed();
            } else {
                a.full_speed = a.full_speed.clamp(lo, hi);
            }
        }
        self
    }

    /// Dead-zoned deflections → reversed and shaped, still -1..1 (also drives the live meters).
    pub fn apply(&self, raw: [f32; 6]) -> [f32; 6] {
        std::array::from_fn(|i| {
            let a = &self.axes[i];
            shape(a.curve, if a.reversed { -raw[i] } else { raw[i] })
        })
    }

    /// Full-deflection speed of axis `i` as a move, in scene millimetres per second.
    pub fn mm_per_s(&self, i: usize, camera_distance_mm: f32) -> f32 {
        let mps = self.axes[i].full_speed;
        match self.scale {
            SpeedScale::Absolute => mps * 1000.0,
            // m/s at 1 m, so mm/s = m/s × 1000 × (distance in m) = m/s × distance in mm.
            SpeedScale::PerMetre => mps * camera_distance_mm,
        }
    }

    /// The cap's motion for one frame of `dt` seconds. Axes sharing an action add up.
    pub fn motion(&self, raw: [f32; 6], camera_distance_mm: f32, dt: f32) -> Motion {
        let shaped = self.apply(raw);
        let mut m = Motion::default();
        for (i, a) in self.axes.iter().enumerate() {
            let v = shaped[i] * NATURAL[i];
            let mm = v * self.mm_per_s(i, camera_distance_mm) * dt;
            let rad = v * a.full_speed.to_radians() * dt;
            match a.action {
                Action::None => {}
                Action::MoveRight => {
                    m.slide.x += mm;
                    m.walk.x += v * a.full_speed;
                }
                Action::MoveUp => {
                    m.slide.y += mm;
                    m.lift += v;
                }
                Action::MoveForward => {
                    m.forward += mm;
                    m.walk.y += v * a.full_speed;
                }
                Action::Pitch => m.pitch += rad,
                Action::Yaw => m.yaw += rad,
                Action::Roll => m.roll += rad,
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves_keep_ends_and_sign() {
        for c in [Curve::Linear, Curve::Progressive, Curve::Degressive] {
            assert_eq!(shape(c, 0.0), 0.0);
            assert_eq!(shape(c, 1.0), 1.0);
            assert_eq!(shape(c, -1.0), -1.0);
            assert!(shape(c, -0.3) < 0.0);
            assert!(shape(c, 0.4) < shape(c, 0.6), "monotonic");
        }
        let mid = |c| shape(c, 0.5);
        assert!(
            mid(Curve::Progressive) < mid(Curve::Linear)
                && mid(Curve::Linear) < mid(Curve::Degressive)
        );
    }

    #[test]
    fn reverse_flips_one_axis() {
        let mut s = CapSettings::default();
        s.axes[0].reversed = true;
        assert_eq!(s.apply([0.5, 0.5, 0.0, 0.0, 0.0, 0.0])[..2], [-0.5, 0.5]);
    }

    #[test]
    fn speed_scales() {
        let mut s = CapSettings::default();
        s.axes[0].full_speed = 0.2;
        s.scale = SpeedScale::PerMetre;
        assert!(
            (s.mm_per_s(0, 1000.0) - 200.0).abs() < 1e-3,
            "0.2 m/s at 1 m"
        );
        assert!(
            (s.mm_per_s(0, 500.0) - 100.0).abs() < 1e-3,
            "half at half the distance"
        );
        s.scale = SpeedScale::Absolute;
        assert_eq!(s.mm_per_s(0, 500.0), s.mm_per_s(0, 5000.0));
        assert!((s.mm_per_s(0, 1.0) - 200.0).abs() < 1e-3);
    }

    #[test]
    fn default_mapping_moves_the_camera_like_the_cap() {
        let s = CapSettings {
            scale: SpeedScale::Absolute,
            ..Default::default()
        };
        // Device reports: X right +, Y towards you +, Z down +.
        let lift = s.motion([0.0, 0.0, -1.0, 0.0, 0.0, 0.0], 1000.0, 0.1);
        assert!(
            (lift.slide.y - 50.0).abs() < 1e-3 && lift.forward == 0.0,
            "lifting moves up 0.5 m/s × 0.1 s"
        );
        assert!(lift.lift > 0.9);
        let away = s.motion([0.0, -1.0, 0.0, 0.0, 0.0, 0.0], 1000.0, 0.1);
        assert!(
            (away.forward - 100.0).abs() < 1e-3 && away.slide == Vec2::ZERO,
            "pushing away moves forward"
        );
        assert!((away.walk.y - 1.0).abs() < 1e-6, "walks forward at 1 m/s");
        let right = s.motion([1.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1000.0, 0.1);
        assert!(right.slide.x > 0.0);
        let twist = s.motion([0.0, 0.0, 0.0, 0.0, 0.0, 1.0], 1000.0, 0.1);
        assert!((twist.yaw - 143f32.to_radians() * 0.1).abs() < 1e-5 && twist.pitch == 0.0);
    }

    #[test]
    fn axes_can_be_remapped_and_share_an_action() {
        let mut s = CapSettings::default();
        s.axes[2] = AxisSettings {
            action: Action::Yaw,
            reversed: false,
            full_speed: 90.0,
            curve: Curve::Linear,
        };
        s.axes[5].action = Action::Yaw;
        let m = s.motion([0.0, 0.0, -1.0, 0.0, 0.0, 1.0], 1000.0, 1.0);
        assert_eq!(m.slide, Vec2::ZERO, "Z no longer moves");
        assert!(
            (m.yaw - (90f32 + 143.0).to_radians()).abs() < 1e-4,
            "Z and Rz add up"
        );
        s.axes[5].action = Action::None;
        assert!((s.motion([0.0; 6], 1000.0, 1.0).yaw).abs() < 1e-9);
    }

    #[test]
    fn serde_round_trip() {
        let mut s = CapSettings::default();
        s.axes[4] = AxisSettings {
            action: Action::None,
            reversed: true,
            full_speed: 30.0,
            curve: Curve::Degressive,
        };
        let back: CapSettings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
        assert!(serde_json::from_str::<CapSettings>("{\"axes\": 3}").is_err());
    }

    #[test]
    fn sanitized_replaces_nonfinite_and_clamps_out_of_range_speeds() {
        let mut s = CapSettings::default();
        s.axes[0].full_speed = f32::NAN;
        s.axes[1].full_speed = f32::INFINITY;
        s.axes[2].full_speed = -5.0;
        s.axes[3].full_speed = f32::NEG_INFINITY;
        s.axes[4].full_speed = 9999.0;
        s.axes[5].full_speed = 0.0;
        let clean = s.sanitized();
        assert_eq!(clean.axes[0].full_speed, Action::MoveRight.default_speed());
        assert_eq!(
            clean.axes[1].full_speed,
            Action::MoveForward.default_speed()
        );
        assert_eq!(clean.axes[2].full_speed, 0.001);
        assert_eq!(clean.axes[3].full_speed, Action::Pitch.default_speed());
        assert_eq!(clean.axes[4].full_speed, 720.0);
        assert_eq!(clean.axes[5].full_speed, 1.0);
        assert!(clean.axes.iter().all(|a| a.full_speed.is_finite()));
    }
}
