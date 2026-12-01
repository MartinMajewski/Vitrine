# Feature Specification: Save and Save As

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Save writes back to the open file (P1)
Martin opens a model, changes its Up Axis and picks File › Save (⌘S). The model is written over the file it came from, same name, same format. Related files (OBJ's `.mtl`, textures) follow 018's rule: ask once before replacing files with different content.
**Acceptance**: after Save, reopening the file shows the change.

### User Story 2 — Save As picks a name and a format (P1)
File › Save As… (⇧⌘S) opens the save dialog (today's Export) where name and format are chosen. After it succeeds, the saved file becomes the open document, so a later Save writes there.

### Edge Cases
- No model open: Save and Save As are disabled.
- A job is running: both do nothing (as Export today).
- Writing fails: the error shows in the Scene panel and the open document stays the old path.

## Requirements
- **FR-001** File menu: "Save" ⌘S and "Save As…" ⇧⌘S replace "Export…".
- **FR-002** Save exports with the plug-in for the open file's extension to the open file's path, no dialog.
- **FR-003** A successful Save As makes the new path the open document (name in the Scene panel, target of Save).
- **FR-004** Settings › Shortcuts lists ⌘S Save and ⇧⌘S Save As.

## Success Criteria
- **SC-001** In the app: Up Axis +Y on a sample, ⌘S, reopen → reoriented.
- **SC-002** Save As to `.stl`, then ⌘S writes the `.stl`, not the original.

## Assumptions
- No "edited" dot or close-without-saving prompt; Vitrine has no document model beyond the open file.
- Save rewrites through the exporter, so data the format plug-in does not read (e.g. glTF animations) is lost, as with Export today.
