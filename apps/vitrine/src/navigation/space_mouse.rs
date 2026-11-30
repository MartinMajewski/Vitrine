//! 3D mouse (3Dconnexion SpaceMouse or any HID multi-axis controller): a background reader and the
//! mapping of its six axes onto the camera modes. Device axes: X right, Y towards the user, Z down,
//! and right-handed rotations about them. The mapping is object mode: the model follows the cap.

use glam::{Quat, Vec2, Vec3};
use hidapi::{HidApi, HidDevice};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use vitrine_physics::PlayerInput;
use vitrine_space_mouse::{Descriptor, FULL_SCALE, Layout, Report};

/// Share of full deflection ignored: a released cap rarely reads exactly zero.
const DEAD_ZONE: f32 = 0.06;
/// Lifting the cap past this share of full deflection jumps in game mode.
const LIFT_TO_JUMP: f32 = 0.5;
/// How often to look for a device while none is open.
const RETRY_AFTER: Duration = Duration::from_secs(2);

/// Button bits in [`MouseState::pressed`] (3Dconnexion's button 1 and 2).
pub const LEFT: u32 = 1;
pub const RIGHT: u32 = 2;

enum Event {
    Connected,
    Report(Report),
    Gone,
}

#[derive(Clone, Copy, Default)]
pub struct MouseState {
    pub connected: bool,
    /// Device X, Y, Z, -1..1 after the dead zone.
    pub translation: Vec3,
    /// Device Rx, Ry, Rz, -1..1 after the dead zone.
    pub rotation: Vec3,
    /// Buttons that went down since the last poll.
    pub pressed: u32,
}

pub struct SpaceMouse {
    events: Receiver<Event>,
    raw: [i16; 6],
    buttons: u32,
    connected: bool,
}

impl SpaceMouse {
    /// Connects to the 3Dconnexion driver, or reads the HID device directly when the driver isn't
    /// there; `wake` asks the UI for a frame when something arrives.
    pub fn start(wake: impl Fn() + Send + Sync + 'static) -> Self {
        let (tx, events) = channel();
        let wake = Arc::new(wake);
        // 3DxWare opens the device exclusively while it runs (a direct open fails with "exclusive
        // access"), so its client API comes first.
        let (driver_tx, driver_wake) = (tx.clone(), wake.clone());
        let sink = move |event: vitrine_3dx_client::Event| {
            let event = match event {
                vitrine_3dx_client::Event::DeviceAdded => Event::Connected,
                vitrine_3dx_client::Event::DeviceRemoved => Event::Gone,
                vitrine_3dx_client::Event::Axes {
                    translation: t,
                    rotation: r,
                } => Event::Report(Report {
                    axes: [t[0], t[1], t[2], r[0], r[1], r[2]].map(Some),
                    buttons: None,
                }),
                vitrine_3dx_client::Event::Buttons(down) => Event::Report(Report {
                    axes: [None; 6],
                    buttons: Some(down),
                }),
            };
            let _ = driver_tx.send(event);
            driver_wake();
        };
        let (hid_tx, hid_wake) = (tx.clone(), wake.clone());
        let without_driver = move |result: Result<(), vitrine_3dx_client::Error>| {
            if result.is_err() {
                read_hid(hid_tx, move || hid_wake());
            }
        };
        if vitrine_3dx_client::start("Vitrine", sink, without_driver).is_err() {
            read_hid(tx, move || wake());
        }
        Self {
            events,
            raw: [0; 6],
            buttons: 0,
            connected: false,
        }
    }

    pub fn poll(&mut self) -> MouseState {
        let mut pressed = 0;
        for event in self.events.try_iter() {
            match event {
                Event::Connected => self.connected = true,
                Event::Gone => {
                    self.connected = false;
                    self.raw = [0; 6];
                    self.buttons = 0;
                }
                Event::Report(report) => {
                    // The driver may not announce a cap that was connected before Vitrine started.
                    self.connected = true;
                    // Translation and rotation may come in separate reports: keep what this one lacks.
                    for (value, new) in self.raw.iter_mut().zip(report.axes) {
                        if let Some(new) = new {
                            *value = new;
                        }
                    }
                    if let Some(down) = report.buttons {
                        pressed |= down & !self.buttons;
                        self.buttons = down;
                    }
                }
            }
        }
        let a = self.raw.map(dead_zone);
        MouseState {
            connected: self.connected,
            translation: Vec3::new(a[0], a[1], a[2]),
            rotation: Vec3::new(a[3], a[4], a[5]),
            pressed,
        }
    }
}

/// Starts the HID reader thread. No thread just means no 3D mouse, like no device.
fn read_hid(tx: Sender<Event>, wake: impl Fn() + Send + 'static) {
    let _ = std::thread::Builder::new()
        .name("space-mouse".into())
        .spawn(move || read(&tx, wake));
}

/// Unregisters from the 3Dconnexion driver. Call when the app quits: the driver keeps a stale
/// client otherwise, and the next launch gets nothing until the cap is reconnected.
pub fn shutdown() {
    vitrine_3dx_client::stop();
}

/// Reader thread: opens the first multi-axis controller, sends its reports, and looks again every
/// few seconds while there is none. Errors (no device, no permission) are never shown.
/// shortcut: reads one device; follow the one in use (as SolidCraft does) if two get plugged in.
fn read(tx: &Sender<Event>, wake: impl Fn()) {
    let Ok(mut api) = HidApi::new() else {
        return;
    };
    let send = |event| {
        let sent = tx.send(event).is_ok();
        wake();
        sent
    };
    let mut report = [0_u8; 4097];
    loop {
        if let Some((device, layout)) = open(&mut api) {
            if !send(Event::Connected) {
                return;
            }
            while let Ok(size) = device.read_timeout(&mut report, 500) {
                if let Some(decoded) = report.get(..size).and_then(|r| layout.decode(r))
                    && !send(Event::Report(decoded))
                {
                    return;
                }
            }
            if !send(Event::Gone) {
                return;
            }
        }
        std::thread::sleep(RETRY_AFTER);
    }
}

fn open(api: &mut HidApi) -> Option<(HidDevice, Layout)> {
    api.refresh_devices().ok()?;
    // Generic Desktop / Multi-axis Controller: the motion interface of any 3D mouse.
    api.device_list()
        .filter(|info| info.usage_page() == 0x01 && info.usage() == 0x08)
        .find_map(|info| {
            let device = info.open_device(api).ok()?;
            let mut descriptor = [0_u8; hidapi::MAX_REPORT_DESCRIPTOR_SIZE];
            let layout = match device.get_report_descriptor(&mut descriptor) {
                Ok(size @ 1..) => Descriptor::parse(descriptor.get(..size)?).layout(),
                // 3Dconnexion (and Logitech's SpaceNavigator) without a readable descriptor.
                _ if matches!(info.vendor_id(), 0x046d | 0x256f) => Some(Layout::default()),
                _ => None,
            }?;
            Some((device, layout))
        })
}

/// A raw axis as -1..1 with the dead zone cut out, so motion starts from 0 at its edge.
fn dead_zone(raw: i16) -> f32 {
    let v = (f32::from(raw) / f32::from(FULL_SCALE)).clamp(-1.0, 1.0);
    v.signum() * ((v.abs() - DEAD_ZONE) / (1.0 - DEAD_ZONE)).max(0.0)
}

/// Orbit and turntable: camera slide (view right/up) and dolly in scene millimetres for one frame.
/// `mm_per_s` is each translation axis' full-deflection speed. Sliding right or away moves the
/// model right or up (the camera the other way); pushing down zooms in.
pub fn pan_zoom(t: Vec3, mm_per_s: Vec3, dt: f32) -> (Vec2, f32) {
    (
        Vec2::new(-t.x * mm_per_s.x, t.y * mm_per_s.y) * dt,
        t.z * mm_per_s.z * dt,
    )
}

/// Orbit: the model turns as the cap does, roll included. Device to camera axes: X → X,
/// Y (towards the user) → Z (towards the viewer), Z (down) → −Y; the camera turns the other way.
/// `rad_per_s` is each rotation axis' full-deflection speed.
pub fn orbit_turn(orientation: Quat, r: Vec3, rad_per_s: Vec3, dt: f32) -> Quat {
    let r = r * rad_per_s * dt;
    let model = Vec3::new(r.x, -r.z, r.y);
    (orientation * Quat::from_scaled_axis(-model)).normalize()
}

/// Turntable: yaw and pitch change. Twist turns the model around Z, tilting towards you shows its top.
pub fn turntable_turn(r: Vec3, rad_per_s: Vec3, dt: f32) -> (f32, f32) {
    (r.z * rad_per_s.z * dt, r.x * rad_per_s.x * dt)
}

/// Game: look delta in radians (x turns right, y looks down), like the mouse. Twist turns, tilting
/// towards you looks up.
pub fn game_look(r: Vec3, rad_per_s: Vec3, dt: f32) -> Vec2 {
    Vec2::new(r.z * rad_per_s.z, -r.x * rad_per_s.x) * dt
}

/// Game: slide to walk, lift the cap to jump. `mps` are the X and Y axes' full-deflection speeds of
/// a full-size person; the physics scales them to the walker.
pub fn game_walk(t: Vec3, mps: Vec2) -> PlayerInput {
    let top = mps.x.max(mps.y).max(1e-6);
    PlayerInput {
        forward: -t.y * mps.y / top,
        right: t.x * mps.x / top,
        run: false,
        jump: t.z < -LIFT_TO_JUMP,
        speed_mps: (t.x != 0.0 || t.y != 0.0).then_some(top),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_zone_cuts_rest_and_keeps_full_scale() {
        assert_eq!(dead_zone(0), 0.0);
        assert_eq!(dead_zone(20), 0.0);
        assert_eq!(dead_zone(-20), 0.0);
        assert_eq!(dead_zone(350), 1.0);
        assert_eq!(dead_zone(-350), -1.0);
        assert_eq!(dead_zone(i16::MAX), 1.0);
        assert!(dead_zone(25) > 0.0 && dead_zone(25) < 0.02);
    }

    #[test]
    fn pan_and_zoom_follow_the_cap() {
        let speeds = Vec3::new(100.0, 100.0, 200.0);
        let (slide, dolly) = pan_zoom(Vec3::new(1.0, -1.0, 0.5), speeds, 0.1);
        assert_eq!(
            slide,
            Vec2::new(-10.0, -10.0),
            "camera slides left and down: the model moves right and up"
        );
        assert_eq!(dolly, 10.0, "push down zooms in, 200 mm/s × 0.5 × 0.1 s");
        assert_eq!(
            pan_zoom(Vec3::ONE, speeds, 0.2).0,
            pan_zoom(Vec3::ONE, speeds, 0.1).0 * 2.0
        );
    }

    #[test]
    fn orbit_twist_turns_about_screen_up_and_roll_keeps_the_view_axis() {
        assert_eq!(
            orbit_turn(Quat::IDENTITY, Vec3::ZERO, Vec3::splat(2.5), 0.1),
            Quat::IDENTITY
        );
        // Twisting clockwise turns the model's front left: the eye goes right, up stays up.
        let twist = orbit_turn(Quat::IDENTITY, Vec3::Z, Vec3::splat(2.5), 0.1);
        assert!((twist * Vec3::Z).x > 0.0);
        assert!((twist * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-6));
        // Rolling changes up on screen but not where the camera looks.
        let roll = orbit_turn(Quat::IDENTITY, Vec3::Y, Vec3::splat(2.5), 0.1);
        assert!((roll * Vec3::Z).abs_diff_eq(Vec3::Z, 1e-6));
        assert!(!(roll * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-3));
        // Tilting towards you shows the top: the eye goes up.
        assert!((orbit_turn(Quat::IDENTITY, Vec3::X, Vec3::splat(2.5), 0.1) * Vec3::Z).y > 0.0);
    }

    #[test]
    fn turntable_and_game_turn_from_twist_and_tilt() {
        let (yaw, pitch) = turntable_turn(Vec3::new(0.5, 1.0, 1.0), Vec3::splat(2.5), 0.1);
        assert!(yaw > 0.0 && pitch > 0.0);
        assert_eq!(
            turntable_turn(Vec3::Y, Vec3::splat(2.5), 0.1),
            (0.0, 0.0),
            "no roll"
        );
        let look = game_look(Vec3::new(1.0, 0.0, 1.0), Vec3::splat(2.5), 0.1);
        assert!(
            look.x > 0.0 && look.y < 0.0,
            "twist turns right, tilt back looks up"
        );
    }

    #[test]
    fn game_walks_and_jumps_on_a_lift() {
        let walk = game_walk(Vec3::new(0.5, -1.0, 0.0), Vec2::new(1.0, 2.0));
        assert_eq!(
            (walk.forward, walk.right, walk.jump, walk.speed_mps),
            (1.0, 0.25, false, Some(2.0))
        );
        assert_eq!(
            game_walk(Vec3::ZERO, Vec2::ONE).speed_mps,
            None,
            "keyboard speeds when the cap rests"
        );
        assert!(!game_walk(Vec3::new(0.0, 0.0, -0.3), Vec2::ONE).jump);
        assert!(game_walk(Vec3::new(0.0, 0.0, -0.8), Vec2::ONE).jump);
        assert!(
            !game_walk(Vec3::new(0.0, 0.0, 0.8), Vec2::ONE).jump,
            "pushing down is not a jump"
        );
    }
}
