# Implementation Plan: 3D mouse (3Dconnexion)

## Technical Context
hidapi 2.6.7 (macOS backend, `macos-shared-device`, as SolidCraft uses it), std threads and channels, glam.

## Constitution Check
II: the HID report parser is vendored from SolidCraft (`crates/space-mouse/src/descriptor.rs`, MIT OR Apache-2.0) instead of written anew; only it is taken, not the calibration wizard or button tables. One reader thread, one mapping module. III: the vendored parser tests plus dead-zone and mapping tests. Rule 8: licence header kept, `NOTICE` lists it. Pass.

## Structure
- `crates/space-mouse` (`vitrine-space-mouse`) — SolidCraft's `Descriptor::parse` and `Layout::decode`, unchanged but for formatting and the attribution header.
- `apps/vitrine/src/navigation/space_mouse.rs` — background reader (find the multi-axis controller, open it shared, read its descriptor, send decoded reports over a channel, retry every 2 s), `SpaceMouse::poll` (latest axes, buttons pressed this frame), dead zone and the pure mapping functions.
- `apps/vitrine/src/navigation.rs` — applies the mapping per mode; repaint while connected.

## Decisions
- Reader starts on the first frame, off the UI thread: no startup cost, and it can wake egui when a report arrives.
- Shared (non-exclusive) open: 3DxWare keeps the device. shortcut: if 3DxWare ever holds it exclusively, nothing moves; add a 3DxWare framework client (as SolidCraft's `threedx-client`) then.
- macOS access: the hardened runtime has no HID or USB entitlement (`com.apple.security.device.usb` is App Sandbox only, and Vitrine is not sandboxed). Input Monitoring (TCC ListenEvent) guards keyboard-class HID devices; a multi-axis controller interface (usage 0x08) is not one, and there is no Info.plist usage key for it. So `packaging/macos/` is unchanged. A refused open is retried silently.

## Extension: axis settings (User Story 4)
- `apps/vitrine/src/navigation/cap_settings.rs` — `Curve`, `AxisSettings`, `SpeedScale`, `CapSettings` (serde, defaults = previous constants: per-metre, pan 0.5 m/s, zoom 1.0 m/s, 143 °/s); `apply` (reverse + curve) and unit helpers.
- `crates/render/src/camera.rs` — `OrbitCamera::slide(mm)` and `dolly(mm)` so the cap moves in world units instead of screen points.
- `crates/physics` — `PlayerInput::speed_mps` (full-size m/s) scaled by the walker.
- `apps/vitrine/src/settings.rs` — Settings window, 3D mouse table (option A); ⌘, in `main.rs`, gear in `Navigation::mode_pill`; saved with eframe storage.

## Extension: axis actions (User Story 5)
- `cap_settings.rs`: `Action` per axis, `NATURAL` axis directions (X right, Y away, Z up), `motion()` turns six deflections into one frame of camera slide/forward/pitch/yaw/roll plus game walk and lift. The old per-mode mapping functions are gone except `orbit_turn`.
- Settings: Action dropdown; switching between a move and a turn resets the speed. Storage key `cap_settings.v2`.
