---
description: "Tasks for 021 Focus lock and a pan-free turntable (backfilled; T001–T008 done in build 129; T009–T013 open)"
---

# Tasks: Focus lock and a pan-free turntable

**Input**: Design documents from `/specs/021-focus-lock/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/camera-input.md, quickstart.md

**Tests**: Constitution III; T010 and T012 close the gaps named in plan.md.

**Organization**: Tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

None.

---

## Phase 2: Foundational

- [x] T001 Replace `selected_center` with `locked: Option<Vec3>` (part centre before the fall offset) in `Navigation`, cleared by `set_scene`, in apps/vitrine/src/navigation.rs

---

## Phase 3: User Story 1 - Double-click locks the camera on a part (P1) 🎯 MVP

**Goal**: click selects only; double-click frames and locks; a crosshair shows the lock.

**Independent Test**: quickstart steps 2–3.

- [x] T002 [US1] `select_part(key)` records the selection and unlocks on change without moving the camera, in apps/vitrine/src/navigation.rs
- [x] T003 [US1] `focus_part(scene, key)` frames the part's bounds (`part_bounds`) and sets the lock, in apps/vitrine/src/navigation.rs
- [x] T004 [US1] On a primary double-click in Orbit, call `focus_part` with the picked part and request a repaint, in apps/vitrine/src/main.rs
- [ ] T009 [US1] Move the world-to-screen projection out of `axis_labels` into `pub fn to_screen(view_proj: Mat4, rect: Rect, p: Vec3) -> Option<Pos2>` (None behind the camera) and use it there, in apps/vitrine/src/scale.rs
- [ ] T010 [US1] Add `Navigation::locked_point() -> Option<Vec3>` (lock + fall offset; None unless mode is Orbit) and extend `single_click_selects_double_click_locks` to assert it is Some after `focus_part` and None after each unlock; test `to_screen` maps the view centre to the rect centre and returns None behind the camera, in apps/vitrine/src/navigation.rs and apps/vitrine/src/scale.rs
- [ ] T011 [US1] Draw the crosshair (two lines and a ring, colour token `viewport.selection`, arm length `space.3`) at `to_screen(locked_point())` after the 3D view, in apps/vitrine/src/main.rs

---

## Phase 4: User Story 2 - Unlocking the camera (P1)

**Independent Test**: quickstart step 4.

- [x] T005 [US2] Unlock when the target moved by any pan (mouse, gamepad, 3D mouse), then retarget to the ground point, in apps/vitrine/src/navigation.rs
- [x] T006 [US2] `frame_model` and Home unlock; the test covers deselect, other part, Home and a new model, in apps/vitrine/src/navigation.rs
- [ ] T014 [US2] `set_mode` ends the lock on any mode change (analysis C1, clarified); extend the unlock test, in apps/vitrine/src/navigation.rs

---

## Phase 5: User Story 3 - Turntable only turns (P1)

**Independent Test**: quickstart step 5.

- [x] T007 [US3] In Turntable: target = model centre each frame; slide, mouse pan and gamepad pan skipped; elevation stays within ±89° (`set_yaw_pitch` clamp), in apps/vitrine/src/navigation.rs
- [ ] T012 [US3] Move the per-mode pivot choice into `fn frame_pivot(&mut self) -> Vec3` (Turntable: model centre, also with a lock; Orbit: lock, else last pivot) and `fn pans(&self) -> bool` (Orbit only); unit-test both, in apps/vitrine/src/navigation.rs

---

## Phase 6: Polish & Cross-Cutting Concerns

- [x] T008 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `scripts/bundle.sh`
- [ ] T013 Owner runs quickstart.md in the bundle (not possible from the agent: no Accessibility access)

## Dependencies & Execution Order

- T001 → US1, US2, US3.
- T009 → T010 → T011 (helper, then tests, then drawing). T012 and T014 are independent of T009–T011 but share navigation.rs with T010, so they run after T010.
- T013 needs a bundle built after T009–T012.

## Parallel Example

T009 (scale.rs) and T012 (navigation.rs) touch different files and can start together.

## Implementation Strategy

MVP is US1 with its crosshair; US2 makes the lock safe to leave; US3 is independent.
