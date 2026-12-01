---
description: "Tasks for 022 Clean view cube and camera flights (backfilled; T001–T006 done in build 134; T007–T010 open)"
---

# Tasks: Clean view cube and camera flights

**Input**: Design documents from `/specs/022-cube-polish/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/camera-moves.md, quickstart.md

**Tests**: Constitution III; T007 and T009 close the gaps named in plan.md.

**Organization**: Tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [x] T008 Enable objc2-app-kit features `NSWorkspace` and `NSAccessibility` (no new crate) in apps/vitrine/Cargo.toml

---

## Phase 2: Foundational

None.

---

## Phase 3: User Story 1 - A clean cube while rotating (P1) 🎯 MVP

**Goal**: no stray lines, spikes or seams; parts told apart by shading; borders only on faces.

**Independent Test**: quickstart step 2.

- [x] T001 [US1] Skip zones whose facing (normal towards the viewer, normalised) is below 0.05; keep `facing` on each zone, in apps/vitrine/src/view_cube.rs
- [x] T002 [US1] Fill all zones as one `egui::Mesh` (no anti-aliasing seams), colour `ramp.graphite.100` → `ramp.graphite.400` by facing, `viewport.hover` under the pointer; outline only face zones with `semantic.border`, in apps/vitrine/src/view_cube.rs
- [x] T007 [US1] Test: for a set of orientations (including ones where bevels turn edge-on), every returned zone has facing ≥ 0.05, and looking straight at a face returns no bevel or corner with facing below the threshold, in apps/vitrine/src/view_cube.rs

---

## Phase 4: User Story 2 - The camera flies into position (P1)

**Goal**: 0.4 s eased flights; input interrupts; Reduce motion jumps.

**Independent Test**: quickstart steps 3–5.

- [x] T003 [US2] `fly: Option<(OrbitCamera, OrbitCamera, f32)>`, `fly_to(change)`, `advance_flight(dt)` (smoothstep, slerp/lerp, exact end), `goal()`; cube actions, Home, `frame_model` and `focus_part` fly; `set_scene` cancels, in apps/vitrine/src/navigation.rs
- [x] T004 [US2] Cancel a flight on drag, scroll/pinch, arrow keys or 3D-mouse movement; repaint while flying, in apps/vitrine/src/navigation.rs
- [x] T005 [US2] Test: flight starts at the current pose, passes through an intermediate pose and ends exactly at the goal, in apps/vitrine/src/navigation.rs
- [x] T009 [US2] Add `reduce_motion: bool` to `Navigation` (read in `fly_to` from `NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()` on macOS, false elsewhere) and make `fly_to` set the camera to the goal at once when it is true; test with the flag forced on; also (analysis E1) move the input check into `interrupt_flight(manual)` and test that input stops a flight where it is, in apps/vitrine/src/navigation.rs

---

## Phase 5: Polish & Cross-Cutting Concerns

- [x] T006 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `scripts/bundle.sh`; screenshot check of the shaded cube
- [ ] T010 Owner runs quickstart.md in the bundle, including Reduce motion (not possible from the agent: no Accessibility access)

## Dependencies & Execution Order

- T008 → T009. T007 is independent (view_cube.rs). T010 needs a bundle built after T007–T009.

## Parallel Example

T007 (view_cube.rs) and T008 → T009 (Cargo.toml, navigation.rs) can run side by side.

## Implementation Strategy

MVP is US1 (the owner's complaint); US2 adds flights and their accessibility fallback.
