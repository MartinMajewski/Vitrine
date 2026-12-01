# Tasks: OBJ export keeps materials and textures
- [x] T001 Contract 0.2.0; stl/gltf/3mf return no related files (FR-001)
- [x] T002 Host `export(scene, file_name)`, related-name validation + test (FR-003, SC-002)
- [x] T003 OBJ exporter writes mtllib/usemtl/MTL/images; round-trip test through a temp folder (FR-002, SC-001)
- [x] T004 App: confirm before replacing differing related files, then write (FR-004)
- [x] T005 fmt, clippy, tests; bundle; Mario Kart check (SC-003)
- SC-003 checked through the host (no Accessibility for UI automation): the Mario Kart sample imported, reoriented to +Y, exported over a copy of itself and re-imported keeps 1 material and its texture. The `.mtl` differs from Meshy's (Ns/Ks/Ka lines dropped, Vitrine doesn't use them), so the app asks once before replacing it; the `.png` is identical and rewritten silently. Not checked by hand: the Replace/Cancel dialog in the app.
- Pre-existing, unchanged: `cargo clippy` in `plugins/` for wasm32-wasip2 fails on wit-bindgen's generated code (too_many_arguments); it is not one of the gates.
