//! Game controllers through gilrs. The first connected pad drives the camera.

use gilrs::{Axis, Button, Gilrs};
use glam::Vec2;

const DEADZONE: f32 = 0.15;

#[derive(Clone, Copy, Default)]
pub struct PadState {
    pub connected: bool,
    /// Left stick, y up.
    pub left: Vec2,
    /// Right stick, y up.
    pub right: Vec2,
    /// Right trigger minus left trigger, -1..1.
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

    pub fn poll(&mut self) -> PadState {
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
        let stick = |x: Axis, y: Axis| {
            let v = Vec2::new(pad.value(x), pad.value(y));
            if v.length() < DEADZONE { Vec2::ZERO } else { v }
        };
        let trigger = |b: Button| pad.button_data(b).map_or(0.0, |d| d.value());
        state.connected = true;
        state.left = stick(Axis::LeftStickX, Axis::LeftStickY);
        state.right = stick(Axis::RightStickX, Axis::RightStickY);
        state.zoom = trigger(Button::RightTrigger2) - trigger(Button::LeftTrigger2);
        state.run = pad.is_pressed(Button::LeftThumb) || pad.is_pressed(Button::LeftTrigger);
        state
    }
}
