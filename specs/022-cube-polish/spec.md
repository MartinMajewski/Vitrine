# Feature Specification: Clean view cube and camera flights

**Feature Branch**: `022-cube-polish`

**Created**: 2026-12-01 (backfilled through `/speckit-specify` on 2026-12-01)

**Status**: Implemented (build 134), awaiting owner approval

**Input**: User description: "The cube shows odd lines while rotating. It looks glitchy. Remove them and clean the cube up. Moreover, make transitions smooth (let the camera fly into position)." (with two screenshots of stray lines around the cube)

## Clarifications

### Session 2026-12-01

- Q: Which look should the cleaned-up cube have? → A: Shaded by facing, thin borders only around the six labelled faces (chosen from three previews).
- Q: How long should a camera flight take? → A: 0.4 s, eased in and out.
- Q: When macOS Reduce motion is on, should camera flights still animate? → A: No; the camera jumps straight to the target view.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A clean cube while rotating (Priority: P1)

While the view turns, the cube shows no stray lines, spikes or flickering seams; it looks like one clean solid. The parts of the cube stay distinguishable by shading: the more a part faces the viewer, the lighter it is; only the six labelled faces have a thin border.

**Why this priority**: The owner reported the cube as glitchy; it is permanently on screen.

**Independent Test**: Orbit slowly through views where edges and corners turn edge-on: no lines appear outside the cube's outline.

**Acceptance Scenarios**:

1. **Given** any view, **When** the owner orbits, **Then** no line or spike extends beyond the cube's outline.
2. **Given** any view, **Then** no seams flicker between neighbouring parts of the cube.
3. **Given** a part of the cube turned almost edge-on, **Then** it is not drawn.

---

### User Story 2 - The camera flies into position (Priority: P1)

Clicking a face, edge or corner of the cube, Home, Frame Model (F, menu or 3D-mouse button) and a double-click focus move the camera smoothly to the new view over 0.4 seconds, easing in and out, instead of jumping.

**Why this priority**: Jumps lose the owner's sense of where they are looking from.

**Independent Test**: Click a cube corner: the view glides there and ends exactly on the 45°/45° view.

**Acceptance Scenarios**:

1. **Given** any view, **When** the owner clicks a cube zone, Home or F, **Then** the camera moves smoothly and ends exactly at the target view.
2. **Given** a flight in progress, **When** the owner drags, scrolls, uses the arrow keys or the 3D mouse, **Then** the flight stops where the camera is and the owner's input takes over.
3. **Given** a flight in progress, **When** another cube click arrives, **Then** the camera flies on from where it is to the new target.

### Edge Cases

- Opening a model frames it at once, without a flight from the previous model's view.
- In Turntable mode the camera keeps looking at the model centre during a flight.
- A flight in Game mode is not possible (the cube is hidden there).
- With macOS Reduce motion on, every flight is replaced by an instant jump to the same target view.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The cube MUST NOT show lines, spikes or seams outside or between its parts in any view.
- **FR-002**: Parts of the cube turned almost edge-on MUST NOT be drawn.
- **FR-003**: The cube's parts MUST be shaded by how much they face the viewer, with thin borders only around the six labelled faces.
- **FR-004**: Cube clicks, Home, Frame Model and double-click focus MUST move the camera to the target over 0.4 s with ease-in/ease-out and end exactly on it.
- **FR-005**: Dragging, scrolling, arrow keys or 3D-mouse movement during a flight MUST stop it at the current view.
- **FR-006**: Opening a model MUST frame it without a flight.
- **FR-007**: When the system's Reduce motion setting is on, camera moves of FR-004 MUST jump directly to the target instead of flying.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: During a full 360° orbit, 0 frames show a line outside the cube's outline.
- **SC-002**: Every flight ends within 0.01° and 0.1 mm of its target view.
- **SC-003**: A flight is interrupted within one frame of the owner's input.

## Assumptions

- Smoothness means an ease-in/ease-out motion; no settings for speed are added.
- The flight applies only to the orbit camera (Orbit and Turntable).
