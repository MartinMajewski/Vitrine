---

description: "Task list for 028 — open STEP files"
---

# Tasks: Open STEP files

**Input**: Design documents from `/specs/028-step-import/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Included — Constitution III requires plug-in malformed-input tests and tests for new logic (deviation meshing, units, tree, original-bytes save, precision pass-through).

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Generate STEP samples with SolidCraft (headless MCP) into samples/step/: `bracket.step` (single part, mm, holes + fillets), `assembly.step` (5+ coloured parts, nested sub-assembly if possible), `bracket-inch.step` (copy of bracket with length unit changed to inch and coordinates divided by 25.4), `freeform.step` (B-spline surface; if SolidCraft cannot write one, a hand-written minimal AP214 file with one B_SPLINE_SURFACE_WITH_KNOTS face), `truncated.step` (bracket cut in half); add one line each to samples/README.md
- [X] T002 Create plugins/step/ crate (Cargo.toml: cdylib+rlib, deps `step`, `nurbs`, `cdt` from git foxtrot rev 69fb376, nalgebra-glm 0.13, log, thiserror, wit-bindgen workspace) and add "step" to members in plugins/Cargo.toml
- [X] T003 Vendor foxtrot triangulate/src/{lib,curve,surface,mesh,stats,triangulate}.rs into plugins/step/src/triangulate/ with the foxtrot licence header on each file; drop the rayon paths; add foxtrot (MIT OR Apache-2.0, Formlabs) to NOTICE

## Phase 2: Foundational

- [X] T004 Add `import mesh-precision: func() -> tuple<f32, f32>` and `import report-warning: func(message: string)` to wit/format.wit per contracts/format-wit.md
- [X] T005 In crates/plugin-host/src/lib.rs: store a precision in the store data, provide the `mesh-precision` host function, provide the `report-warning` host function (messages collected per call, max 20, each ≤ 200 chars), add `import_with(bytes, file_name, base_dir, precision) -> (Scene, Vec<String>)` (clamped 0.001–10 mm, 1–45°) with `import` delegating at Normal (0.05, 15); test that a precision reaches the plug-in and that existing plug-ins still load
- [X] T006 Add a `Precision { max_deviation_mm, max_angle_deg }` type with presets Coarse/Normal/Fine (data-model.md) in crates/plugin-host/src/lib.rs, re-exported for the app

**Checkpoint**: workspace builds; existing tests green.

## Phase 3: User Story 1 — Open a STEP file and look at it (P1) 🎯 MVP

**Goal**: FR-001–FR-006, FR-011, FR-013, FR-017.

**Independent Test**: quickstart manual 1–4; plug-in tests.

- [X] T007 [P] [US1] Unit detection in plugins/step/src/units.rs (R6, FR-003) with tests for mm, cm, m, inch, foot, missing
- [X] T008 [US1] Deviation-based curve sampling in plugins/step/src/triangulate/curve.rs: circle/ellipse segment count from (d, θ, r) per R2; B-spline/NURBS edges by recursive bisection (depth cap 16) (FR-002, FR-017)
- [X] T009 [US1] Deviation-based Steiner points in plugins/step/src/triangulate/surface.rs: sphere/torus grid from (d, θ, radii); B-spline/NURBS uv grid doubled until cell-midpoint error ≤ d (cap 512×512); planes/cylinders/cones none (FR-002, FR-017, SC-004)
- [X] T010 [US1] Tree output in plugins/step/src/triangulate/triangulate.rs: return per-representation nodes (product name, transform, child nodes, per-brep meshes with per-vertex colour or none) instead of one merged mesh, plus counts of failed faces (R7, FR-004, FR-005)
- [X] T011 [US1] WIT glue in plugins/step/src/lib.rs: `info()` (import-only, extensions step/stp); `import-scene` reads `mesh-precision`, converts d to file units, strips/parses, meshes, builds the WIT scene (unit-meters, nodes, meshes, colours), errors "not a STEP file" / "no 3D geometry found", calls `report-warning("N faces could not be shown")` when faces were skipped, errors when nothing could be read (FR-006, FR-001, FR-003, FR-005)
- [X] T012 [US1] Plug-in tests in plugins/step/src/lib.rs: every sample opens; assembly has ≥5 named nodes; colours present; bracket-inch bbox equals bracket bbox in metres (±0.1 %); truncated and random bytes give Err without panic; deviation bound: for every triangle at Coarse/Normal/Fine, the surface point at the triangle's uv centroid lies within d of the triangle plane (SC-002, SC-005, SC-006); Fine has ≥3× Coarse triangles on bracket
- [ ] T013 [US1] Show plug-in warnings: `PluginHost::import_with` returns the `report-warning` messages next to the scene; the app shows them in its status message after opening in apps/vitrine/src/main.rs (FR-006)
- [ ] T014 [P] [US1] STEP document type in packaging/macos/Info.plist (com.bambulab.step + imported declaration, extensions step/stp) (R8)

**Checkpoint**: STEP files open, at Normal precision, with tree, colours and units.

## Phase 4: User Story 2 — Save an opened STEP file as STEP again (P2)

**Goal**: FR-007, FR-008, FR-010, FR-012.

**Independent Test**: quickstart manual 5 and 7 (STEP part).

- [ ] T015 [US2] Keep the original bytes with the open model when its importing plug-in cannot export (apps/vitrine/src/main.rs, open path and `scene` state)
- [ ] T016 [US2] Save As lists the original format as "<Format> (original)" when bytes are kept; `save`/`save_to` write the kept bytes for that extension; after a reorientation show the note "The reorientation is not part of the STEP file" (FR-012) in apps/vitrine/src/main.rs
- [ ] T017 [US2] Tests in apps/vitrine/src/main.rs: export filter list includes "(original)" only for kept bytes; saving to the original extension writes identical bytes

## Phase 5: User Story 3 — Choose how precise a mesh saved from STEP is (P2)

**Goal**: FR-009, FR-014–FR-016.

**Independent Test**: quickstart manual 6–8.

- [ ] T018 [US3] apps/vitrine/src/precision.rs: sheet per contracts/precision-sheet.md (theme tokens, existing widgets); presets; Custom fields with clamping; result line; Cancel/Save; Esc/Return (FR-014, FR-015)
- [ ] T019 [US3] Background preview job in apps/vitrine/src/precision.rs + main.rs: debounce 300 ms; `import_with(original, name, dir, precision)` → reorient as the open model → `export(target)`; newest request wins; Save writes the computed `Exported` via `write_export`
- [ ] T020 [US3] Route Save As: original-format target → T016 path; mesh target with kept bytes → open the sheet; otherwise unchanged (apps/vitrine/src/main.rs)
- [ ] T021 [US3] Persist the last confirmed precision under `mesh_precision.v1` in eframe storage (apps/vitrine/src/main.rs `save`/startup) (FR-016)
- [ ] T022 [US3] Tests: preset values; clamping; storage round-trip; preview triangle count equals the triangles in the exported STL (SC-007) using bracket.step

## Phase 6: Polish & Cross-Cutting

- [ ] T023 Update HANDOFF.md and AGENTS.md layout notes only if needed (plugins list mentions STEP)
- [ ] T024 Run `cd plugins && cargo test` and from root `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- [ ] T025 `scripts/bundle.sh`, `open dist/Vitrine.app`, walk quickstart.md manual 1–10; check SC-003 (byte-identical STEP save) and time SC-001 on bracket and the largest sample

## Dependencies & Execution Order

- Setup T001–T003 → Foundational T004–T006 → US1 (T007 ∥ T014 any time; T008, T009 → T010 → T011 → T012; T013 after T011) → US2 (T015 → T016 → T017) → US3 (T018–T022, needs T015) → Polish.
- US2 needs only US1's plug-in to open files; US3 needs US2's kept bytes (T015).

## Parallel Example

```text
T007 plugins/step/src/units.rs
T014 packaging/macos/Info.plist
T001 samples/step/ (SolidCraft)
```

## Implementation Strategy

MVP = Phases 1–3 (STEP opens). Then US2 (STEP save) and US3 (precision sheet). Commit after each phase; merge `--no-ff`; build the bundle; stop for the owner's approval of 026–028.
