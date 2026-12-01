# Research: In-scene menu overhaul

## Ribbon source (owner's choice)
- **Decision**: vendor SolidCraft `crates/ui-kit/src/ribbon.rs` layout part (`Fit`, `ButtonSize`, `PanelSize`, `Plan`, `panel_width`, `fit`, label wrapping helpers) with its tests; draw with Vitrine tokens.
- **Rationale**: same fit/collapse/overflow behaviour as SolidCraft without pulling its theme, registry and viewport crates (the drawing half references them 66 times).
- **Alternatives considered**: depend on `solidcraft-ui-kit` (≈20 crates, vendored egui, cross-repo coupling); own ribbon without fitting (narrow windows would scroll).

## Docking
- **Decision**: egui `TopBottomPanel` (ribbon, status bar) and `SidePanel` (left, right), shown before the `CentralPanel` 3D view; collapsed panels become a 20 pt edge strip with an expand button.
- **Rationale**: egui computes the remaining central rect, so the view cube, axes and scale bar (drawn relative to the viewport rect) move with no extra code.

## Commands
- **Decision**: move `menu::Action` to a platform-independent `commands.rs`; the ribbon returns `Action`s handled by the existing `menu_action` (renamed `apply`).
- **Rationale**: one handler for menu and ribbon; no duplicated behaviour.
- **New actions**: `StandardView(dir)`, `ToggleGrid`, `ToggleShadows`, `ToggleAo`, `ToggleSky`, `ToggleRibbon`.

## Grid toggle
- **Decision**: Display › Grid hides the ground lines by passing transparent grid colours to the renderer (no shader change).

## Context panel content
- **Decision**: Part section = former preview card body (texture with R/G/B/A, material sphere, name, visibility); below it the active tab's details: Lighting → key/fill/rim, shadows, AO, environment, exposure; Display → wireframe options; View → statistics.

## Persistence
- **Decision**: `layout.v1` = `[ribbon, left, right]` expanded flags + active tab; `panels.v1` is read once as a fallback for left/right.
