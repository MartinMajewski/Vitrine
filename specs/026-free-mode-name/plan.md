# Implementation Plan: Rename Orbit mode to "Free"

**Branch**: `026-free-mode-name` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/026-free-mode-name/spec.md`

## Summary

Change the three user-visible labels of the first navigation mode from "Orbit" to "Free": the in-scene mode switcher, the menu bar's mode items, and the "1 2 3" line of the Settings shortcut list. The internal `Mode::Orbit` variant, its behaviour, key binding and start-up default stay as they are.

## Technical Context

**Language/Version**: Rust 2024 (workspace toolchain)

**Primary Dependencies**: egui/eframe 0.37 (existing; no new dependency)

**Storage**: N/A — the navigation mode is not persisted (checked: `settings.rs` stores no mode)

**Testing**: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`; manual check in `dist/Vitrine.app`

**Target Platform**: macOS 27.2+, Apple silicon

**Project Type**: desktop-app

**Performance Goals**: N/A (text only)

**Constraints**: label must fit the mode switcher at minimum window size ("Free" is shorter than "Orbit", so it fits)

**Scale/Scope**: 3 string literals in 3 files

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status |
|---|---|
| I. Format-agnostic core | Pass — no format code touched |
| II. Smallest complete change | Pass — 3 string edits; internal enum name kept (renaming it would touch ~12 lines for no user-visible gain) |
| III. Tested features | Pass — no new logic; existing navigation tests must stay green; fmt/clippy/test run before done |
| IV. Spec Kit workflow | Pass — specify → clarify → plan → tasks → analyze → implement, one commit each, worktree `.worktrees/026-free-mode-name` |
| V. Corporate design | Pass — no colours or sizes change |
| Review gate: UI previews | Pass — the owner named the exact label; no design choice left to preview |

Post-design re-check: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/026-free-mode-name/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── tasks.md             # /speckit-tasks
```

No `contracts/`: the feature changes no interface exposed to other systems (plug-in WIT, files, settings format are untouched).

### Source Code (repository root)

```text
apps/vitrine/src/
├── navigation.rs   # mode switcher pill: (Mode::Orbit, "Orbit", "1") → "Free"
├── menu.rs         # MODES table for the macOS menu bar → "Free"
└── settings.rs     # shortcut list line "Orbit, Turntable, Game" → "Free, Turntable, Game"
```

**Structure Decision**: edit the three existing literals in place; no shared label constant (two tables plus one sentence, Constitution II).

## Complexity Tracking

None.
