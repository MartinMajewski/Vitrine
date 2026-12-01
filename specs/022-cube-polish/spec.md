# Feature Specification: Clean view cube and camera flights

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — No stray lines on the cube (P1)
While the cube turns, bevels and corners seen almost edge-on drew as outlined slivers with spikes and streaks. The cube draws clean: polygons turned nearly away are not drawn, the parts are told apart by shading instead of outlines on every polygon, and only the face squares keep a thin border.
**Acceptance**: rotating the view shows no lines outside the cube's shape and no flicker along its edges.

### User Story 2 — The camera flies into position (P1)
Clicking a cube face, edge or corner, Home, Frame Model (F, menu, 3D mouse button) and a double-click focus no longer jump: the camera moves there smoothly in about 0.4 s. Dragging, scrolling or another jump during a flight takes over from where the camera is.

### Edge Cases
- Opening a model still frames it at once (no flight from the previous model).
- In Turntable the target stays on the model centre during a flight.

## Requirements
- **FR-001** Polygons with a facing below 0.05 are skipped; fills are shaded by facing; borders only on face squares.
- **FR-002** Cube actions, Home, Frame Model and focus fly over 0.4 s (eased); orientation slerps, target and distance interpolate.
- **FR-003** User input during a flight cancels it at the current pose.

## Success Criteria
- **SC-001** Tests: a flight ends exactly at the goal; the goal is set at once; input cancels.
- **SC-002** In the app: no stray lines while orbiting; cube clicks glide.
