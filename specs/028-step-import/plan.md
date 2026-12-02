# Implementation Plan: Open STEP files

**Branch**: `028-step-import` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/028-step-import/spec.md`

## Summary

A new format plug-in `plugins/step` (wasm32-wasip2) reads `.step`/`.stp` with foxtrot's `step` parser and a vendored, modified copy of foxtrot's `triangulate` crate that (a) meshes to a max. deviation and max. angle, including free-form surfaces, and (b) returns the assembly as a node tree with part names, per-part colours and the file's length unit. The plug-in is import-only. The host keeps the original bytes of a model opened by an import-only plug-in, offers that format in Save/Save As as a byte-exact copy, and — when such a model is saved as a mesh — shows a "Mesh precision" sheet that re-imports the original at the chosen precision, applies any reorientation, exports with the mesh plug-in and shows the exact triangle count and file size before writing.

## Technical Context

**Language/Version**: Rust 2024 (host), plug-in crate edition 2024 for `wasm32-wasip2`; the vendored triangulate code is edition 2018 and is compiled as a module of the plug-in (edition-neutral code)

**Primary Dependencies**: plug-in: `step`, `nurbs` from foxtrot (git `https://github.com/Formlabs/foxtrot`, rev `69fb376`, MIT OR Apache-2.0), `spade` 2.15 (constrained Delaunay; replaced foxtrot's `cdt`, whose assertions panic on the near-degenerate points refinement makes — a panic aborts a wasm plug-in), `nalgebra-glm` 0.13, `log`, `thiserror`, `wit-bindgen` (workspace). Host: existing wasmtime, egui, rfd

**Storage**: original STEP bytes in memory with the open model; last confirmed precision in the existing eframe storage (same mechanism as `layout.v1`)

**Testing**: plug-in unit tests (native `cargo test` in `plugins/`): unit detection, tree/names, colours, deviation check on every triangle of every sample at all presets, malformed input; host tests: precision passed through, original-bytes save, Save As filters; offscreen not needed (no renderer change)

**Target Platform**: macOS 27.2+, Apple silicon

**Project Type**: desktop-app + WASM format plug-in

**Performance Goals**: SC-001 (< 3 s for < 5 MB single parts at Normal); benchmark: foxtrot meshes 53 local files (66 KB–9.6 MB) natively in ≤ 0.75 s each; WASM ≈ 2–3× slower → budget holds; Fine may be slower, bounded by the 60 s plug-in limit

**Constraints**: plug-in sandbox (no fs/network, 2 GiB, 60 s); `wasm32-wasip2` aborts on panic, so foxtrot's per-face `catch_unwind` cannot save a file there — a panic fails the import with a message (0 panics in the 53-file benchmark)

**Scale/Scope**: ~1 400 vendored lines modified in place (curve sampling, Steiner points, tree output), ~300 new plug-in lines, ~250 host lines (precision import, original bytes, sheet), 1 WIT host function, Info.plist type, 3 generated samples

## Constitution Check

| Principle | Status |
|---|---|
| I. Format-agnostic core | Pass — all STEP parsing and meshing lives in the plug-in. The host only keeps and copies opaque bytes and passes two numbers; the "import-only ⇒ keep original" rule is format-neutral. |
| II. Smallest complete change | Pass — reuse foxtrot (parser, NURBS, CDT) instead of writing a STEP reader; vendor only `triangulate` because it must change; truck rejected (hangs). Precision UI is one sheet. |
| III. Tested features | Pass — tests listed above; fmt/clippy/test before done |
| IV. Spec Kit workflow | Pass — worktree `.worktrees/028-step-import`, commit per step |
| V. Corporate design | Pass — sheet uses theme tokens and existing widgets |
| Review gate: UI previews | Pass — owner picked "Sheet after Save As" from 3 previews (2026-12-02) |
| Licence rule (AGENTS 8) | Vendored foxtrot code keeps its licence header and is listed in `NOTICE` |

Post-design re-check: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/028-step-import/
├── plan.md, research.md, data-model.md, quickstart.md
├── contracts/
│   ├── format-wit.md          # new host function mesh-precision
│   └── precision-sheet.md     # sheet behaviour
└── tasks.md
```

### Source Code

```text
wit/format.wit                              # + import mesh-precision
plugins/Cargo.toml                          # + member "step"
plugins/step/
├── Cargo.toml
└── src/
    ├── lib.rs                              # WIT glue: info (import-only), import-scene → Scene
    ├── units.rs                            # file length unit → unit-meters
    └── triangulate/                        # vendored foxtrot triangulate (licence header), modified
        ├── mod.rs, curve.rs, surface.rs, mesh.rs, stats.rs, triangulate.rs
crates/plugin-host/src/lib.rs               # import_with(…, precision); host fn; default Normal
apps/vitrine/src/
├── main.rs                                 # keep original bytes; save/save_as rules; reorient note
├── precision.rs                            # Mesh precision sheet + presets + persistence
└── (menu/ribbon unchanged)
packaging/macos/Info.plist                  # STEP document type (com.bambulab.step + imported decl.)
samples/step/                               # generated samples + README lines
NOTICE                                      # foxtrot
```

**Structure Decision**: one new plug-in crate, one new app module for the sheet; everything else is edits in place.

## Complexity Tracking

| Violation | Why needed | Simpler alternative rejected because |
|---|---|---|
| Vendored 1 400 lines of foxtrot | Owner needs a deviation limit (FR-017) and a part tree (FR-004); upstream has neither and is unmaintained since 2021 | Using foxtrot unmodified: fixed 64 segments per circle, flat free-form faces, one merged mesh |
