---
description: "Tasks for 019 Save and Save As (backfilled; T001–T008 done in build 129)"
---

# Tasks: Save and Save As

**Input**: Design documents from `/specs/019-save/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/file-commands.md, quickstart.md

**Tests**: Constitution III requires tests for new logic; T009 adds the one that was missing.

**Organization**: Tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

None: the app crate and the export job already exist.

---

## Phase 2: Foundational

- [x] T001 Keep the open file's path (not only its name) in the open document and show its file name in the Scene panel, in apps/vitrine/src/main.rs
- [x] T002 Split the former export into a dialog part and `save_to(path)` (runs the plug-in export off the UI thread, confirms differing companion files, writes) in apps/vitrine/src/main.rs

**Checkpoint**: both commands can call `save_to`.

---

## Phase 3: User Story 1 - Save writes back to the open file (P1) 🎯 MVP

**Goal**: ⌘S rewrites the open file in its own format, no dialog.

**Independent Test**: quickstart step 3.

- [x] T003 [US1] `save()` calls `save_to` with the open path in apps/vitrine/src/main.rs
- [x] T004 [US1] Menu item "Save" ⌘S → `Action::Save`, enabled only with a model, in apps/vitrine/src/menu.rs

---

## Phase 4: User Story 2 - Save As picks a new name and format (P1)

**Goal**: ⇧⌘S opens the save dialog; success makes the new file the open document.

**Independent Test**: quickstart step 4.

- [x] T005 [US2] `save_as()` opens the dialog in the model's folder, name pre-filled, one filter per writable format, then `save_to` in apps/vitrine/src/main.rs
- [x] T006 [US2] `Done::Saved(path)` replaces the open path only on success (data-model: "a failed save keeps it") in apps/vitrine/src/main.rs
- [x] T007 [US2] Menu item "Save As…" ⇧⌘S → `Action::SaveAs` replaces "Export…" in apps/vitrine/src/menu.rs

---

## Phase 5: User Story 3 - Commands are discoverable (P2)

- [x] T008 [P] [US3] Shortcuts rows "Cmd+S Save" and "Cmd+Shift+S Save As" in apps/vitrine/src/settings.rs

---

## Phase 6: Polish & Cross-Cutting Concerns

- [x] T009 [P] Move the fixed menu-id mapping out of `Bar::action` into a free function and unit-test that "save" → `Action::Save` and "save_as" → `Action::SaveAs` (Constitution III) in apps/vitrine/src/menu.rs
- [x] T010 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `scripts/bundle.sh`
- [ ] T011 Owner runs quickstart.md in the bundle (not possible from the agent: no Accessibility access)

## Dependencies & Execution Order

- T001 → T002 → US1 (T003, T004) and US2 (T005–T007); US3 (T008) is independent.
- T009 only touches menu.rs tests; T011 needs the bundle.

## Parallel Example

T008 and T009 touch different files and can run together.

## Implementation Strategy

MVP is US1 (Save in place); US2 restores format conversion; US3 is labelling.
