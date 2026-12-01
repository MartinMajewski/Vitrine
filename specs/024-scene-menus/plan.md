# Implementation Plan: In-scene menu overhaul (ribbon, scene graph, properties)

**Branch**: `024-scene-menus` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/024-scene-menus/spec.md`

## Summary

Replace the floating Scene and Look windows with a docked layout: a ribbon on top (tabs View · Display · Lighting, large icon buttons with labels, collapsible), the scene graph as a collapsible left panel, a collapsible right context panel (Part section from the former preview card, then the active tab's detailed values) and a thin status bar at the bottom; the mode pill floats above the status bar in the 3D view. The ribbon's layout logic (fit, collapse, » overflow, label wrapping) is vendored from SolidCraft; drawing uses Vitrine's tokens.

## Technical Context

**Language/Version**: Rust 2024 (stable)

**Primary Dependencies**: egui/eframe 0.37 (`TopBottomPanel`, `SidePanel`, `CentralPanel`, painter), vitrine-theme (tokens, embedded Phosphor icon font), vendored SolidCraft ribbon layout (MIT OR Apache-2.0)

**Storage**: eframe storage: new key `layout.v1` (ribbon, left, right expanded) replacing `panels.v1`

**Testing**: `cargo test --workspace`; headless egui layout test; vendored `fit` tests; bundle screenshot

**Target Platform**: macOS 27.2+, Apple silicon

**Project Type**: desktop-app

**Performance Goals**: no change to frame time; panels are plain egui

**Constraints**: Constitution V tokens only; minimum window 800 × 500 must keep a usable 3D view; native menu bar (016) unchanged

**Scale/Scope**: `apps/vitrine/src/{main.rs, ribbon.rs (new), panels.rs (new), commands.rs (new, from menu.rs), look.rs, scene_tree.rs, navigation.rs, menu.rs, settings.rs}`, `crates/theme/src/lib.rs` (icon constants), `NOTICE`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status |
|-----------|--------|
| I. Format-agnostic core | Pass: UI only |
| II. Smallest complete change | Pass: egui's own docked panels; ribbon layout vendored instead of rewritten; ribbon commands reuse the menu's `Action` enum and handler |
| III. Tested features | Planned: vendored `fit` tests, ribbon command mapping, layout test at 800 × 500 (no overlap, 3D view share), persistence round trip |
| IV. Spec Kit workflow | Pass: specify → clarify → plan (this) → tasks → analyze → implement |
| V. Corporate design | Pass: tokens for all colours/sizes; icons from the embedded Phosphor font |
| Licence (AGENTS 8) | Vendored file keeps the SolidCraft header and is listed in `NOTICE` |

Post-design re-check: unchanged.

## Project Structure

### Documentation (this feature)

```text
specs/024-scene-menus/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/layout.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
apps/vitrine/src/
├── commands.rs   # Action enum (moved out of the macOS-only menu.rs) + the app's handler, shared by menu and ribbon
├── ribbon.rs     # vendored SolidCraft layout (Fit, Plan, fit, label wrapping) + Vitrine tabs/groups/buttons drawing
├── panels.rs     # Layout state (ribbon/left/right expanded, persisted), left scene panel, right context panel, status bar
├── look.rs       # split: preset/effect toggles (ribbon) and detail sliders (context panel)
├── scene_tree.rs # preview card body becomes `part_details(ui, …)` drawn in the context panel
├── navigation.rs # mode pill drawn at a given point (above the status bar, centred in the 3D view)
├── menu.rs       # uses commands::Action; "Look Panel" → "Properties Panel"
└── main.rs       # panel order: ribbon (top), status bar (bottom), left, right, central 3D view
crates/theme/src/lib.rs   # more Phosphor icon constants
NOTICE                    # SolidCraft ribbon layout entry
```

**Structure Decision**: Single app crate; new modules keep main.rs from growing.

## Complexity Tracking

None.
