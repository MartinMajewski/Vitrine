# Feature Specification: Scale bar and axis labels

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Scale bar (P1)
Next to the X/Y/Z indicator in the bottom-left corner sits a horizontal bar with a short vertical tick at each end and a label above it, e.g. "50 mm": the length the bar covers at the current zoom. Zooming changes the label and the bar's width; the length is always a round 1, 2 or 5 × 10ⁿ.
**Acceptance**: zooming in shrinks the number; the bar's on-screen width stays between about 50 and 125 points.

### User Story 2 — Labels on the axes (P1)
The first ten major grid lines (every 100 mm) are labelled along the positive X and Y axes on the ground: 100 mm … 900 mm, 1 m. Labels follow the view in perspective and use the axis colours.

### Edge Cases
- Labels that would overlap the previous label on screen (zoomed out, or the axis seen end-on) are skipped; labels behind the camera or outside the viewport are not drawn.
- Game mode hides both, like the cube and axes.
- The scale bar measures at the orbit target's depth (perspective: nearer things are bigger).

## Requirements
- **FR-001** Scale bar: length = largest 1/2/5 × 10ⁿ mm not wider than 125 points at the target distance; label above.
- **FR-002** Lengths read in mm below 1 m and in m from 1 m (e.g. "0.5 mm", "200 mm", "1 m", "20 m").
- **FR-003** Axis labels at 100 … 1000 mm on +X and +Y, colour from the axis tokens, overlap-skipped.

## Success Criteria
- **SC-001** Tests: round lengths and formatting.
- **SC-002** In the app: bar beside the axes, labels along the axes.

## Assumptions
- The world unit is the millimetre (as the grid); the major grid is fixed at 100 mm.
