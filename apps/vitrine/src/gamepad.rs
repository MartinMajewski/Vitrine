//! Game controllers through gilrs. The first connected pad drives the camera.

use gilrs::{Axis, Button, Gilrs};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

pub const SPEED_RANGE: RangeInclusive<f32> = 0.25..=4.0;
pub const DEADZONE_RANGE: RangeInclusive<f32> = 0.05..=0.50;
const DEFAULT_DEADZONE: f32 = 0.15;

fn clamp_speed(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(*SPEED_RANGE.start(), *SPEED_RANGE.end())
    } else {
        1.0
    }
}

fn clamp_deadzone(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(*DEADZONE_RANGE.start(), *DEADZONE_RANGE.end())
    } else {
        DEFAULT_DEADZONE
    }
}

/// Persisted gamepad mapping, inversion, sensitivity, and deadzone preferences (`gamepad_settings.v1`).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GamepadSettings {
    pub swap_sticks: bool,
    pub invert_rotate_x: bool,
    pub invert_rotate_y: bool,
    pub invert_pan_x: bool,
    pub invert_pan_y: bool,
    pub invert_zoom: bool,
    pub rotate_speed: f32,
    pub pan_speed: f32,
    pub zoom_speed: f32,
    pub deadzone: f32,
}

impl Default for GamepadSettings {
    fn default() -> Self {
        Self {
            swap_sticks: false,
            invert_rotate_x: false,
            invert_rotate_y: false,
            invert_pan_x: false,
            invert_pan_y: false,
            invert_zoom: false,
            rotate_speed: 1.0,
            pan_speed: 1.0,
            zoom_speed: 1.0,
            deadzone: DEFAULT_DEADZONE,
        }
    }
}

impl GamepadSettings {
    /// Returns a copy with speeds and deadzone clamped to their valid ranges.
    pub fn sanitized(mut self) -> Self {
        self.rotate_speed = clamp_speed(self.rotate_speed);
        self.pan_speed = clamp_speed(self.pan_speed);
        self.zoom_speed = clamp_speed(self.zoom_speed);
        self.deadzone = clamp_deadzone(self.deadzone);
        self
    }

    /// Maps raw physical `(left_stick, right_stick, trigger_zoom)` into `(pan_left, rotate_right, zoom)`
    /// after radial deadzone filtering, stick swapping, axis inversions, and sensitivity multipliers.
    pub fn apply(&self, raw_left: Vec2, raw_right: Vec2, raw_zoom: f32) -> (Vec2, Vec2, f32) {
        let dz = clamp_deadzone(self.deadzone);
        let filter = |v: Vec2| if v.length() < dz { Vec2::ZERO } else { v };
        let left = filter(raw_left);
        let right = filter(raw_right);
        let (mut pan, mut rotate) = if self.swap_sticks {
            (right, left)
        } else {
            (left, right)
        };
        if self.invert_pan_x {
            pan.x = -pan.x;
        }
        if self.invert_pan_y {
            pan.y = -pan.y;
        }
        pan *= clamp_speed(self.pan_speed);

        if self.invert_rotate_x {
            rotate.x = -rotate.x;
        }
        if self.invert_rotate_y {
            rotate.y = -rotate.y;
        }
        rotate *= clamp_speed(self.rotate_speed);

        let mut zoom = if self.invert_zoom {
            -raw_zoom
        } else {
            raw_zoom
        };
        zoom *= clamp_speed(self.zoom_speed);
        (pan, rotate, zoom)
    }
}

#[derive(Clone, Copy, Default)]
pub struct PadState {
    pub connected: bool,
    /// Pan / walk stick (left stick by default), y up.
    pub left: Vec2,
    /// Rotate / look stick (right stick by default), y up.
    pub right: Vec2,
    /// Trigger zoom (right minus left by default), scaled by [`GamepadSettings`].
    pub zoom: f32,
    pub run: bool,
    /// South button (A / Cross) went down this frame.
    pub jump_pressed: bool,
    /// Start / Menu went down this frame.
    pub menu_pressed: bool,
}

pub struct Gamepads(Option<Gilrs>);

impl Gamepads {
    pub fn new() -> Self {
        // No controller support on this machine is not an error worth showing.
        Self(Gilrs::new().ok())
    }

    pub fn poll(&mut self, settings: &GamepadSettings) -> PadState {
        let Some(gilrs) = &mut self.0 else {
            return PadState::default();
        };
        let mut state = PadState::default();
        while let Some(event) = gilrs.next_event() {
            match event.event {
                gilrs::EventType::ButtonPressed(Button::South, _) => state.jump_pressed = true,
                gilrs::EventType::ButtonPressed(Button::Start, _) => state.menu_pressed = true,
                _ => {}
            }
        }
        let Some((_, pad)) = gilrs.gamepads().find(|(_, p)| p.is_connected()) else {
            return state;
        };
        let raw_left = Vec2::new(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY));
        let raw_right = Vec2::new(pad.value(Axis::RightStickX), pad.value(Axis::RightStickY));
        let trigger = |b: Button| pad.button_data(b).map_or(0.0, |d| d.value());
        let raw_zoom = trigger(Button::RightTrigger2) - trigger(Button::LeftTrigger2);
        let (left, right, zoom) = settings.apply(raw_left, raw_right, raw_zoom);
        state.connected = true;
        state.left = left;
        state.right = right;
        state.zoom = zoom;
        state.run = pad.is_pressed(Button::LeftThumb) || pad.is_pressed(Button::LeftTrigger);
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_partial_serde_round_trip() {
        let d = GamepadSettings::default();
        assert!(!d.swap_sticks);
        assert!(!d.invert_rotate_x && !d.invert_rotate_y);
        assert!(!d.invert_pan_x && !d.invert_pan_y);
        assert!(!d.invert_zoom);
        assert_eq!((d.rotate_speed, d.pan_speed, d.zoom_speed), (1.0, 1.0, 1.0));
        assert!((d.deadzone - 0.15).abs() < 1e-6);

        let custom = GamepadSettings {
            swap_sticks: true,
            invert_rotate_x: true,
            invert_rotate_y: false,
            invert_pan_x: false,
            invert_pan_y: true,
            invert_zoom: true,
            rotate_speed: 1.75,
            pan_speed: 0.5,
            zoom_speed: 3.0,
            deadzone: 0.25,
        };
        let json = serde_json::to_string(&custom).unwrap();
        assert_eq!(
            serde_json::from_str::<GamepadSettings>(&json).unwrap(),
            custom
        );
        assert_eq!(
            serde_json::from_str::<GamepadSettings>("{}").unwrap(),
            GamepadSettings::default()
        );
        let partial: GamepadSettings = serde_json::from_str(r#"{"swap_sticks":true}"#).unwrap();
        assert!(partial.swap_sticks);
        assert_eq!(partial.rotate_speed, 1.0);
        assert!((partial.deadzone - 0.15).abs() < 1e-6);
    }

    #[test]
    fn deadzone_filters_and_clamps_to_valid_bounds() {
        let s = GamepadSettings::default();
        assert_eq!(
            s.apply(Vec2::new(0.10, 0.10), Vec2::new(0.0, 0.149), 0.0),
            (Vec2::ZERO, Vec2::ZERO, 0.0),
            "below 0.15 radial deadzone reads zero"
        );
        let (l, r, _) = s.apply(Vec2::new(0.2, 0.0), Vec2::new(0.0, -0.3), 0.0);
        assert!(l.abs_diff_eq(Vec2::new(0.2, 0.0), 1e-6));
        assert!(r.abs_diff_eq(Vec2::new(0.0, -0.3), 1e-6));

        // Deadzone clamps into 0.05..=0.50.
        let low = GamepadSettings {
            deadzone: 0.0,
            ..Default::default()
        };
        assert_eq!(
            low.apply(Vec2::new(0.04, 0.0), Vec2::ZERO, 0.0).0,
            Vec2::ZERO
        );
        assert!(low.apply(Vec2::new(0.06, 0.0), Vec2::ZERO, 0.0).0.x > 0.0);

        let high = GamepadSettings {
            deadzone: 0.95,
            ..Default::default()
        };
        assert_eq!(
            high.apply(Vec2::new(0.49, 0.0), Vec2::ZERO, 0.0).0,
            Vec2::ZERO
        );
        assert!(high.apply(Vec2::new(0.55, 0.0), Vec2::ZERO, 0.0).0.x > 0.0);
    }

    #[test]
    fn swap_sticks_inversions_and_speeds_compose() {
        let s = GamepadSettings {
            swap_sticks: true,
            invert_rotate_x: true,
            invert_rotate_y: true,
            invert_pan_x: true,
            invert_pan_y: false,
            invert_zoom: true,
            rotate_speed: 2.0,
            pan_speed: 0.5,
            zoom_speed: 10.0, // clamps to 4.0
            deadzone: 0.1,
        };
        let (pan, rotate, zoom) = s.apply(Vec2::new(0.4, -0.6), Vec2::new(-0.8, 0.5), 0.25);
        // Swapped: pan comes from raw_right (-0.8, 0.5), invert_pan_x -> (0.8, 0.5), * 0.5 -> (0.4, 0.25).
        assert!(pan.abs_diff_eq(Vec2::new(0.4, 0.25), 1e-6));
        // Swapped: rotate comes from raw_left (0.4, -0.6), invert X&Y -> (-0.4, 0.6), * 2.0 -> (-0.8, 1.2).
        assert!(rotate.abs_diff_eq(Vec2::new(-0.8, 1.2), 1e-6));
        // Zoom inverted and clamped to 4.0: -0.25 * 4.0 = -1.0.
        assert!((zoom - -1.0).abs() < 1e-6);

        let sanitized = s.sanitized();
        assert_eq!(sanitized.zoom_speed, 4.0);
    }
}
