# Feature Specification: macOS menu bar

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Use Vitrine like a Mac app (P1)
Martin opens, exports and quits from the menu bar with the usual shortcuts (⌘O, ⇧⌘S, ⌘,, ⌘Q, ⌘H, ⌘M). The Scene panel no longer carries Open/Export buttons and the mode pill no longer carries a Settings button; the menus own those commands.
**Acceptance**: Every command reachable before is reachable from a menu; ⌘O opens the file dialog, ⇧⌘S exports (greyed out with no model), ⌘, opens Settings, ⌘Q quits cleanly.

### User Story 2 — Open Recent (P1)
File › Open Recent lists the last 10 opened models, newest first, and survives a relaunch. Clear Menu empties it.
**Acceptance**: Opening A, B, A lists A, B. A file deleted from disk no longer appears. An 11th file drops the oldest.

### User Story 3 — View menu mirrors the app (P2)
View holds the camera modes (Orbit 1, Turntable 2, Game 3), Frame Model (F), Home View, the display modes (Textured, Colours Only, Wireframe, Hide Back Edges), Lighting › Studio/Sky/Night/Flat, and Scene Panel / Look Panel / Statistics toggles. Check marks follow the app, whichever way a setting was changed (pill, Look panel, keys, menu).
**Acceptance**: Pressing 2 checks Turntable in the menu; choosing Wireframe in the menu selects it in the Look panel; hiding the Look panel via the menu persists across a relaunch.

### User Story 4 — Window and Help (P3)
Window: Minimize, Zoom, Bring All to Front. Help › Keyboard Shortcuts opens Settings with the Shortcuts section open.

### Edge Cases
- Single keys 1/2/3/F keep working through the viewport (menus show them as hints only); they are not swallowed while typing in a text field.
- Wireframe and Hide Back Edges are disabled when the GPU can't draw wireframes; Hide Back Edges is disabled unless Wireframe is on.
- Export and Frame Model are disabled with no model; Open/Open Recent wait while a file is already loading (same as today).
- Home View in 016 resets the camera to the default view of the model; 017 refines it.
- With both panels hidden, the empty state is still discoverable via File › Open… and drag-and-drop.

## Requirements
- **FR-001** Native menu bar with the menus Vitrine, File, View, Window, Help and the items above.
- **FR-002** ⌘O, ⇧⌘S and ⌘, are handled only by the menus (no duplicate in-window handling).
- **FR-003** Open Recent: at most 10 entries, newest first, no duplicates, missing files dropped, persisted, Clear Menu.
- **FR-004** Scene and Look panels can be hidden and shown; their visibility is persisted.
- **FR-005** Menu check marks and enabled states reflect current app state every frame.
- **FR-006** The Scene panel's empty state says "File › Open… or drop a model here."

### Key Entities
- **Recent list**: ordered file paths, newest first, max 10.

## Success Criteria
- **SC-001** Unit test: the recent-list update dedupes, orders newest first, caps at 10, drops missing files.
- **SC-002** In the bundled app every menu item performs its action; quit via ⌘Q causes no "reopen windows" prompt on the next launch.

## Assumptions
- Menus are macOS-only; the app targets macOS only (constitution).
- The pill keeps the camera mode buttons; the Look panel keeps all its controls (owner's decision, 2026-12-01).
