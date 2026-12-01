# Feature Specification: Up-vector context menu

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Stand a model up (P1)
A model whose file uses +Y as up arrives lying on its side. Martin right-clicks it in the viewport (or right-clicks the model's root row in the Scene tree) and picks Up Axis › +Y. The model turns so its +Y points up and drops onto the grid. Reset Orientation returns it to the file's orientation.
**Acceptance**: After Up Axis › +Y, the file's +Y axis points up; exporting and reopening keeps the new orientation (owner's decision, 2026-12-01).

### Edge Cases
- Choices are absolute: they always refer to the file's own axes, so picking +Y twice changes nothing more.
- Selection, hidden and ghosted parts survive a reorientation.
- Right-click on empty space: no menu.

## Requirements
- **FR-001** Up Axis › +X, −X, +Y, −Y, +Z, −Z and Reset Orientation, in the viewport (right-click on a part) and on the tree's root rows.
- **FR-002** The rotation is applied to the scene's root transforms, so Export writes it.

## Success Criteria
- **SC-001** Unit test: reorienting to +Y maps a point on the file's +Y onto +Z; triangles and validity are unchanged.
