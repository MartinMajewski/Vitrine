# Implementation Plan: View cube overhaul

**Branch**: `020-view-cube` | **Date**: 2026-12-01 (backfilled) | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/020-view-cube/spec.md`

## Summary

Rebuild the orientation cube as a convex chamfered solid (6 face squares, 12 edge bevels, 8 corner triangles), cull polygons turned away from the viewer, give corners a 45°/45° click direction, print capitalised labels as text meshes lying on the faces, move the cube to the top-right corner with the axis indicator alone at the bottom left, and anchor the Look panel directly below the cube.

## Technical Context

**Language/Version**: Rust 2024 (stable)

**Primary Dependencies**: egui/eframe 0.37 (painter, text galleys, meshes), glam (vectors, quaternions), vitrine-theme (tokens)

**Storage**: N/A

**Testing**: `cargo test --workspace` (geometry and hit tests in `view_cube.rs`); screenshot of the bundle

**Target Platform**: macOS 27.2+, Apple silicon

**Project Type**: desktop-app

**Performance Goals**: cube drawn every frame at 60 fps (26 polygons, 6 short labels)

**Constraints**: colours and sizes from design tokens (Constitution V); no new dependency (II)

**Scale/Scope**: `apps/vitrine/src/view_cube.rs`, `apps/vitrine/src/main.rs`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status |
|-----------|--------|
| I. Format-agnostic core | Pass: no file formats involved |
| II. Smallest complete change | Pass: labels reuse egui's font atlas (no extra texture or dependency); geometry is one function |
| III. Tested features | Partial: zone reachability, click dispatch and the 45°/45° corner are tested. **Gaps**: label orientation (FR-004 "reads upright") and the Look panel not overlapping the cube (FR-006, SC-003) have no test → tasks T010, T011 |
| IV. Spec Kit workflow | Backfilled: spec, clarify, plan, tasks, analysis through the skills after implementation |
| V. Corporate design | Pass: `core.surface`, `semantic.border`, `viewport.hover`, `core.text`, `core.bg`, `viewport.axis-*`, `space.*`, `typography.size.xs` |

Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/020-view-cube/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/view-cube.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
apps/vitrine/src/
├── view_cube.rs   # polygons() solid; zones() culling + projection; label_mesh(); bounds() top right; below(); axes()
└── main.rs        # draws axes beside the cube; Look panel anchored at view_cube::below()
```

**Structure Decision**: Single desktop app crate; the change stays inside `apps/vitrine`.

## Complexity Tracking

None.
