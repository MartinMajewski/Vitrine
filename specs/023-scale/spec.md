# Feature Specification: Scale bar and axis labels

**Feature Branch**: `023-scale`

**Created**: 2026-12-01 (backfilled through `/speckit-specify` on 2026-12-01)

**Status**: Implemented (build 140), awaiting owner approval

**Input**: User description: "Implement a scale indicator in two ways: a scale next to the coordinate indicator that shows a horizontal bar with small vertical bars at each end and a label above the horizontal bar that tells how many units this bar represents according to the current zoom level; text labels along the major x and y axes subdivisions with the current unit. The first 10 divisions show these units in positive direction."

## Clarifications

### Session 2026-12-01

- Q: Should the grid's major spacing (and the axis labels) follow the zoom? → A: Yes; round spacing that keeps the labelled lines around the viewed model.
- Q: How should lengths be written? → A: Millimetres below 1 m, metres from 1 m.
- Q: How should the scale bar relate to the zoom-following grid? → A: Independent: the bar keeps its own round length; both are round numbers but may differ.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Scale bar (Priority: P1)

Next to the X/Y/Z indicator in the bottom-left corner, a horizontal bar with a short vertical tick at each end shows, in a label above it, the real length the bar covers at the current zoom. Zooming changes the label and the bar's width; the length is always a round number (1, 2 or 5 times a power of ten).

**Why this priority**: The owner needs to judge sizes at a glance; models arrive in unknown units.

**Independent Test**: Zoom in and out: the number shrinks and grows, the bar stays readable.

**Acceptance Scenarios**:

1. **Given** a model on screen, **Then** a bar with end ticks and a length label sits right of the axis indicator.
2. **Given** the owner zooms in, **Then** the label shows a smaller round length and the bar stays between about 50 and 125 points wide.

---

### User Story 2 - Lengths along the axes (Priority: P1)

The first ten major grid lines along the positive X and Y axes carry their distance from the origin in the axis colour. The major grid spacing follows the zoom: it is a round length (1, 2 or 5 × 10ⁿ) chosen so that the ten labelled lines sit around the viewed area, and the minor lines divide it by ten; the labels follow the same spacing.

**Why this priority**: Reading positions on the ground relates the model to real distances.

**Independent Test**: Look along the +X axis: ten labels at increasing distances.

**Acceptance Scenarios**:

1. **Given** the default view, **Then** labels appear at the first ten major lines on +X and +Y.
3. **Given** a 2 mm model framed on screen, **Then** the labelled lines sit next to the model (e.g. 0.5 mm apart), not near the horizon.
2. **Given** labels that would overlap on screen, **Then** the later one is skipped; labels behind the camera or off-screen are not drawn.

### Edge Cases

- Game mode hides the bar and the labels, like the cube and axes; the grid keeps the spacing it had when Game mode started.
- The bar measures at the depth of the point the camera orbits around (nearer objects look bigger in perspective).
- The bar's length and the grid's major spacing are chosen independently and may differ (e.g. bar 20 mm, grid lines 50 mm apart).
- A model without a unit (e.g. OBJ) is read as millimetres; the bar then shows millimetre lengths.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The scale bar MUST show the largest round length (1, 2 or 5 × 10ⁿ) not wider than 125 points at the current zoom, with end ticks and its length above.
- **FR-002**: Lengths MUST be written in millimetres below 1 m and in metres from 1 m (e.g. "0.2 mm", "500 mm", "1 m", "20 m").
- **FR-005**: The major grid spacing MUST be a round length (1, 2 or 5 × 10ⁿ) that follows the zoom so that the first ten major lines cover roughly the viewed area; minor lines MUST divide it by ten.
- **FR-003**: The first ten major grid lines along +X and +Y MUST be labelled with their distance from the origin in the axis colours; overlapping labels MUST be skipped.
- **FR-004**: Both MUST be hidden in Game mode.

### Key Entities

- **Length**: a distance in millimetres, written with its unit.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: At every zoom level the bar's label matches the bar's on-screen length within 1 %.
- **SC-002**: The bar's width stays between 50 and 125 points.
- **SC-003**: No two axis labels overlap on screen.

## Assumptions

- The world unit is the millimetre.
- The grid spacing changes in steps (1 → 2 → 5 → 10 …) while zooming; a small jump of the grid at a step is acceptable.
- Labels use the existing small UI type size; no new settings.
