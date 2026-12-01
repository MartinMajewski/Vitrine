# Feature Specification: View cube overhaul

**Feature Branch**: `020-view-cube`

**Created**: 2026-12-01 (backfilled through `/speckit-specify` on 2026-12-01)

**Status**: Implemented (build 129, polished in 022), awaiting owner approval

**Input**: User description: "View cube needs to be overhauled completely. Corners should not consist of three triangles but one chamfer (one triangle, with its reversed normal vector pointing towards the cube's midpoint). A click on that corner positions the camera exactly on a 45° latitude 45° longitude position on the corresponding quadrant looking at the origin. The cube's position needs to be moved to the top right corner, as it clashes with the coordinate system indicator. For this the Look menu needs to be moved out of the way (in-scene menu overhaul later; just move it for the moment). The labels (front, back, left, right, top, bottom) need to be textures instead of billboard text, or lay flat on the cube's sides."

## Clarifications

### Session 2026-12-01

- Q: When a corner is clicked, should the camera look at the world origin or at its current orbit point? → A: The current orbit point, like face and edge clicks ("looking at the origin" in the request meant the view's centre).
- Q: Where should the Look panel go so it doesn't overlap the cube? → A: Right edge, directly below the cube (chosen from four previews).
- Q: How should the face labels be written? → A: All caps (FRONT, BACK, LEFT, RIGHT, TOP, BOTTOM), chosen from three previews.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Corners are single chamfers with a 45°/45° view (Priority: P1)

The orientation cube reads as one solid: square faces, bevelled edges, and at each corner one flat triangle facing straight away from the cube's centre. Clicking a corner moves the camera to 45° above the ground plane and 45° between the two side axes of that corner's quadrant, still looking at the point the camera currently orbits around (as face and edge clicks do).

**Why this priority**: The corner views are the owner's main complaint; three small triangles per corner were hard to hit and looked broken.

**Independent Test**: Click the top-front-right corner: the camera is 45° above the ground, halfway between front and right.

**Acceptance Scenarios**:

1. **Given** any view, **When** the owner looks at the cube, **Then** each visible corner shows exactly one triangle.
2. **Given** any view, **When** the owner clicks the top-front-right corner, **Then** the camera's elevation is 45° and its direction lies halfway between the front and right axes.
3. **Given** any view, **When** the owner clicks a face or an edge bevel, **Then** the camera looks straight at that face, or 45° between the two faces of that edge (unchanged behaviour).

---

### User Story 2 - Labels lie flat on the faces (Priority: P1)

FRONT, BACK, LEFT, RIGHT, TOP and BOTTOM are printed on their faces: they turn and foreshorten with the cube instead of floating upright in front of it. A face seen almost edge-on hides its label.

**Why this priority**: Floating labels did not tell which face they belonged to.

**Independent Test**: Orbit slowly: every label stays on its face and reads the right way round.

**Acceptance Scenarios**:

1. **Given** the default view, **Then** the visible labels read left to right and upright on their faces (BOTTOM reads with FRONT at its top edge).
2. **Given** a face turned almost edge-on, **Then** its label is not drawn.
3. **Given** any view, **When** the owner clicks BOTTOM, **Then** the view from below shows FRONT at the top of the screen and the BOTTOM label reads upright.

---

### User Story 3 - Cube top right, nothing overlapping (Priority: P1)

The cube sits in the top-right corner of the viewport. The X/Y/Z axis indicator stays alone in the bottom-left corner. The Look panel moves down on the right edge, directly below the cube; this placement is temporary until the planned in-scene menu overhaul.

**Why this priority**: The cube and the axis indicator overlapped, and the Look panel occupied the cube's new corner.

**Independent Test**: Open a model: cube, axis indicator and Look panel do not overlap at the minimum window size.

**Acceptance Scenarios**:

1. **Given** the window at its minimum size (800 × 500), **Then** the cube, the axis indicator and the Look panel (expanded) do not overlap.

### Edge Cases

- Hover highlight, the Home button and the direction tooltips keep working on the new cube.
- Game mode hides the cube and the axis indicator, as before.
- With the Look panel hidden (View › Look Panel), the cube's corner is unchanged.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The cube MUST show 6 square faces, 12 edge bevels and 8 single-triangle corner chamfers, drawn as one solid; parts turned away from the viewer MUST NOT be drawn or clickable.
- **FR-002**: Clicking a corner MUST place the camera at 45° elevation and 45° azimuth within that corner's octant, keeping the current orbit point as the look-at point.
- **FR-003**: Clicking a face or an edge bevel MUST keep today's behaviour (axis view; 45° between the two faces).
- **FR-004**: Face labels MUST be written in capitals (FRONT, BACK, LEFT, RIGHT, TOP, BOTTOM), MUST lie on their faces, read upright from the usual view, and be hidden when their face is nearly edge-on.
- **FR-005**: The cube MUST sit in the viewport's top-right corner; the axis indicator MUST stay in the bottom-left corner.
- **FR-006**: The Look panel MUST sit on the right edge directly below the cube and MUST NOT overlap it.

### Key Entities

- **Cube zone**: a face, edge bevel or corner chamfer; has the direction the camera takes when clicked and a label (faces only).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 26 zones (6 faces, 12 edges, 8 corners) are clickable from the view that looks straight at them.
- **SC-002**: After a corner click, the camera elevation is 45° ± 0.1° and the azimuth is 45° ± 0.1° from each neighbouring side axis.
- **SC-003**: At the minimum window size, cube, axis indicator and Look panel overlap in 0 pixels.
- **SC-004**: The owner can name the face under the pointer from its printed label in every view where that face is at least half turned towards them.

## Assumptions

- 45° latitude means 45° elevation above the ground plane, so the corner view is not the cube's exact space diagonal (which would be 35.3°).
- Visual polish of the cube (shading, outlines) and camera animation are covered by 022.
- The Look panel's new spot is temporary; no new settings or persistence for its position.
