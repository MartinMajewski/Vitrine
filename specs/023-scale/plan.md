# Implementation Plan: Scale bar and axis labels

**Branch**: `023-scale` | **Date**: 2026-12-01 (backfilled) | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/023-scale/spec.md`

## Summary

A scale bar right of the axis indicator shows the largest round length (1/2/5 × 10ⁿ) that fits in 125 points at the orbit target's depth. Labels on the first ten major grid lines along +X and +Y give their distance. New (clarified): the grid's major spacing follows the zoom — `nice_length(orbit distance / 4)`, minors a tenth of it — and the labels use the same spacing; lengths read in mm below 1 m and m from 1 m.

## Technical Context

**Language/Version**: Rust 2024 (stable), WGSL

**Primary Dependencies**: egui/eframe 0.37 (painter), glam, vitrine-render (wgpu 30 ground shader), vitrine-theme

**Storage**: N/A

**Testing**: `cargo test --workspace` (number formatting and rounding in `scale.rs`; offscreen render in `crates/render/tests/offscreen.rs`)

**Target Platform**: macOS 27.2+, Apple silicon

**Project Type**: desktop-app

**Performance Goals**: no extra GPU pass; one more float in the existing frame uniform; ≤ 20 labels per frame

**Constraints**: frame uniform layout unchanged in size (reuse the free `display.y` slot); colours from tokens

**Scale/Scope**: `apps/vitrine/src/scale.rs`, `apps/vitrine/src/main.rs`, `crates/render/src/{viewport.rs,lit.wgsl,common.wgsl}`, `crates/render/tests/offscreen.rs`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status |
|-----------|--------|
| I. Format-agnostic core | Pass |
| II. Smallest complete change | Pass: one uniform value; `nice_length` reused for bar and grid |
| III. Tested features | Partial: `nice_length`, `format_length`, `to_screen` tested. **Gaps**: the renderer change alters pixels, so an offscreen render check is required (finer step → more grid-line pixels); grid-step choice needs a unit test → tasks |
| IV. Spec Kit workflow | Backfilled through the skills; FR-005 follows the normal flow |
| V. Corporate design | Pass: `core.muted`, `viewport.axis-x/y`, `space.4`, `typography.size.xs` |

Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/023-scale/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/scale-display.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
apps/vitrine/src/
├── scale.rs     # nice_length, format_length, to_screen, bar(), axis_labels(step), grid_step(distance)
└── main.rs      # computes grid_step once per frame; passes it to the renderer and the labels
crates/render/src/
├── viewport.rs  # ViewportCallback.grid_step → frame display.y
├── common.wgsl  # display.y documented as major grid spacing (mm)
└── lit.wgsl     # lines(p, step / 10), lines(p, step)
crates/render/tests/offscreen.rs  # grid step changes line density
```

**Structure Decision**: App crate for UI and step choice; render crate only receives the number (it does not know about zoom policy).

## Complexity Tracking

None.
