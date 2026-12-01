# Implementation Plan: Focus lock and a pan-free turntable

**Branch**: `021-focus-lock` | **Date**: 2026-12-01 (backfilled) | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/021-focus-lock/spec.md`

## Summary

Single clicks only select. A double-click in Orbit frames the picked part and locks the orbit pivot on its centre; panning, another selection, clearing it, Frame Model, Home or a new model unlock. Turntable ignores every pan input and always turns around the model's centre. New (clarified 2026-12-01): a crosshair marks the locked centre while the lock lasts.

## Technical Context

**Language/Version**: Rust 2024 (stable)

**Primary Dependencies**: egui/eframe 0.37 (input, painter), glam, vitrine-render (`OrbitCamera`), vitrine-theme

**Storage**: N/A

**Testing**: `cargo test --workspace` (navigation unit tests); bundle check by the owner

**Target Platform**: macOS 27.2+, Apple silicon

**Project Type**: desktop-app

**Performance Goals**: no extra per-frame work beyond one projected point for the crosshair

**Constraints**: mouse, gamepad and 3D mouse must follow the same rules; colours from tokens

**Scale/Scope**: `apps/vitrine/src/navigation.rs`, `apps/vitrine/src/main.rs`, `apps/vitrine/src/scale.rs` (shared projection helper)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status |
|-----------|--------|
| I. Format-agnostic core | Pass |
| II. Smallest complete change | Pass: one `locked` field replaces `selected_center`; crosshair reuses the world-to-screen projection already in `scale.rs` |
| III. Tested features | Partial: select/lock/unlock rules are tested. **Gaps**: Turntable's pivot (model centre even with a lock) and its pan block have no test; crosshair visibility (FR-007) is new → tasks |
| IV. Spec Kit workflow | Backfilled through the skills; FR-007 follows the normal flow |
| V. Corporate design | Crosshair colour `viewport.selection`, size from `space.*` tokens |

Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/021-focus-lock/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/camera-input.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
apps/vitrine/src/
├── navigation.rs  # locked: Option<Vec3>; select_part; focus_part; unlock rules; frame_pivot() picks the pivot per mode;
│                  # pans only in Orbit; locked_point() for the crosshair
├── main.rs        # double-click → focus_part (Orbit only); draws the crosshair at locked_point()
└── scale.rs       # to_screen(view_proj, rect, point) shared by axis labels and the crosshair
```

**Structure Decision**: Single desktop app crate.

## Complexity Tracking

None.
