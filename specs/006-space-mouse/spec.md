# Feature Specification: 3D mouse (3Dconnexion)

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Orbit and turntable with a SpaceMouse (P1)
Martin plugs in a 3Dconnexion SpaceMouse and moves the model with the cap as if holding it (object mode): sliding the cap pans, pushing it down zooms in, tilting and twisting rotate. In Orbit the model turns freely, roll included; in Turntable it stays upright (twist turns it around Z, tilt changes the pitch).

### User Story 2 — Game mode with a SpaceMouse (P2)
In Game mode the cap walks the figure (slide forward/back/left/right), twisting and tilting look around, and the left button or lifting the cap jumps.

### User Story 3 — Buttons (P2)
Left button frames the model (like key F); right button cycles Orbit → Turntable → Game → Orbit.

### User Story 4 — Axis settings (P1, added 2026-11-30)
Martin opens Settings (⌘, or the gear at the end of the mode pill) and tunes the cap in a "3D mouse" section laid out as a table (owner's pick "A"): one row per axis (Pan X, Pan Y, Zoom Z, Tilt Rx, Roll Ry, Twist Rz) with a live deflection bar, a Reverse tick, the speed at full deflection and a Linear / Progressive / Degressive curve. A switch above the table picks the speed scale; a small graph shows the three curves.
**Acceptance**: Reversing Pan X makes the model move the other way; a progressive curve moves slower near the centre and the same at full deflection; settings survive a relaunch.

### User Story 5 — Axis actions (P1, added 2026-11-30)
In the 3D mouse table, an Action dropdown per physical axis picks what the axis does: Move right, Move up, Move forward (camera along its local right, up and forward vectors), Pitch, Yaw, Roll, or None. Defaults: X → Move right, Y → Move forward (pushing the cap away moves the camera forward), Z → Move up (lifting the cap moves the camera up), Rx → Pitch, Ry → Roll, Rz → Yaw.
**Acceptance**: Lifting the cap raises the camera; pushing it away moves the camera forward; choosing Yaw for Z turns the view instead.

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

- **FR-010** Each axis can be reversed on its own.
- **FR-011** Translation sensitivity is the speed at full deflection in m/s (one unit = one metre; the scene is millimetres internally, so the UI also shows mm/s); rotation sensitivity in °/s.
- **FR-012** Speed scale: *Absolute* (the m/s value is the world speed) or *Per metre of distance* (the value is the speed with the camera 1 m from its target, proportional to distance).
- **FR-013** Curves on the dead-zoned deflection x (sign kept): linear y = x, progressive y = x², degressive y = √x.
- **FR-014** Game mode: translation m/s is a full-size person's speed; the walker, sized to the model, moves proportionally.
- **FR-015** Settings persist across launches; missing or unreadable values fall back to defaults that match the previous fixed behaviour.

- **FR-016** Each physical axis maps to one action; several axes may share an action (their motion adds up). The speed unit follows the action (m/s for moves, °/s for turns); switching between a move and a turn resets that axis' speed to the action's default.
- **FR-017** Moves are camera-relative: in Orbit and Turntable, Move right/up slides the camera, Move forward dollies towards the target; in Game, Move right/forward walks and Move up jumps when lifted past half deflection. Roll does nothing in Turntable and Game.
- **FR-018** Settings saved before actions existed are not migrated: they fall back to the new defaults once.

## Success Criteria
- **SC-001** Report parsing tests (vendored from SolidCraft) and mapping/dead-zone unit tests pass.
- **SC-002** The bundled app launches and runs without a device and without new crash reports.

- **SC-003** Unit tests: curve shapes, reverse, both speed scales, camera slide/dolly distances, walker speed scaling, settings round trip.

## Assumptions
- Translation x/y pan and z zooms (owner's request), not 3DxWare's default (pull/push zooms, lift pans up/down).
- No calibration wizard or 3DxWare profile reading (per-axis settings were added as User Story 4); SolidCraft's calibration code is not vendored.
