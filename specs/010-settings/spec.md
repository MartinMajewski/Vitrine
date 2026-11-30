# Feature Specification: Settings — plug-ins, statistics, shortcuts

**Created**: 2026-11-30 | **Status**: Ready (scope trimmed with the owner, 2026-11-30)

## User Scenarios & Testing

### User Story 1 — Plug-ins (P1)
Settings has a "Plug-ins" section listing every format plug-in (built-in and imported): name, version, file extensions, whether it imports and exports, and an on/off switch. A disabled plug-in no longer opens or saves its formats and leaves the Open and Export dialogs. "Import plug-in…" picks a `.wasm` component; Vitrine checks it compiles and answers `info`, refuses an id that is already installed, and copies it to `~/Library/Application Support/Vitrine/plugins/`, from where it loads on every launch.

### User Story 2 — Statistics (P2)
A "Show statistics" switch adds to the corner readout: frame time, triangles, vertices, parts and textures of the open model.

### User Story 3 — Shortcuts (P3)
Settings lists the keyboard shortcuts (read-only).

### Edge Cases
- An imported file that is not a valid plug-in: a readable error, nothing copied.
- A plug-in in the folder that fails to load at launch: skipped, named in the Plug-ins section.
- Disabling every plug-in for a format: opening it says no plug-in opens it.

## Requirements
- **FR-001** Imported plug-ins run in the same sandbox as built-ins.
- **FR-002** Enabled/disabled state and the statistics switch persist.

## Success Criteria
- **SC-001** Tests: a disabled plug-in is not used for import or export; importing a valid component adds it, a duplicate id and garbage are refused.

## Assumptions
No shortcut editor (owner agreed: list only). Removing an imported plug-in = delete its file (the section shows the folder).
