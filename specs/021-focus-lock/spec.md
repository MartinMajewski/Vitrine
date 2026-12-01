# Feature Specification: Focus lock and a pan-free turntable

**Feature Branch**: `021-focus-lock`

**Created**: 2026-12-01 (backfilled through `/speckit-specify` on 2026-12-01)

**Status**: Implemented (build 129, camera flights added in 022), awaiting owner approval

**Input**: User description: "Camera rotation works but rotating around a selected object is not noticeable. Selecting an object does not automatically lock the camera's focal point to it. Double-clicking an object does lock the focal point onto the midpoint of the object and moves the camera so that the object is framed. From thereon the camera is locked onto that object and can orbit only around it. A pan, deselection, or selecting another object unlocks the focal point again. Turntable should deactivate the pan feature. Manual camera movements result in rotating the camera around the midpoint only. Longitudinal movements between +90° and -90° are possible."

## Clarifications

### Session 2026-12-01

- Q: Which midpoint should the turntable turn around? → A: The centre of the whole model.
- Q: What should a double-click on a part do in Turntable mode? → A: Select only; no lock.
- Q: Should the screen show that the camera is locked on a part? → A: Yes, a small crosshair (pivot marker) at the locked part's centre, chosen from three previews.
- Q: Should switching camera mode end a lock? → A: Yes; any mode change unlocks (found by /speckit-analyze).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Double-click locks the camera on a part (Priority: P1)

Clicking a part only selects it; the camera does not move and keeps orbiting where it did. Double-clicking a part frames it (its centre moves to the middle of the view and the camera backs off until the whole part fits) and locks the camera onto it: from then on, orbiting turns around that part's centre only.

**Why this priority**: The owner could not tell the camera was turning around a selected part; an explicit, visible lock replaces the hidden behaviour.

**Independent Test**: Double-click a kart wheel and orbit: the wheel stays in the middle of the view.

**Acceptance Scenarios**:

1. **Given** a model in Orbit mode, **When** the owner clicks a part once, **Then** it is selected and the camera does not move.
2. **Given** a model in Orbit mode, **When** the owner double-clicks a part, **Then** the part is centred and fully in view, and later orbiting keeps it centred.
3. **Given** a double-click on empty space, **Then** the selection is cleared and nothing is locked.
4. **Given** a locked part, **Then** a small crosshair marks the part's centre in the viewport; it disappears when the lock ends.

---

### User Story 2 - Unlocking the camera (Priority: P1)

The lock ends when the owner pans, clears the selection, or selects another part; Frame Model (F) and Home also end it, and so do opening another model and switching camera mode. Afterwards orbiting continues around the last point the camera turned around (after a pan: the ground point in the middle of the view).

**Why this priority**: Without a clear way out, the lock would trap the camera.

**Independent Test**: Lock on a part, right-drag to pan: orbiting no longer keeps the part centred.

**Acceptance Scenarios**:

1. **Given** a locked part, **When** the owner pans (mouse, gamepad stick or 3D mouse), **Then** the lock ends.
2. **Given** a locked part, **When** the owner clicks another part or empty space, **Then** the lock ends.
3. **Given** a locked part, **When** the owner presses F, clicks Home or opens a model, **Then** the lock ends.

---

### User Story 3 - Turntable only turns (Priority: P1)

In Turntable mode there is no panning at all, by mouse, gamepad or 3D mouse. Every manual movement rotates the camera around the centre of the whole model. Looking up and down stops just short of straight above and straight below, so the view never flips. Zooming still works.

**Why this priority**: Turntable is for presenting a model; an accidental pan pushed it off-centre.

**Independent Test**: In Turntable, right-drag: nothing moves; left-drag: the model turns in place.

**Acceptance Scenarios**:

1. **Given** Turntable mode, **When** the owner right-drags or middle-drags, **Then** the view does not move.
2. **Given** Turntable mode, **When** the owner drags vertically far up or down, **Then** the view stops just short of straight above or below and stays upright.
3. **Given** Turntable mode, **When** the owner double-clicks a part, **Then** the part is selected but not locked; the turntable keeps turning around the model's centre.

### Edge Cases

- Double-clicking a part hidden or ghosted in the tree: the click passes through it (it cannot be picked), as for single clicks.
- Switching from a locked Orbit view to another mode ends the lock; the turntable turns around the model's centre, and back in Orbit the camera orbits around where it then looks.
- A part that is a single point or flat still frames to a sensible minimum distance.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A single click on a part MUST select it without moving the camera or changing what it orbits around.
- **FR-002**: A double-click on a part in Orbit mode MUST centre and frame the part and lock orbiting onto the part's centre.
- **FR-003**: Panning, clearing the selection, selecting another part, Frame Model, Home, opening a model and switching camera mode MUST end the lock.
- **FR-004**: In Turntable mode, panning by mouse, gamepad and 3D mouse MUST have no effect; manual movements MUST only rotate around the centre of the whole model; zoom MUST still work.
- **FR-006**: A double-click on a part in Turntable mode MUST only select it (no lock, no framing).
- **FR-007**: While a lock is active, a small crosshair MUST mark the locked part's centre in the viewport; it MUST disappear when the lock ends.
- **FR-005**: In Turntable mode, the view MUST stay upright, with looking up and down limited to just under ±90°.

### Key Entities

- **Focus lock**: the part the camera is locked on and that part's centre; exists only after a double-click and until one of the FR-003 events.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After a double-click, the part's centre stays within 1 % of the view's centre during a full 360° orbit.
- **SC-005**: The crosshair is visible in 100 % of frames while locked and in none after unlocking.
- **SC-002**: After a single click, the camera position is unchanged (0 movement).
- **SC-003**: In Turntable mode, 10 seconds of right-dragging moves the view by 0 pixels.
- **SC-004**: In Turntable mode, the view's elevation never exceeds ±89°.

## Assumptions

- "Between +90° and −90°" is met with a ±89° limit, because at exactly ±90° the screen's up direction is undefined.
- Zoom (scroll, pinch, +/−) is not panning and stays available in Turntable.
- Smooth camera movement for the framing is covered by 022.
