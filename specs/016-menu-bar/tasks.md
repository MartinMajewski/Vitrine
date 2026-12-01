# Tasks: macOS menu bar
- [x] T001 `recent::push` + unit tests (FR-003, SC-001)
- [x] T002 `menu.rs`: build the bar, event channel + repaint, `sync`, `set_recent`, `actions` (FR-001, FR-005)
- [x] T003 `main.rs`: apply actions; drop egui ⌘O/⇧⌘S/⌘, and the Scene panel buttons; new empty-state text; recent list saved (FR-002, FR-006)
- [x] T004 Hideable Scene/Look panels, saved (FR-004)
- [x] T005 `navigation.rs`: remove the pill's Settings button; public `frame_model`, `home_view`
- [x] T006 Help › Keyboard Shortcuts opens Settings with Shortcuts open
- [x] T007 fmt, clippy, tests; bundle; check every menu in `dist/Vitrine.app` (SC-002)
- Checked in the bundle (build 95) via System Events: all five menus; View › Turntable, Wireframe, Look Panel, Statistics change the app and their checks follow; Hide Back Edges checked with Wireframe; Export disabled with no model, enabled after File › Open Recent › parts.obj; Open Recent and the hidden Look panel survive quit + relaunch. Not checked by hand: Help › Keyboard Shortcuts unfolding Shortcuts (no screen capture here), ⌘ shortcuts typed on the keyboard, the About panel.
