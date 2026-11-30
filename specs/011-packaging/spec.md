# Feature Specification: Packaging

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — A real Mac app (P1)
Vitrine has its own icon (owner's design, 2026-11-30: a monogram V made of two vectors from one grid point to two others, one ice blue, one red, on the drafting grid).

### User Story 2 — Open from Finder (P1)
STL, OBJ, 3MF, glTF and GLB files offer Vitrine under "Open With"; double-clicking with Vitrine chosen, dropping on the Dock icon or `open -a Vitrine file` opens the model, also when Vitrine was not running. Vitrine registers as an alternate handler so slicers stay the default.

### User Story 3 — Distribution (P1)
`scripts/bundle.sh --dmg` also produces `dist/Vitrine.dmg`. With `VITRINE_SIGN_ID` set, the app (and the DMG) are signed with that Developer ID and a secure timestamp; with `VITRINE_NOTARY_PROFILE` (a `notarytool store-credentials` profile) they are notarized and stapled. Without them: ad-hoc, as now.

## Requirements
- **FR-001** File types: STL `public.standard-tesselated-geometry-format`, OBJ `public.geometry-definition-format`, glTF `org.khronos.gltf`, GLB `org.khronos.glb`, 3MF `com.bambulab.3mf` plus an imported `com.microsoft.3mf` for Macs without Bambu Studio.
- **FR-002** Open-document events are handled before launch finishes (vendored from SolidCraft's `open_documents.rs`).

## Success Criteria
- **SC-001** `open -a dist/Vitrine.app samples/parts.obj` with Vitrine running and not running opens the model.
- **SC-002** `codesign --verify --strict` passes; with a Developer ID, `spctl -a -vv` accepts the notarized app.

## Assumptions
No Developer ID certificate is installed yet, so SC-002's Developer ID half is checked by the owner later.
