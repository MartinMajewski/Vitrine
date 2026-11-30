# Tasks: Plug-in host and STL
- [x] T001 WIT contract `wit/format.wit` (FR-001, FR-002)
- [x] T002 `crates/scene` model + bounds + tests
- [x] T003 `plugins/stl` component (import ASCII/binary, export binary)
- [x] T004 `crates/plugin-host` with build.rs embedding, sandbox limits (FR-003, FR-004)
- [x] T005 Host tests: import fixture, round-trip, malformed, unknown extension (SC-002, SC-003)
- [x] T006 Render meshes with depth and flat shading (FR-006)
- [x] T007 App: open/export, drag-and-drop, background thread, errors, framing (US1–3, FR-005)
- [x] T008 Measure 1 M-triangle load (SC-001); bundle; commit

## Results
- 1 M-triangle binary STL import: 150 ms (release, Apple silicon), target < 3 s.
- Found while testing the bundle: hardened runtime killed the app on first plug-in compile → added `packaging/macos/entitlements.plist`.
