---
description: "Tasks for 029 Meshy library gallery"
---

# Tasks: Meshy Library Gallery

**Input**: `specs/029-meshy-browser/` (plan, spec, research, data-model, contracts, quickstart)
**Tests**: required by the constitution (III); included per story.
Format: `- [ ] ID [P] [Story] description with path`

## Phase 1: Setup

- [X] T001 Create crate `crates/meshy` (`Cargo.toml`, `src/lib.rs`), add `ureq` (rustls) and `security-framework` (macOS only) and `serde_json`; add `vitrine-meshy` to workspace deps in `Cargo.toml` and to `apps/vitrine/Cargo.toml`; add `image` (png, jpeg, webp) to `apps/vitrine/Cargo.toml`.
- [X] T002 Re-check the real Meshy list response with the owner's API key (one call per kind, page_size 1; ask the owner via AskUserQuestion to supply the key once through the `MESHY_API_KEY` environment variable for this check only, never write it to a file, the repo or logs); save a trimmed, key-free sample as fixture `crates/meshy/tests/fixtures/text-to-3d.json`; update `specs/029-meshy-browser/research.md` R1 and `contracts/meshy-api.md` with the confirmed shape. Also confirm the "Open Meshy dashboard" URL (currently assumed `https://www.meshy.ai/settings/api`) and record it in research.md. If the owner has no models or declines, ask via AskUserQuestion whether to proceed on the documented shape and re-check after T011.

## Phase 2: Foundational (blocks all stories)

- [X] T003 [P] Implement `Kind`, `Item`, `parse_page(json) -> Result<Vec<Item>, Error>` (keep `status == "SUCCEEDED"`; title = name, else prompt, else id; every field except `id` optional) in `crates/meshy/src/item.rs`; unit tests against the fixture, a failed/pending task, a bare array and a wrapped object.
- [X] T004 [P] Implement `merge(existing, new)` (dedup by `id`, sort `created_at` desc) in `crates/meshy/src/item.rs`; unit tests for order, duplicates, empty input.
- [X] T005 [P] Implement `Error::{Unauthorized, Network, Server, Parse}` with plain-language `Display` that never contains the key, in `crates/meshy/src/lib.rs`; test that `Debug`/`Display` of a `Client` hide the key.
- [X] T006 [P] Implement `keychain::{load, store, delete}` (service `net.martinmajewski.vitrine`, account `meshy-api-key`) in `crates/meshy/src/keychain.rs` (non-macOS: compile-time stub returning `None`); test the round-trip with a different test-only account name.
- [X] T007 Implement `Client::{new, verify, page(kind, page_num), fetch(url)}` over blocking `ureq` with `Authorization: Bearer`, page size 24, mapping 401→`Unauthorized`, in `crates/meshy/src/client.rs`; unit-test URL building and status mapping with a pure helper (no network).

**Checkpoint**: `cargo test -p vitrine-meshy` passes.

## Phase 3: User Story 1 - Log in (P1)

**Independent test**: open panel, wrong key → error; valid key → gallery stage; restart → auto login; Log out → form.

- [X] T008 [US1] Add `Action::MeshyPanel` in `apps/vitrine/src/commands.rs`; add `meshy_open: bool` to `App` and the toggle arm in `App::apply` in `apps/vitrine/src/main.rs`.
- [X] T009 [US1] Show two to four inline visual previews (AskUserQuestion preview field) of the ribbon button, the overlay, and the card grid (card size, caption, hover state) (owner picks, AGENTS rule 4) before building UI; record the choice in `specs/029-meshy-browser/plan.md`.
- [X] T010 [US1] Add the "Online Services" group with one button (selected while open) to `groups()` in `apps/vitrine/src/ribbon.rs`; draw the monochrome Meshy mark with painter paths using `vitrine_theme::color` only.
- [X] T011 [US1] Create `apps/vitrine/src/meshy_panel.rs`: `Panel` state (`Session`, `key_input`, `error`), floating `egui::Area` anchored under the ribbon (pattern: `settings::window`, `settings.rs:46`), login form (masked field, Log in, "Open Meshy dashboard" via `ctx.open_url` to `https://www.meshy.ai/settings/api`), verification on a thread via `mpsc`, Keychain store on success, auto-login from Keychain on first show, Log out (Keychain delete). Draw it from `ui()` in `main.rs` next to `settings::window`.
- [X] T012 [US1] Unit-test the pure panel state machine transitions (LoggedOut→Verifying→LoggedIn/err, 401→LoggedOut) in `apps/vitrine/src/meshy_panel.rs`.

## Phase 4: User Story 2 - Browse library (P1)

**Independent test**: logged in → square cards with captions, newest first, load more on scroll, Refresh, empty state.

- [X] T013 [US2] In `meshy_panel.rs`: load first page of all five kinds on a thread, merge with `meshy::merge`, per-kind `{next_page, exhausted}`; Refresh resets; error and empty-state messages; a 401 on any call returns to the logged-out form with "key rejected"; closing the panel mid-load lets the load finish quietly; pure tests for the 401 mapping.
- [X] T014 [US2] In `meshy_panel.rs`: `ScrollArea` grid of square cards (side from panel width; sizes/colours from tokens, add tokens to `assets/design-tokens.json` if needed), single-line truncated caption under each, placeholder when no picture, request next page when scrolled to the end.
- [X] T015 [US2] Lazy thumbnails: fetch only for visible cards (max 4 in flight), `image::load_from_memory` → `ColorImage` → `ctx.load_texture`, handles in `HashMap<id, ThumbState>`; test the pure "which cards need a request" selection in `meshy_panel.rs`.

## Phase 5: User Story 3 - Show in Vitrine (P1)

**Independent test**: click card → "Show in Vitrine" → model opens; Save → Save As; not in Recent; temp folder removed on quit.

- [X] T016 [US3] Card click opens a context menu (`egui::Popup::menu`) with "Show in Vitrine"; emit `MeshyEvent::Show(Item)` in `meshy_panel.rs`; items without a GLB link show a disabled entry with a reason.
- [X] T017 [US3] In `main.rs`: handle `MeshyEvent::Show` through the single `self.job` slot (if busy, show a "wait" message): thread downloads with `Client::fetch` (a 403/404 shows "link expired, press Refresh"; test the mapping), writes `<temp>/vitrine-meshy-<pid>/<id>.glb`, new `Done::Downloaded(PathBuf)` handled in `poll_job` by calling `self.open(path)`.
- [X] T018 [US3] Add pure `is_meshy_temp(path) -> bool` in `apps/vitrine/src/meshy_panel.rs`; make `save()` (`main.rs:342`) call `save_as()` for such paths and `menu::push_recent` (`menu.rs:310`) skip them; unit tests for both.
- [X] T019 [US3] At launch, sweep stale `vitrine-meshy-*` folders left by a crash (unit test on a temp dir); delete this run's temp folder in `on_exit` (keep `navigation::shutdown_space_mouse()`, AGENTS rule 13) and on Log out.

## Phase 6: Polish

- [X] T020 [P] Add the Meshy panel toggle to the macOS View menu in `apps/vitrine/src/menu.rs` if other panels are listed there.
- [X] T021 Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `git grep msy_` finds no key.
- [ ] T022 Build `scripts/bundle.sh`, run the quickstart steps against `open dist/Vitrine.app`, update `NOTICE`/docs for the new dependencies, record the build in HANDOFF.md, then give the owner the path and wait for approval (rules 3, 10, 11).

## Phase 7: Owner feedback on build 220–221

- [X] T023 [US1] Eye toggle beside the key field shows or hides the key, in `apps/vitrine/src/meshy_panel.rs`.
- [X] T024 [US1] Right-click on the key field offers Paste (system clipboard), in `apps/vitrine/src/meshy_panel.rs`.
- [X] T025 [US2] Empty state explains that only API-generated models are listed, with an "Open meshy.ai" button, in `apps/vitrine/src/meshy_panel.rs`.

## Dependencies
Setup → Foundational → US1 → US2 → US3 → Polish (US2/US3 build on the panel from US1). Parallel: T003–T006; T012 with T011 follow-up; T015 with T014; T020 with T019.

## MVP
Phases 1–5 together (all three stories are P1); US1 alone proves login and Keychain.
