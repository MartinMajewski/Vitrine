# Implementation Plan: Visible Open Errors

**Branch**: `030-visible-errors` | **Date**: 2026-12-04 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/030-visible-errors/spec.md`

## Summary

Opening a file can fail silently: the job spinner and the error are drawn only in the Scene tree panel, which may be collapsed. The status bar's left text will show, in order of priority, the running job (spinner + text), else the last message (danger colour for errors, muted for notes), else the model info as today. The plug-in host's "no plug-in" error will name a plug-in that claims the extension but is turned off and point to Settings › Plug-ins.

## Technical Context

**Language/Version**: Rust 2024
**Primary Dependencies**: egui/eframe 0.37 (existing); no new dependencies
**Storage**: N/A (the disabled-plug-in list already persists)
**Testing**: `cargo test --workspace` — plug-in host integration test, app unit test
**Target Platform**: macOS 27.2+, Apple silicon
**Project Type**: desktop app (workspace: `apps/vitrine`, `crates/plugin-host`)
**Performance Goals**: no measurable cost; the status bar already redraws every frame
**Constraints**: no new windows/toasts (FR-007); colours from tokens (FR-008); core stays format-agnostic (the plug-in name comes from `PluginInfo.name`)
**Scale/Scope**: two files changed, ~40 lines

## Constitution Check

| Principle | Status |
|---|---|
| I. Format-agnostic core | Pass — the host uses the plug-in's own `info.name`; no format knowledge added. |
| II. Smallest complete change | Pass — reuses `App::job`, `App::message`, `muted`, `color("semantic.danger")`, egui `Spinner` and label truncation. |
| III. Tested features | Pass — host test for the turned-off message; app unit test for status-text priority. |
| IV. Spec Kit, one commit per step | Pass. |
| V. Corporate design | Pass — only existing tokens (`semantic.danger`, muted text, `typography.size.xs`). |

Post-design re-check: unchanged, all pass.

## Project Structure

### Documentation (this feature)

```text
specs/030-visible-errors/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/messages.md
└── tasks.md            # /speckit-tasks
```

### Source Code (repository root)

```text
crates/plugin-host/
├── src/lib.rs          # import_with: name a turned-off plug-in in the error
└── tests/stl.rs        # test: STL turned off → new message; unknown ext unchanged
apps/vitrine/src/
└── main.rs             # status bar: job › message › model info, spinner, colour, truncation
```

**Structure Decision**: Change the two existing places; no new modules.

## Complexity Tracking

None.
