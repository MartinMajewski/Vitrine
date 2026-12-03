# Implementation Plan: Meshy Library Gallery

**Branch**: `029-meshy-browser` (worked on `MartinMajewski/meshy-browser`) | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

## Summary

A floating panel under the ribbon, opened from a new "Online Services" ribbon group, logs in with a Meshy API key (Keychain), lists finished models as a paged grid of square cards, and on "Show in Vitrine" downloads the GLB into a temp folder and opens it through the existing `App::open` path. Network and Keychain code live in a new egui-free crate `crates/meshy`; UI in `apps/vitrine/src/meshy_panel.rs`.

## Technical Context

**Language/Version**: Rust 2024 (1.95), egui/eframe 0.37
**Primary Dependencies**: new `ureq` (blocking HTTPS, rustls) and `security-framework` (Keychain) in `crates/meshy`; `serde_json` (already workspace); `image` (already in workspace via render) for thumbnails
**Storage**: Keychain item `net.martinmajewski.vitrine` / `meshy-api-key`; downloads in a per-run temp folder, deleted on exit and on Log out
**Testing**: `cargo test --workspace`; pure unit tests for JSON parsing, merge/sort/filter, paging, key redaction, temp-path rule (no network in tests)
**Target Platform**: macOS 27.2+, Apple silicon
**Project Type**: desktop app (workspace of crates)
**Performance Goals**: first page < 5 s; UI never blocks (threads + `mpsc`, as `App::job`)
**Constraints**: no network in plug-ins; colours/sizes from tokens; key never logged
**Scale/Scope**: libraries of thousands; page size 24 per kind, thumbnails lazy

## Constitution Check

- I Format-agnostic core: PASS. The GLB goes through the existing plug-in import; no parsing added.
- II Smallest change: PASS with note. Two new deps (justified in research.md); blocking `ureq` avoids an async runtime.
- III Tests: PASS, tests planned for all new logic.
- IV Spec Kit + commit per step: PASS.
- V Design tokens: PASS; new tokens only if needed (e.g. card size), added to `assets/design-tokens.json`.
- Secrets in Keychain: PASS. Plug-in no-network rule: PASS (network only in the host crate).
- Review gate: bundle + owner approval before next set.
Re-checked after design: no violations.

## Project Structure

### Documentation
```text
specs/029-meshy-browser/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/meshy-api.md
└── tasks.md   (next step)
```

### Source Code
```text
crates/meshy/                 # new: no egui
├── Cargo.toml
└── src/{lib.rs, client.rs, item.rs, keychain.rs}
apps/vitrine/src/
├── meshy_panel.rs            # new: panel state + UI
├── main.rs                   # meshy_open, MeshyPanel action, downloaded-file job, Save rule, temp cleanup in on_exit
├── commands.rs               # Action::MeshyPanel
├── ribbon.rs                 # "Online Services" group + Meshy mark button
└── menu.rs                   # push_recent skips the temp folder
assets/design-tokens.json     # tokens only if missing
```
**Structure Decision**: network/Keychain in its own crate (testable, keeps `main.rs` thin); UI beside the other app modules.

## Complexity Tracking

None.

## UI decision (T009, owner, 2026-12-03)

- Ribbon: a new fourth tab "Online" holds the "Online Services" group with the Meshy button (monochrome mark).
- Gallery: overlay anchored at the viewport's top-left under the ribbon, about 420 pt wide, full height to the status bar, 3 columns of square cards with a one-line caption and a hover outline.
