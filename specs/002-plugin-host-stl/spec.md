# Feature Specification: Plug-in host and STL

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Open an STL (P1)
Martin opens an STL (ASCII or binary) with Cmd+O, the Open button, or by dropping it on the window. The model appears on the grid, shaded, and the camera frames it.
**Acceptance**: A 1 M-triangle STL loads without freezing the UI (progress shown) and the Scene panel shows file name and triangle count.

### User Story 2 — Export (P1)
Martin exports the loaded scene with Cmd+Shift+S or the Export button; the save dialog offers every format whose plug-in can export (STL now).
**Acceptance**: Exporting and re-opening gives the same triangle count.

### User Story 3 — Bad files don't hurt (P1)
A corrupt or unsupported file shows a readable error in the Scene panel; the app keeps running and the previous model stays.

### Edge Cases
- File with an extension no plug-in claims → "No plug-in opens .xyz files".
- Plug-in panics or runs out of its memory budget → error message, host continues.
- Empty STL (0 triangles) → loads, shows 0 triangles, camera unchanged.

## Requirements
- **FR-001** All format code runs in sandboxed WASM components implementing `wit/format.wit` (`vitrine:format@0.1.0`). The core never parses a format.
- **FR-002** The contract carries a node tree, meshes (positions, optional normals, colours, UVs, indices), PBR materials, encoded textures and the scene's unit, Z-up. It is complete enough for OBJ, 3MF and glTF (feature 003) without a breaking change.
- **FR-003** Plug-ins get no filesystem, network or environment; memory is capped at 2 GiB per call.
- **FR-004** Built-in plug-ins are compiled to WASM and embedded in the app.
- **FR-005** Loading and exporting run off the UI thread.
- **FR-006** Meshes render shaded (flat normals) with depth; full lighting comes in 007.

## Success Criteria
- **SC-001** 1 M-triangle binary STL opens in under 3 s on Apple silicon.
- **SC-002** Round-trip import → export → import keeps triangle count.
- **SC-003** Malformed input never crashes the app.

## Assumptions
STL has no unit; millimetres are assumed. One scene at a time (opening replaces it).
