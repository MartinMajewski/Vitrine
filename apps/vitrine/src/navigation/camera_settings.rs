//! Persisted camera behavior preferences (`camera_settings.v1`, Feature 031): upright horizontal
//! lock in Free mode, pointer zoom inversion, and zoom/dolly speed multipliers.

use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

pub const SPEED_RANGE: RangeInclusive<f32> = 0.25..=4.0;

fn clamp_speed(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(*SPEED_RANGE.start(), *SPEED_RANGE.end())
    } else {
        1.0
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraSettings {
    pub upright_lock: bool,
    pub zoom_invert: bool,
    pub zoom_speed: f32,
    pub dolly_invert: bool,
    pub dolly_speed: f32,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            upright_lock: true,
            zoom_invert: false,
            zoom_speed: 1.0,
            dolly_invert: false,
            dolly_speed: 1.0,
        }
    }
}

impl CameraSettings {
    /// Returns a copy with speeds clamped to [`SPEED_RANGE`].
    pub fn sanitized(mut self) -> Self {
        self.zoom_speed = clamp_speed(self.zoom_speed);
        self.dolly_speed = clamp_speed(self.dolly_speed);
        self
    }

    pub fn clamped_zoom_speed(&self) -> f32 {
        clamp_speed(self.zoom_speed)
    }

    pub fn clamped_dolly_speed(&self) -> f32 {
        clamp_speed(self.dolly_speed)
    }

    /// Scales pointer scroll and pinch zoom delta, applying [`Self::zoom_invert`].
    pub fn scale_pointer_zoom(&self, delta: f32) -> f32 {
        let signed = if self.zoom_invert { -delta } else { delta };
        signed * self.clamped_zoom_speed()
    }

    /// Scales keyboard `+`/`−` zoom delta without reversing semantic zoom in/out.
    pub fn scale_key_zoom(&self, delta: f32) -> f32 {
        delta * self.clamped_zoom_speed()
    }

    /// Scales 3D mouse forward dolly distance in mm, applying [`Self::dolly_invert`].
    pub fn scale_dolly(&self, forward_mm: f32) -> f32 {
        let signed = if self.dolly_invert {
            -forward_mm
        } else {
            forward_mm
        };
        signed * self.clamped_dolly_speed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_enable_upright_lock_and_unit_speeds() {
        let s = CameraSettings::default();
        assert!(s.upright_lock);
        assert!(!s.zoom_invert);
        assert_eq!(s.zoom_speed, 1.0);
        assert!(!s.dolly_invert);
        assert_eq!(s.dolly_speed, 1.0);
    }

    #[test]
    fn serde_round_trip_and_partial_json_fallback() {
        let custom = CameraSettings {
            upright_lock: false,
            zoom_invert: true,
            zoom_speed: 2.5,
            dolly_invert: true,
            dolly_speed: 0.5,
        };
        let json = serde_json::to_string(&custom).unwrap();
        let restored: CameraSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, custom);

        let empty: CameraSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, CameraSettings::default());

        let partial: CameraSettings = serde_json::from_str(r#"{"zoom_invert":true}"#).unwrap();
        assert!(partial.upright_lock);
        assert!(partial.zoom_invert);
        assert_eq!(partial.zoom_speed, 1.0);
        assert!(!partial.dolly_invert);
        assert_eq!(partial.dolly_speed, 1.0);
    }

    #[test]
    fn clamping_and_zoom_dolly_scaling() {
        let low = CameraSettings {
            zoom_speed: 0.01,
            dolly_speed: -2.0,
            ..Default::default()
        };
        assert_eq!(low.clamped_zoom_speed(), 0.25);
        assert_eq!(low.clamped_dolly_speed(), 0.25);
        assert_eq!(
            low.sanitized(),
            CameraSettings {
                zoom_speed: 0.25,
                dolly_speed: 0.25,
                ..Default::default()
            }
        );

        let high = CameraSettings {
            zoom_invert: true,
            zoom_speed: 99.0,
            dolly_invert: true,
            dolly_speed: 12.0,
            ..Default::default()
        };
        assert_eq!(high.clamped_zoom_speed(), 4.0);
        assert_eq!(high.clamped_dolly_speed(), 4.0);
        assert_eq!(high.scale_pointer_zoom(10.0), -40.0);
        assert_eq!(
            high.scale_key_zoom(10.0),
            40.0,
            "keyboard zoom stays semantic"
        );
        assert_eq!(high.scale_dolly(25.0), -100.0);

        let non_finite = CameraSettings {
            zoom_speed: f32::NAN,
            dolly_speed: f32::INFINITY,
            ..Default::default()
        };
        assert_eq!(non_finite.clamped_zoom_speed(), 1.0);
        assert_eq!(non_finite.clamped_dolly_speed(), 1.0);
    }
}
