# Implementation Plan: Name the Free mode "Free" in code too

**Branch**: `027-free-mode-code` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/027-free-mode-code/spec.md`

## Summary

Rename the enum variant `navigation::Mode::Orbit` to `Mode::Free` and its users, plus the four comments that name the mode. Camera-orbit names (`OrbitCamera`, `self.orbit`, orbit target, orbit drag) stay.

## Technical Context

**Language/Version**: Rust 2024

**Primary Dependencies**: none new

**Storage**: N/A — the mode is not saved; View-menu item ids (`mode.{m:?}` → `mode.Free`) live only in memory

**Testing**: compiler (every use must be renamed), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`

**Target Platform**: macOS 27.2+

**Project Type**: desktop-app

**Performance Goals**: N/A

**Constraints**: no behaviour change (FR-004)

**Scale/Scope**: 13 identifier uses in 3 files, 4 comments in 2 files

## Constitution Check

| Principle | Status |
|---|---|
| I. Format-agnostic core | Pass — not touched |
| II. Smallest complete change | Pass — rename only, no new code |
| III. Tested features | Pass — no new logic; existing tests (incl. navigation tests at navigation.rs:825) cover the renamed variant |
| IV. Spec Kit workflow | Pass — worktree `.worktrees/027-free-mode-code`, one commit per step |
| V. Corporate design | Pass — no UI change |

Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/027-free-mode-code/
├── plan.md, research.md, data-model.md, quickstart.md, tasks.md
```

No `contracts/`: no external interface changes.

### Source Code

```text
apps/vitrine/src/
├── navigation.rs              # enum variant, its uses, module doc (line 1), comments at 208 and 219
├── navigation/space_mouse.rs  # comment at 198 ("Orbit: the model turns …")
├── menu.rs                    # MODES entry
└── main.rs                    # focus-lock check at 490
```

**Structure Decision**: rename in place.

## Complexity Tracking

None.
