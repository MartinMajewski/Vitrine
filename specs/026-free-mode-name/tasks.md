---

description: "Task list for 026 — rename Orbit mode to Free"
---

# Tasks: Rename Orbit mode to "Free"

**Input**: Design documents from `/specs/026-free-mode-name/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, quickstart.md

**Tests**: No new test tasks — the spec adds no logic; existing tests must stay green (SC-002) and the label check is a grep plus a manual bundle check (quickstart.md).

**Organization**: One user story (US1, P1). No setup or foundational work is needed.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to

## Phase 1: User Story 1 — See "Free" as the name of the first navigation mode (Priority: P1) 🎯 MVP

**Goal**: Every place that names the first navigation mode reads "Free" (FR-001–FR-004) with behaviour unchanged (FR-005, FR-006).

**Independent Test**: Open the app; the mode switcher, menu bar mode items and Settings shortcut list read "Free"; pressing 1/Tab works as before.

- [ ] T001 [P] [US1] Change the mode switcher label `(Mode::Orbit, "Orbit", "1")` to `(Mode::Orbit, "Free", "1")` in apps/vitrine/src/navigation.rs (FR-001)
- [ ] T002 [P] [US1] Change the menu bar entry `(Mode::Orbit, "Orbit")` in `MODES` to `(Mode::Orbit, "Free")` in apps/vitrine/src/menu.rs (FR-002)
- [ ] T003 [P] [US1] Change the shortcut list text `"Orbit, Turntable, Game"` to `"Free, Turntable, Game"` in apps/vitrine/src/settings.rs (FR-003)

**Checkpoint**: US1 complete — no user-visible "Orbit" label remains (FR-004); `Mode::Orbit` identifier, key 1, Tab order and start-up mode unchanged (FR-005); settings format untouched (FR-006).

## Phase 2: Polish & Cross-Cutting Concerns

- [ ] T004 Run `grep -rnE '"[^"]*\bOrbit\b' apps crates --include='*.rs'` and confirm no match (SC-001, FR-004)
- [ ] T005 Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; all pass (SC-002)
- [ ] T006 Build `scripts/bundle.sh`, `open dist/Vitrine.app`, walk quickstart.md steps 3–4 (US1 acceptance 1–4, SC-003), then quit via osascript

## Dependencies & Execution Order

- T001–T003 are independent (different files) → parallel.
- T004–T006 run after T001–T003, in order.

## Parallel Example: User Story 1

```text
T001 apps/vitrine/src/navigation.rs
T002 apps/vitrine/src/menu.rs
T003 apps/vitrine/src/settings.rs
```

## Implementation Strategy

US1 is the whole feature and the MVP: do T001–T003, verify with T004–T006, commit `feat(026)`, merge `--no-ff`, hand the bundle to the owner for approval.
