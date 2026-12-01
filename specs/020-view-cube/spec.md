# Feature Specification: View cube overhaul

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — A real chamfered cube (P1)
The cube is a solid with bevelled edges and one flat triangular chamfer per corner (its normal points straight away from the cube's centre), instead of three small triangles per corner lying on the faces.
**Acceptance**: each corner shows as one triangle; clicking it puts the camera at 45° latitude and 45° longitude in that octant (e.g. top-front-right: eye direction (½, −½, √½)), looking at the target.

### User Story 2 — Labels lie on the faces (P1)
FRONT, BACK, LEFT, RIGHT, TOP, BOTTOM are drawn flat on their faces and turn and foreshorten with the cube, instead of upright billboard text. A face seen almost edge-on hides its label.

### User Story 3 — Cube top right, axes stay bottom left (P1)
The cube moves to the top-right corner of the viewport; the X/Y/Z axis indicator stays in the bottom-left corner on its own, so they no longer overlap. The Look panel moves down on the right, below the cube (temporary until the in-scene menu overhaul).

### Edge Cases
- Faces and bevels keep today's clicks: face → looks along that axis; edge bevel → 45° between its two faces.
- Hover highlight, Home button and tooltips stay.
- Game mode still hides cube and axes.

## Requirements
- **FR-001** Cube geometry: 6 face squares, 12 edge bevels, 8 corner triangles of a convex chamfered cube; only faces turned towards the viewer are drawn and hit.
- **FR-002** Corner click direction = (±½, ±½, ±√½).
- **FR-003** Face labels are textured text mapped onto the face plane, reading upright from the usual view (Bottom reads with Front at the top).
- **FR-004** Cube at the top right, axis indicator at the bottom left, Look panel below the cube.

## Success Criteria
- **SC-001** Tests: every face, edge and corner is hit at the cube's centre when looking along its normal; a corner click yields 45°/45°.
- **SC-002** In the app: cube and axes no longer overlap; labels lie on the faces.
