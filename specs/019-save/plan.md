# Implementation Plan: Save and Save As

**Branch**: `019-save` | **Date**: 2026-12-01 (backfilled) | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/019-save/spec.md`

## Summary

Replace File › Export… with Save (⌘S, write back to the open file in its own format) and Save As… (⇧⌘S, the former export dialog). The app keeps the open file's path instead of only its name; the existing export job is reused by both commands, and a successful save updates the open path. Clarified 2026-12-01: Save As lists only formats whose plug-in can write and is turned on; Save opens Save As when the open file's format can't be written.

## Technical Context

**Language/Version**: Rust 2024 (stable)

**Primary Dependencies**: egui/eframe 0.37, muda 0.22 (native menu), rfd 0.18 (save dialog, confirmation), vitrine-plugin-host (export through WASM plug-ins)

**Storage**: Files on disk chosen by the owner; no app storage change

**Testing**: `cargo test --workspace`; manual check in `dist/Vitrine.app`

**Target Platform**: macOS 27.2+, Apple silicon

**Project Type**: desktop-app

**Performance Goals**: Save runs off the UI thread like the former export; the UI stays at 60 fps

**Constraints**: No format code in the app (Constitution I); companion files never overwritten without confirmation (018)

**Scale/Scope**: 3 files in `apps/vitrine/src`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status |
|-----------|--------|
| I. Format-agnostic core | Pass: writing goes through the plug-in host by file extension |
| II. Smallest complete change | Pass: the export function is split into dialog + `save_to`; no new types besides two menu actions |
| III. Tested features | Menu ids tested (T009). New: `export_formats` and the Save fallback check get unit tests |
| IV. Spec Kit workflow | Backfilled: spec, checklist, plan, tasks and analysis regenerated through the skills after implementation |
| V. Corporate design | Pass: no new UI colours |

Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/019-save/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/file-commands.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
apps/vitrine/src/
├── menu.rs       # Action::Save / Action::SaveAs, items "save" ⌘S and "save_as" ⇧⌘S
├── main.rs       # open document path; save() (falls back to save_as), save_as(), save_to(path); Done::Saved(path);
│                 # export_formats(host): enabled writable plug-ins → dialog filters (tested)
└── settings.rs   # Shortcuts table rows
```

**Structure Decision**: Single desktop app crate; the change stays inside `apps/vitrine`.

## Complexity Tracking

None.
