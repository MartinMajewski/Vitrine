# Tasks: OBJ, 3MF and glTF plug-ins
- [x] T001 Contract: `read-related-file` import in `wit/format.wit` (FR-002)
- [x] T002 Host: `import(bytes, file_name, base_dir)`, `read_related` with traversal/symlink/size checks; app call site passes `path.parent()` (FR-003)
- [x] T003 Host tests: `../x`, `/etc/hosts`, escaping symlink → none; file inside → bytes (SC-002)
- [x] T004 `plugins/obj`: tobj import + MTL + map_Kd, geometry export (FR-004)
- [x] T005 `plugins/3mf`: zip + quick-xml import (unit, components, build, colours), export (FR-005)
- [x] T006 `plugins/gltf`: GLB/.gltf import (buffers, nodes, PBR, textures, colours, Y→Z), GLB export (FR-006)
- [x] T007 Add plug-ins to `plugins/Cargo.toml`
- [x] T008 Host tests per format: fixtures, round trips, malformed input (SC-001, SC-003)
- [x] T009 fmt, clippy, tests (workspace and `plugins/`); commit

## Results
- Plug-in sizes (release wasm): OBJ 182 KB, 3MF 449 KB, glTF 535 KB.
- All crates built for wasm32-wasip2 as planned; no substitutes needed.
- Contract also documents the uv origin (top-left, as glTF); OBJ flips v on import and export.
