# Quickstart Validation Guide: Free Camera Controls and Camera Mode Sub-Menus

**Feature**: `031-free-camera-controls` | **Date**: 2026-12-27

## Prerequisites

- Worktree checked out at `.worktrees/031-free-camera-controls`
- Sample model available in `samples/` (e.g., `samples/parts.obj` or `samples/torus.stl`)

## Automated Verification

Run from `.worktrees/031-free-camera-controls`:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

All existing and new tests (camera upright leveling, Free upright lock, zoom/dolly inversion & scaling, gamepad mapping, storage round-trips, and 800×500 layout checks) must pass with zero warnings.

## Manual Verification in `dist/Vitrine.app`

Build and launch the macOS app bundle:

```bash
scripts/bundle.sh
open dist/Vitrine.app
```

Verify each user journey:

1. **Default Free mode & upright horizontal lock (US1)**:
   - Open a model from `samples/`.
   - Confirm the bottom floating dock shows `Free` selected on row 1 and the Free sub-menu on row 2 (`Upright lock` checked, `Reset up` button, `Invert zoom` unchecked, cog icon).
   - Drag in circles and diagonally across the viewport; confirm the horizon stays level with world `+Z`.
2. **Trackball roll & Reset upright (US1)**:
   - Uncheck `Upright lock` and drag diagonally to roll the view sideways or upside down.
   - Click `Reset up`; confirm the camera smoothly levels back to world `+Z` while keeping the same viewing direction and distance (and preserves double-click focus lock if active).
   - Roll again, then re-check `Upright lock`; confirm the camera levels automatically.
3. **Zoom invert (US1)**:
   - Check `Invert zoom` and scroll/pinch; confirm zoom direction reverses immediately.
4. **Mode sub-menus (US2)**:
   - Switch to `Turntable` (click or press `2`); confirm row 2 displays `Spin` and the cog icon.
   - Switch to `Game` (click or press `3`); confirm row 2 displays the Game sub-menu with the cog icon and does not overlap the crosshair or minimap.
   - Resize window to minimum (800×500) with both side panels expanded; confirm no overlap.
5. **Properties Camera inspector & persistence (US3)**:
   - Collapse the right Properties panel, then click the cog icon in the bottom sub-menu; confirm Properties expands directly to Camera settings (`Zoom & Dolly`, `3D Mouse`, `Gamepad`).
   - Verify `Invert zoom` and `Upright lock` stay synchronized between the sub-menu and Properties.
   - Adjust zoom speed, dolly speed/invert, a 3D mouse axis, and a gamepad option; confirm live effect and zero horizontal clipping at default panel width.
   - Open `Vitrine › Settings…` (`Cmd+,`); confirm Plug-ins, Display, and Shortcuts remain, no duplicate 3D mouse table appears, and clicking the Camera button opens Properties to Camera settings.
   - Quit cleanly (`osascript -e 'tell application "/abs/path/dist/Vitrine.app" to quit'`) and relaunch; confirm all camera, zoom/dolly, 3D mouse, and gamepad preferences persisted.
