---
description: "Tasks for 020 View cube overhaul (backfilled; T001–T009 done in build 129)"
---

# Tasks: View cube overhaul

**Input**: Design documents from `/specs/020-view-cube/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/view-cube.md, quickstart.md

**Tests**: Constitution III requires tests for new logic; T010 and T011 add the two that were missing.

**Organization**: Tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

None: the cube module exists (017).

---

## Phase 2: Foundational

- [x] T001 Replace the flat face-plane zones with `polygons()`: the convex chamfered solid (face half-size `A = 0.62`), each polygon with outward normal, click direction and optional label, in apps/vitrine/src/view_cube.rs
- [x] T002 `zones()` projects the polygons and skips those whose normal faces away from the viewer (no depth sort needed for a convex solid), in apps/vitrine/src/view_cube.rs

**Checkpoint**: the cube draws and hit-tests as one solid.

---

## Phase 3: User Story 1 - Corners are single chamfers with a 45°/45° view (P1) 🎯 MVP

**Goal**: one triangle per corner; corner click → 45° elevation, 45° azimuth, same orbit point.

**Independent Test**: quickstart step 3.

- [x] T003 [US1] Corner click direction `(±½, ±½, ±√½)`; faces keep their normal, bevels the sum of their two face normals, in apps/vitrine/src/view_cube.rs
- [x] T004 [US1] Tests: all 26 zones reachable when looking along their normal; corner direction is 45°/45° and the corner is hit at the cube centre from there, in apps/vitrine/src/view_cube.rs

---

## Phase 4: User Story 2 - Labels lie flat on the faces (P1)

**Goal**: capitalised labels printed on their faces, hidden when nearly edge-on.

**Independent Test**: quickstart step 2; orbit slowly.

- [x] T005 [US2] `label_mesh()`: lay out the label with egui, map each glyph vertex onto the face plane (right = up × normal), divide UVs by the font-atlas size, in apps/vitrine/src/view_cube.rs
- [x] T006 [US2] Draw labels in capitals only when the face's facing is above 0.25, in apps/vitrine/src/view_cube.rs
- [x] T010 [US2] Test: for every face, looking along its normal, the label's right vector projects to screen-right and its up vector to screen-up (labels read upright, BOTTOM with FRONT at its top edge), in apps/vitrine/src/view_cube.rs
- [x] T013 [US2] Fix found by T010: the bottom view (cube BOTTOM click) put BACK at the top of the screen, so the BOTTOM label read upside down; `look_along` now uses −Y as screen-up when looking from below (FRONT at the top, as in CAD bottom views); camera test added, in crates/render/src/camera.rs

---

## Phase 5: User Story 3 - Cube top right, nothing overlapping (P1)

**Goal**: cube top right, axes bottom left, Look panel below the cube.

**Independent Test**: quickstart steps 5–6.

- [x] T007 [US3] `bounds()` anchors the cube in the top-right corner; `axes()` draws the X/Y/Z indicator in the bottom-left corner, in apps/vitrine/src/view_cube.rs
- [x] T008 [US3] Draw `axes()` beside the cube (hidden in Game mode) and anchor the Look panel at `view_cube::below()` on the right edge, in apps/vitrine/src/main.rs
- [x] T011 [US3] Test: for an 800 × 500 viewport, the cube's bottom edge lies above `below()` (the Look panel's top), in apps/vitrine/src/view_cube.rs

---

## Phase 6: Polish & Cross-Cutting Concerns

- [x] T009 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `scripts/bundle.sh`; screenshot check of cube and labels
- [ ] T012 Owner runs quickstart.md in the bundle (not possible from the agent: no Accessibility access)

## Dependencies & Execution Order

- T001 → T002 → US1, US2, US3 (independent of each other).
- T010 and T011 both edit the tests in view_cube.rs, so they run one after the other; T012 needs the bundle.

## Parallel Example

US1–US3 touched different functions and were built together; the remaining tests share one file and run in order.

## Implementation Strategy

MVP is US1 (the chamfered cube and its corner views); US2 and US3 complete the owner's request.
