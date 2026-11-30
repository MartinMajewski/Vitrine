# Feature Specification: Selection with show, hide and ghost

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Pick a part (P1)
Martin clicks a part in the viewport (Orbit or Turntable). It is tinted with the selection colour and its row is highlighted in the Scene tree, with its preview card. Clicking empty space clears the selection.

### User Story 2 — Show, hide, ghost (P1)
Every part row and every node row in the Scene tree has an eye toggle (shown / hidden) and a ghost toggle (owner's pick "C", 2026-11-30). A node's toggles apply to every part under it. Hidden parts are not drawn and cast no shadow. Ghosted parts are drawn see-through, cast no shadow and let clicks pass through to what is behind.

### Edge Cases
- A mesh used by several nodes (instanced chair legs): each placement is selected and toggled on its own.
- Opening another model clears selection and visibility.
- Game mode: no picking.

## Requirements
- **FR-001** Picking is a CPU ray–triangle test against the visible, non-ghosted parts; the nearest hit wins.
- **FR-002** A part is identified by its node and mesh (placement), not by mesh alone.
- **FR-003** Selection colour from the design token `viewport.selection`.

## Success Criteria
- **SC-001** Unit tests: the nearest part is picked; a hidden or ghosted part in front is skipped; a miss selects nothing.
- **SC-002** GPU test: a hidden part leaves no pixels.

## Assumptions
Model and part only (owner agreed): face and vertex selection are a follow-up if wanted.
