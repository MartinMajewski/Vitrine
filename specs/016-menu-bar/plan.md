# Implementation Plan: macOS menu bar

## Structure
- `apps/vitrine/Cargo.toml`: `muda = "0.22"` (macOS target; objc2 0.6 / app-kit 0.3, already in the tree), `default-features = false` (no GTK).
- `apps/vitrine/src/menu.rs` (new): builds the bar once in `App::new` (`init_for_nsapp`, Window/Help menus registered with AppKit), forwards `MenuEvent`s through a channel and wakes egui (`request_repaint`). `Bar::sync(&State)` sets checks/enabled states each frame (cheap setters); `Bar::set_recent(&[PathBuf])` rebuilds Open Recent when the list changes; `Bar::actions()` turns pending events into `Action`s.
- `recent::push(list, path, exists)` (pure, in `menu.rs`): dedupe, newest first, cap 10, keep only existing files; unit tests. The list is saved as `recent.v1`.
- `main.rs`: drops the egui ⌘O/⇧⌘S/⌘, handlers and the Scene panel's buttons; `Done::Loaded` carries the path for the recent list; `show_scene` / `show_look` gate the two windows (saved as `panels.v1`); `App::menu_action` applies each `Action`.
- `navigation.rs`: the pill loses its Settings button (`settings_requested` goes); `frame_model` becomes public; `home_view()` = default yaw/pitch, then frame the model (017 replaces it).
- `settings.rs`: `settings::window` takes a one-shot "open Shortcuts" flag (Help › Keyboard Shortcuts).

## Decisions
- Single keys 1/2/3/F are not menu accelerators: an NSMenu key equivalent without ⌘ would also fire while typing in a text field. The menu items show the key in their title ("Orbit  1" style is not native), so the titles stay plain and Settings › Shortcuts remains the reference.
- Quit uses the standard item, like winit's default menu did, so `on_exit`/`save` run as today.

## Constitution Check
I: no format code. II: one new module, standard menu items, no options. III: unit test for the recent list. V: native menus use system styling (no colours). Pass.
