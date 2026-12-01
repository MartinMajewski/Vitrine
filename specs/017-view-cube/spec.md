# Feature 017: View cube and orbit focus

Status: Ready. Approved design: UI polish plan, 2026-12-01.

## Requirements
- FR-001: Lower-left orientation cube, word-labelled faces and token-coloured XYZ arrows. Click faces, edges and corners to select all 26 directions, retaining target and distance. Hover highlights the hit zone.
- FR-002: Home restores origin and default orientation, retaining zoom. Cube actions pause Turntable spin and preserve selection.
- FR-003: Orbit around selected placement bounds centre without moving the camera on selection; otherwise retain last pivot. All orbit rotation input sources use this pivot.
- FR-004: After pan/slide without selection, retarget along the forward ray to z=0 without changing the image. Skip parallel, behind-eye and degenerate hits.
- FR-005: Cube consumes pointer interactions without picking or moving the scene underneath. Hide in Game mode.

## Acceptance
All 26 snaps are finite and correct. Off-centre pivots retain screen position under rotation. Ground retargeting retains eye and view. Transformed selections follow model fall offsets. Face, edge, corner and miss hit tests pass. Workspace checks pass and bundle is built for owner review.

## Clarifications
- Hide cube in Game mode (owner confirmed).
- Right +X, Front -Y, Top +Z. Pole views use +Y screen-up.
- Immediate snaps, no new dependencies. Native Home menu integration belongs to 016.
