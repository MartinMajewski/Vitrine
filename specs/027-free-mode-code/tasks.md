---

description: "Task list for 027 — Mode::Orbit becomes Mode::Free"
---

# Tasks: Name the Free mode "Free" in code too

**Input**: Design documents from `/specs/027-free-mode-code/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, quickstart.md

**Tests**: No new tests — rename only; the compiler and existing tests check it (SC-002).

## Format: `[ID] [P?] [Story] Description`

## Phase 1: User Story 1 — One name for the mode everywhere (Priority: P1) 🎯 MVP

**Goal**: The mode is `Mode::Free` in code and called Free mode in comments (FR-001, FR-002); camera-orbit names untouched (FR-003).

**Independent Test**: quickstart.md step 1 finds nothing; the app behaves as build 190.

- [X] T001 [US1] Rename the variant `Orbit` to `Free` in `enum Mode` and every `Mode::Orbit` use in apps/vitrine/src/navigation.rs (lines 21, 65, 221, 226, 332, 334, 345, 356, 365, 399, 544, 825) (FR-001)
- [X] T002 [P] [US1] Change `Mode::Orbit` to `Mode::Free` in the `MODES` table in apps/vitrine/src/menu.rs (FR-001)
- [X] T003 [P] [US1] Change `navigation::Mode::Orbit` to `navigation::Mode::Free` in the focus-lock check in apps/vitrine/src/main.rs (FR-001)
- [X] T004 [US1] Rename the mode in comments: module doc "(orbit, turntable, game)" → "(free, turntable, game)" and "Orbit:" / "Only Orbit pans" → "Free:" / "Only Free pans" in apps/vitrine/src/navigation.rs; "Orbit: the model turns" → "Free: the model turns" in apps/vitrine/src/navigation/space_mouse.rs (FR-002, FR-003)

**Checkpoint**: compiles; no `Mode::Orbit` left.

## Phase 2: Polish & Cross-Cutting Concerns

- [X] T005 Run quickstart.md steps 1–2: grep finds nothing; fmt, clippy, tests pass (SC-001, SC-002)
- [X] T006 Build `scripts/bundle.sh`, `open dist/Vitrine.app`, walk quickstart.md steps 3–4 (SC-003, FR-004)

## Dependencies & Execution Order

- T001 first (defines the variant); T002, T003 parallel after it; T004 any time; T005 → T006 last.

## Parallel Example

```text
T002 apps/vitrine/src/menu.rs
T003 apps/vitrine/src/main.rs
```

## Implementation Strategy

Single story = MVP: T001–T004, verify T005–T006, commit `feat(027)`, merge `--no-ff`, bundle for the owner.
