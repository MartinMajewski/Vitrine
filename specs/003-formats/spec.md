# Feature Specification: OBJ, 3MF and glTF plug-ins

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Open OBJ with its materials (P1)
Martin opens an `.obj`. Its `.mtl` and the textures it names, lying next to it, are picked up: diffuse colours and the diffuse texture show on the model.
**Acceptance**: An OBJ + MTL + PNG folder opens with the MTL colour and the PNG bytes on the material.

### User Story 2 — Open 3MF (P1)
Martin opens a `.3mf` from a slicer or Meshy. Units, component and build transforms and per-triangle colours (base materials, colour groups) are kept.
**Acceptance**: A 1 cm cube in a centimetre-unit 3MF measures 10 mm; components land where their transforms put them; colour groups appear as vertex colours.

### User Story 3 — Open glTF / GLB (P1)
Martin opens a `.glb` or `.gltf` (buffers embedded, as data URIs or as files next to it). The node tree, PBR material factors, all textures, vertex colours, normals and UVs arrive; glTF's Y-up becomes Vitrine's Z-up.

### User Story 4 — Export to OBJ, 3MF, GLB (P2)
The Export dialog offers OBJ, 3MF and GLB alongside STL.
**Acceptance**: import → export → import keeps the triangle count for every format.

### Edge Cases
- Missing MTL or texture next to the file → model opens without them.
- A file references `../secret`, an absolute path, or a symlink leaving the folder → treated as missing.
- Malformed OBJ/3MF/glTF → readable error, host keeps working.

## Requirements
- **FR-001** OBJ, 3MF and glTF/GLB are plug-ins implementing `wit/format.wit`; the core parses nothing.
- **FR-002** The contract gains one host function, `read-related-file(name) -> option<list<u8>>`, so a plug-in can read files beside the opened one. Version stays 0.1.0 (no third-party plug-ins exist yet).
- **FR-003** `read-related-file` only serves relative names inside the opened file's folder: absolute paths, `..` components and symlinks resolving outside the folder return none; each read is capped at 512 MiB; without a folder (export, bytes-only import) it returns none.
- **FR-004** OBJ import: triangulated, normals and UVs kept, MTL diffuse colour and `map_Kd` texture; unit millimetres. OBJ export: geometry only.
- **FR-005** 3MF import: `unit`, objects with meshes and components, build items, base materials and colour groups; thumbnail ignored. 3MF export: one object per mesh, world transform baked, unit millimetre.
- **FR-006** glTF import: GLB and .gltf, buffers from GLB blob, data URI or related file; node hierarchy; PBR metallic-roughness with every texture slot; COLOR_0, NORMAL, TEXCOORD_0; Y-up → Z-up; metres. glTF export: GLB with nodes, meshes, material factors and embedded textures, Z-up → Y-up.

## Success Criteria
- **SC-001** Round-trip import → export → import keeps the triangle count for OBJ, 3MF and GLB.
- **SC-002** Path traversal attempts (`../x`, `/etc/hosts`, escaping symlink) never return file bytes.
- **SC-003** Malformed input in any format never crashes the host.

## Assumptions
OBJ has no unit; millimetres are assumed (as for STL). MTL export needs multi-file export and is out of scope.
