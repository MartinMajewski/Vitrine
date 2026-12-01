# Implementation Plan: Clean view cube and camera flights

**Branch**: `022-cube-polish` | **Date**: 2026-12-01 (backfilled) | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/022-cube-polish/spec.md`

## Summary

Stop the cube's stray lines by skipping nearly edge-on polygons, filling all polygons as one mesh without anti-aliased seams, shading them by how much they face the viewer and outlining only the six faces. Replace camera jumps (cube, Home, Frame Model, double-click focus) with 0.4 s eased flights that user input interrupts. New (clarified): with macOS Reduce motion on, flights become instant jumps.

## Technical Context

**Language/Version**: Rust 2024 (stable)

**Primary Dependencies**: egui/eframe 0.37 (painter, `Mesh`), glam (`Quat::slerp`), vitrine-render (`OrbitCamera`), objc2-app-kit 0.3 (already a dependency; add features `NSWorkspace`, `NSAccessibility` for `accessibilityDisplayShouldReduceMotion`)

**Storage**: N/A

**Testing**: `cargo test --workspace`; screenshot of the bundle

**Target Platform**: macOS 27.2+, Apple silicon

**Project Type**: desktop-app

**Performance Goals**: flights repaint every frame only while running; cube draw stays one mesh + up to 6 outlines + 6 labels

**Constraints**: colours from tokens; no new crate (feature flags of an existing one only)

**Scale/Scope**: `apps/vitrine/src/view_cube.rs`, `apps/vitrine/src/navigation.rs`, `apps/vitrine/Cargo.toml`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status |
|-----------|--------|
| I. Format-agnostic core | Pass |
| II. Smallest complete change | Pass: one `fly` field and two helpers; Reduce motion through an existing crate's feature flags |
| III. Tested features | Partial: flight easing/end and goal-tracking are tested. **Gaps**: sliver culling (FR-002) and the Reduce-motion jump (FR-007) have no test → tasks |
| IV. Spec Kit workflow | Backfilled through the skills; FR-007 follows the normal flow |
| V. Corporate design | Pass: `ramp.graphite.100/400`, `viewport.hover`, `semantic.border` |

Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/022-cube-polish/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/camera-moves.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
apps/vitrine/
├── Cargo.toml          # objc2-app-kit features + NSWorkspace, NSAccessibility
└── src/
    ├── view_cube.rs    # facing < 0.05 skipped; one fill mesh; borders on faces only
    └── navigation.rs   # fly: Option<(from, to, t)>; fly_to(); advance_flight(); goal();
                        # reduce_motion(): system setting (macOS), checked when a flight starts
```

**Structure Decision**: Single desktop app crate.

## Complexity Tracking

None.
