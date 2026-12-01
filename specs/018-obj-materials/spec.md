# Feature Specification: OBJ export keeps materials and textures

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Textured OBJ survives export (P1)
Martin opens the textured Mario Kart OBJ, sets Up Axis › +Y, exports as OBJ over the original file and reopens it. Today the textures are gone: the export writes geometry only, no `mtllib`/`usemtl`, no `.mtl`, no images. After this feature the reopened model looks the same as before the export, in its new orientation.
**Acceptance**: Export → reopen keeps each part's material colour and diffuse texture.

### User Story 2 — Nothing is overwritten silently (P1)
The export writes `<name>.mtl` and the texture images next to the chosen `.obj`. When one of those files already exists with different content, Vitrine asks once ("Replace …?") before writing anything; No cancels the export. Files with identical content are rewritten without asking.

### Edge Cases
- A model without materials writes no `.mtl` and no `mtllib` line (as today).
- Textures from other formats (glTF, 3MF) with no usable file name get `<name>_<n>.<ext>` from their image type.
- Material names with spaces or duplicates are made unique and space-free for MTL.
- A plug-in may only write plain file names beside the chosen file: no folders, `..`, hidden names, or the main file's own name; otherwise the export fails with an error.

## Requirements
- **FR-001** The plug-in contract lets an export return related files (name + bytes) next to the main file, and passes the target file name to the plug-in. Contract version 0.2.0.
- **FR-002** The OBJ exporter writes `mtllib`, a `usemtl` per mesh with a material, a `.mtl` (Kd, d, map_Kd) and the diffuse texture images.
- **FR-003** The host validates related file names (FR edge case) before anything is written.
- **FR-004** Existing related files with different content are only replaced after confirmation.

## Success Criteria
- **SC-001** Test: OBJ with MTL + texture → export → import from the written folder gives the same material colour, the same texture bytes and the same UVs.
- **SC-002** Test: the host rejects related names with `/`, `..`, a leading dot, or the main file's name.
- **SC-003** In the app: the Mario Kart sample, Up Axis +Y, export over itself, reopen → textured.

## Assumptions
- Only the diffuse colour and texture go to MTL; normal/roughness/emissive maps are not written (the OBJ importer reads only diffuse).
- No third-party plug-ins exist yet, so the contract change breaks nobody; old plug-ins fail to load with a message.
