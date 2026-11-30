# Feature Specification: Materials and display modes

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Textured models (P1)
Models show their materials: base colour, metallic-roughness, normal, occlusion and emissive maps, vertex colours, smooth vertex normals where the file has them, alpha mask and alpha blend.
**Acceptance**: The OBJ fixture's cube shows its red texture instead of the brown material colour.

### User Story 2 — Display modes (P1)
A Display row at the top of the Look panel switches between Textured, Colours only (material and vertex colours, no maps) and Wireframe. Wireframe has "Hide back edges" (back-face culling on) and, unticked, shows every edge.

### Edge Cases
- Texture that can't be decoded: the part falls back to its material colour.
- Normal map without vertex normals or UVs: ignored.
- GPU without line drawing: the Wireframe button is disabled with a reason.

## Requirements
- **FR-001** Textures decode off the UI thread with mipmaps; colour maps sampled as sRGB, data maps linear.
- **FR-002** Normal maps use a per-pixel tangent frame (the contract carries no tangents).
- **FR-003** Shading stays two-sided (many STL files have inconsistent winding).

## Success Criteria
- **SC-001** GPU tests: a checker texture appears in Textured and not in Colours only; wireframe with culling draws fewer edge pixels than without.

## Assumptions
Clearcoat, transmission and sheen are not in the plug-in contract (0.1); they need a contract change and are out of scope.
