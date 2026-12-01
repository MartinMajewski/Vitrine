# Feature Specification: Grid from below

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Look up at a model (P1)
Martin moves the camera below the grid plane and looks up at the model. Today the opaque ground hides it. Now, from below, the ground surface disappears, the grid lines stay faintly visible, and the model shows through.
**Acceptance**: With the camera under z = 0 looking up at a part, the part is drawn.

### Edge Cases
- Camera exactly on the plane: treated as above (ground drawn).
- Game mode never goes below the ground (physics), so it is unaffected.

## Requirements
- **FR-001** Below the plane: no ground surface, grid lines at half strength, no ground depth, no ambient occlusion from the ground.
- **FR-002** Above the plane: unchanged.

## Success Criteria
- **SC-001** GPU test: from below, the cube's pixels differ from an empty scene; from above, existing tests still pass.
