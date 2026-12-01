---
description: "Tasks for 023 Scale bar and axis labels (backfilled; T001–T005 done in build 140; T006–T011 open for the zoom-following grid)"
---

# Tasks: Scale bar and axis labels

**Input**: Design documents from `/specs/023-scale/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/scale-display.md, quickstart.md

**Tests**: Constitution III; T007 (unit) and T009 (offscreen render, pixels change) close the gaps named in plan.md.

**Organization**: Tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

None.

---

## Phase 2: Foundational

- [x] T001 `nice_length(max)` (largest 1/2/5 × 10ⁿ ≤ max) and `format_length(mm)` ("<n> mm" below 1000 mm, "<n> m" from 1000 mm, ≤ 3 decimals, trailing zeros trimmed) with unit tests, in apps/vitrine/src/scale.rs

---

## Phase 3: User Story 1 - Scale bar (P1) 🎯 MVP

**Independent Test**: quickstart steps 2–3.

- [x] T002 [US1] `bar(painter, viewport, mm_per_point)`: bar ≤ 125 pt with end ticks and the length above, right of the axis indicator, colour `core.muted`, in apps/vitrine/src/scale.rs
- [x] T003 [US1] Draw the bar beside the axes when not in Game mode, mm per point = 2·distance·tan(fov/2)/viewport height, in apps/vitrine/src/main.rs

---

## Phase 4: User Story 2 - Lengths along the axes (P1)

**Independent Test**: quickstart steps 3–4.

- [x] T004 [US2] `axis_labels(painter, rect, view_proj)`: labels at majors 1–10 on +X/+Y in `viewport.axis-x/y`; skip behind camera, off-screen and overlapping, in apps/vitrine/src/scale.rs
- [x] T006 [US2] Add `pub fn grid_step(orbit_distance: f32) -> f32` = `nice_length(orbit_distance / 4)` (600 mm → 100 mm) and give `axis_labels` a `step` parameter instead of the fixed 100 mm, in apps/vitrine/src/scale.rs
- [x] T007 [US2] Unit test `grid_step`: 600 → 100, 3.3 → 0.5, 40 000 → 10 000; always a 1/2/5 × 10ⁿ value, in apps/vitrine/src/scale.rs
- [x] T008 [US2] Add `grid_step: f32` to `ViewportCallback`, write it to the frame uniform's `display.y`; document `display.y` as major grid spacing in mm; ground shader uses `lines(p.xy, step / 10)` and `lines(p.xy, step)` (fallback 100 when ≤ 0), in crates/render/src/viewport.rs, crates/render/src/common.wgsl, crates/render/src/lit.wgsl
- [x] T009 [US2] Offscreen test: with visible grid colours, a ground render at `grid_step` 10 has clearly more line pixels than at 100, in crates/render/tests/offscreen.rs (and set `grid_step: 100.` in the existing `ViewportCallback` there)
- [x] T010 [US2] Compute `scale::grid_step(orbit distance)` once per frame in the viewport (in Game mode keep the last Orbit/Turntable value — analysis C1); pass it to the renderer and to `axis_labels`, in apps/vitrine/src/main.rs

---

## Phase 5: Polish & Cross-Cutting Concerns

- [x] T005 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `scripts/bundle.sh`; screenshot of bar and a label
- [ ] T011 Owner runs quickstart.md in the bundle, incl. the kart (not possible from the agent: no Accessibility access)

## Dependencies & Execution Order

- T006 → T007; T008 → T009; T006 + T008 → T010; T011 last.

## Parallel Example

T006–T007 (app crate) and T008–T009 (render crate) touch different crates and can run side by side.

## Implementation Strategy

MVP is US1 (bar); US2 now ties the labels and the grid to the zoom.
