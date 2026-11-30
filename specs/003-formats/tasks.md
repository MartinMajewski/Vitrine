# Tasks: OBJ, 3MF and glTF plug-ins
- [ ] T001 Contract: `read-related-file` import in `wit/format.wit` (FR-002)
- [ ] T002 Host: `import(bytes, file_name, base_dir)`, `read_related` with traversal/symlink/size checks; app call site passes `path.parent()` (FR-003)
- [ ] T003 Host tests: `../x`, `/etc/hosts`, escaping symlink → none; file inside → bytes (SC-002)
- [ ] T004 `plugins/obj`: tobj import + MTL + map_Kd, geometry export (FR-004)
- [ ] T005 `plugins/3mf`: zip + quick-xml import (unit, components, build, colours), export (FR-005)
- [ ] T006 `plugins/gltf`: GLB/.gltf import (buffers, nodes, PBR, textures, colours, Y→Z), GLB export (FR-006)
- [ ] T007 Add plug-ins to `plugins/Cargo.toml`
- [ ] T008 Host tests per format: fixtures, round trips, malformed input (SC-001, SC-003)
- [ ] T009 fmt, clippy, tests (workspace and `plugins/`); commit
