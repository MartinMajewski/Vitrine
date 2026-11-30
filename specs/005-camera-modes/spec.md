# Feature Specification: Camera modes, input and physics

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Orbit and turntable (P1)
Martin switches between Orbit (free trackball, may roll over the top) and Turntable (upright, Z stays up, optional slow spin like a display turntable) with the mode pill or keys 1/2. Mouse, arrow keys, +/−, F (frame) and a gamepad (right stick rotate, left stick pan, triggers zoom) all work.

### User Story 2 — Game mode (P1)
Key 3 or the pill puts a first-person figure on the ground in front of the model. WASD walks, Shift runs, Space jumps, the mouse looks around (cursor locked), Esc or the gamepad Start button returns to orbit. The figure is sized to the model (a third of its largest extent, 15 mm–1.8 m) so the model reads like a statue. A minimap (owner's pick "B", 2026-11-30) shows model footprint and player from above; panels stay visible; a crosshair marks the centre.
**Acceptance**: The player cannot walk through the model or fall through the ground; jumping lands again.

### User Story 3 — Gravity (P1)
A model that sits above the ground falls onto it; one below is lifted onto it.

### Edge Cases
- No model loaded: game mode still works on the empty grid.
- No gamepad / no controller support: everything works with mouse and keyboard.
- Huge mesh: collision is built only on first entry to game mode.

## Requirements
- **FR-001** Three modes; switching keeps the view continuous (leaving game mode orbits from where the player looked).
- **FR-002** Speeds, gravity and jump height scale with the player height.
- **FR-003** Player collides with the model's exact triangles and the ground plane.
- **FR-004** Gamepad via the first connected controller.

## Success Criteria
- **SC-001** Game mode keeps 60 fps with a 1 M-triangle model on Apple silicon.
- **SC-002** Physics tests: falling model rests at z = 0; player lands, jumps, lands; walking into a cube stops at its face.

## Assumptions
The model falls straight down without tipping (no rigid-body rotation); a full rigid-body drop can come later.
