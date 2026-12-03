# Tasks: Visible Open Errors

**Input**: Design documents from `specs/030-visible-errors/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/messages.md, quickstart.md
**Tests**: Required by Constitution III (new logic gets a test).

## Phase 1: Setup

None — no new dependencies or files.

## Phase 2: Foundational

None — the status bar and the host error each stand alone.

## Phase 3: User Story 1 + 2 — Status bar shows job and message (P1/P2) 🎯 MVP

US1 (message) and US2 (job) are the same priority rule in one function, so they share a phase.

**Goal**: The status bar's left text shows the running job (spinner + text), else the last message (danger colour if an error, muted if a note), else the model info.
**Independent Test**: Collapse the Scene tree panel, open `model.xyz` → error in the status bar; open a large model → spinner and "Opening …" in the status bar.

- [ ] T001 [US1] Add a unit test `status_left_prefers_job_then_message_then_model` in the `tests` module of apps/vitrine/src/main.rs: job text wins over a message; a message (error or note, with its flag) wins over model info; with neither, the model info is returned unchanged.
- [ ] T002 [US1] In apps/vitrine/src/main.rs, add a free function `status_left(job: Option<&str>, message: Option<&(String, bool)>, model: String) -> (String, Option<bool>)` (`Some(true)` = error, `Some(false)` = note/job, `None` = model info) and use it from `App::status_text` with `self.job` text and `self.message`; also return whether a job runs.
- [ ] T003 [US2] In the status bar in apps/vitrine/src/main.rs (`egui::Panel::bottom("status-bar")`), draw an egui `Spinner` sized `typography.size.xs` before the text while a job runs; colour error text with `color("semantic.danger")`, keep notes and model info muted; make the left label `.truncate()` so the right-hand frame time keeps its place.

**Checkpoint**: Status bar feedback works with the Scene tree panel collapsed.

## Phase 4: User Story 3 — Name a turned-off plug-in (P2)

**Goal**: Opening a file whose only plug-in is turned off reads "The {name} plug-in is turned off — turn it on in Settings › Plug-ins" (contracts/messages.md).
**Independent Test**: Turn STL off, open an `.stl` file, read the message.

- [ ] T004 [P] [US3] Add test `turned_off_plugin_is_named` in crates/plugin-host/tests/stl.rs: with `net.martinmajewski.vitrine.stl` disabled via `set_enabled(id, false)`, importing `cube-ascii.stl` returns exactly `The STL plug-in is turned off — turn it on in Settings › Plug-ins`; the existing `unknown_extension` test keeps `No plug-in opens .xyz files`.
- [ ] T005 [US3] In `PluginHost::import_with` in crates/plugin-host/src/lib.rs, when `for_extension` finds no enabled importer, look for a turned-off plug-in with `can_import` that claims the extension (lowercased) and return the new message with its `info.name`; otherwise keep `No plug-in opens .{ext} files`.

**Checkpoint**: Both stories work independently.

## Phase 5: Polish

- [ ] T006 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] T007 Build `scripts/bundle.sh`, open `dist/Vitrine.app`, and walk through quickstart.md by hand (collapsed Scene tree, STL turned off, large STL loading).

## Dependencies & Execution Order

- Phase 3 (T001 → T002 → T003) and Phase 4 (T004 → T005) touch different files and can run in parallel.
- Phase 5 after both.

## Parallel Example

```text
T001–T003 (apps/vitrine/src/main.rs)  ∥  T004–T005 (crates/plugin-host)
```

## Implementation Strategy

MVP = Phase 3 (the status bar alone fixes "no feedback"). Phase 4 makes the message correct. One commit per phase.
