# Feature Specification: 3D mouse (3Dconnexion)

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Orbit and turntable with a SpaceMouse (P1)
Martin plugs in a 3Dconnexion SpaceMouse and moves the model with the cap as if holding it (object mode): sliding the cap pans, pushing it down zooms in, tilting and twisting rotate. In Orbit the model turns freely, roll included; in Turntable it stays upright (twist turns it around Z, tilt changes the pitch).

### User Story 2 — Game mode with a SpaceMouse (P2)
In Game mode the cap walks the figure (slide forward/back/left/right), twisting and tilting look around, and the left button or lifting the cap jumps.

### User Story 3 — Buttons (P2)
Left button frames the model (like key F); right button cycles Orbit → Turntable → Game → Orbit.

### Edge Cases
- No device, no driver, or macOS refuses access: the app starts and works as before; nothing is shown.
- Device plugged in or out while the app runs: picked up within about 2 s; unplugging stops all motion.
- 3DxWare installed: the device is opened in shared mode, so the driver keeps working for other apps.
- Cap at rest reports small values: a dead zone keeps the view still.

## Requirements
- **FR-001** Read any HID Multi-axis Controller (Generic Desktop usage 0x08) through its report descriptor; fall back to 3Dconnexion's layout when the descriptor can't be read.
- **FR-002** Mapping, device axes (X right, Y towards the user, Z down; rotations about them), values scaled to −1..1 after the dead zone and by frame time:

  | Device | Orbit | Turntable | Game |
  |---|---|---|---|
  | X (slide right) | pan right | pan right | strafe right |
  | Y (slide away) | pan up | pan up | walk forward |
  | Z (push down) | zoom in | zoom in | lift past 50 %: jump |
  | Rx (tilt) | rotate about screen X | pitch | look up/down |
  | Ry (roll) | roll about view axis | — | — |
  | Rz (twist) | rotate about screen up | yaw around Z | turn left/right |
  | Button 1 (left) | frame | frame | jump |
  | Button 2 (right) | next mode | next mode | next mode |
- **FR-003** Dead zone 6 % of full deflection; speeds match the gamepad (pan 600 pt/s, zoom 900 pt/s, rotate 2.5 rad/s at full deflection).
- **FR-004** Repaint continuously while a device is connected.
- **FR-005** The device is opened off the UI thread, after the first frame; startup time is unchanged.

## Success Criteria
- **SC-001** Report parsing tests (vendored from SolidCraft) and mapping/dead-zone unit tests pass.
- **SC-002** The bundled app launches and runs without a device and without new crash reports.

## Assumptions
- Translation x/y pan and z zooms (owner's request), not 3DxWare's default (pull/push zooms, lift pans up/down).
- No calibration wizard, per-axis settings or 3DxWare profile reading; SolidCraft's calibration code is not vendored.
