# Feature Specification: Focus lock and a pan-free turntable

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Double-click locks the camera on a part (P1)
Selecting a part (single click) no longer moves the orbit pivot. Double-clicking a part frames it (its centre becomes the target, the camera backs off so the whole part fits) and locks the camera onto it: from then on orbiting turns around the part's centre only.
**Acceptance**: after a double-click the part sits in the middle of the view and stays there while orbiting.

### User Story 2 — Unlocking (P1)
Any pan (mouse, gamepad stick, 3D mouse slide), clearing the selection or selecting another part ends the lock. Frame Model (F) and Home also end it. Afterwards the camera orbits about the last pivot as before (017's rule: after a pan, the ground point in the view centre).

### User Story 3 — Turntable only turns (P1)
In Turntable mode panning is off (mouse, gamepad, 3D mouse). Dragging, arrows, gamepad and 3D mouse only rotate the camera around the model's centre; latitude stays between −89° and +89° (upright, never over the pole). Zoom still works.

### Edge Cases
- Double-click on empty space clears the selection (and so any lock).
- Double-click in Turntable selects but does not lock (Turntable always turns about the model centre).
- Opening another model clears the lock.

## Requirements
- **FR-001** Single click: select only; the pivot is unchanged.
- **FR-002** Double click on a part in Orbit mode: frame the part's bounds, lock the pivot on its centre.
- **FR-003** Pan, deselect, another selection, Frame Model, Home, a new model: unlock.
- **FR-004** Turntable: no pan of any kind; target = model centre; rotation and zoom only.

## Success Criteria
- **SC-001** Tests: selecting leaves pivot and camera alone; focusing frames and locks; a pan or another selection unlocks.
- **SC-002** In the app: double-click a kart wheel, orbit → the wheel stays centred; right-drag → unlocked. Turntable: right-drag does nothing.
