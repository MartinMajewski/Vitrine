//! Per-axis 3D mouse settings (006, User Story 4): reverse, speed at full deflection and response
//! curve. Axes in device order: X, Y, Z (translation), Rx, Ry, Rz (rotation).

use serde::{Deserialize, Serialize};

pub const AXIS_NAMES: [&str; 6] = ["Pan X", "Pan Y", "Zoom Z", "Tilt Rx", "Roll Ry", "Twist Rz"];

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
    pub reversed: bool,
    /// At full deflection: m/s for X, Y, Z; °/s for Rx, Ry, Rz.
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
    /// Matches the fixed mapping the 3D mouse had before these settings.
    fn default() -> Self {
        let axis = |full_speed| AxisSettings {
            reversed: false,
            full_speed,
            curve: Curve::Linear,
        };
        Self {
            axes: [
                axis(0.5),
                axis(0.5),
                axis(1.0),
                axis(143.0),
                axis(143.0),
                axis(143.0),
            ],
            scale: SpeedScale::PerMetre,
        }
    }
}

impl CapSettings {
    /// Dead-zoned deflections → reversed and shaped, still -1..1 (also drives the live meters).
    pub fn apply(&self, raw: [f32; 6]) -> [f32; 6] {
        std::array::from_fn(|i| {
            let a = &self.axes[i];
            shape(a.curve, if a.reversed { -raw[i] } else { raw[i] })
        })
    }

    /// Full-deflection speed of translation axis `i` in scene millimetres per second.
    pub fn mm_per_s(&self, i: usize, camera_distance_mm: f32) -> f32 {
        let mps = self.axes[i].full_speed;
        match self.scale {
            SpeedScale::Absolute => mps * 1000.0,
            // m/s at 1 m, so mm/s = m/s × 1000 × (distance in m) = m/s × distance in mm.
            SpeedScale::PerMetre => mps * camera_distance_mm,
        }
    }

    /// Full-deflection speed of rotation axis `i` (3..6) in rad/s.
    pub fn rad_per_s(&self, i: usize) -> f32 {
        self.axes[i].full_speed.to_radians()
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
        assert!((s.rad_per_s(5) - 143f32.to_radians()).abs() < 1e-6);
    }

    #[test]
    fn serde_round_trip() {
        let mut s = CapSettings::default();
        s.axes[4] = AxisSettings {
            reversed: true,
            full_speed: 30.0,
            curve: Curve::Degressive,
        };
        let back: CapSettings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
        assert!(serde_json::from_str::<CapSettings>("{\"axes\": 3}").is_err());
    }
}
