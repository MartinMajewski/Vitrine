# Research: Free Camera Controls and Camera Mode Sub-Menus

**Feature**: `031-free-camera-controls` | **Date**: 2026-12-27

## 1. Upright Leveling and Pole Handling in `OrbitCamera`

- **Decision**: Implement `OrbitCamera::level_upright(&mut self)` by delegating to `self.look_along(self.orientation * Vec3::Z)`.
- **Rationale**: `OrbitCamera::look_along` already constructs a right-handed upright basis aligned to world `+Z` for any eye-side direction `z`, preserves `self.target` and `self.distance`, and applies Vitrine's established CAD pole convention (`|z.z| > 0.9999` uses `+Y` up from above and `-Y` up from below, verified by `focus_tests::pole_views_keep_front_towards_the_viewer_side`). Running `level_upright()` inside `Navigation::fly_to` automatically gives a smooth 0.4 s eased slerp transition and honors macOS Reduce Motion.
- **Alternatives considered**: Projecting world `+Z` orthogonally onto the camera's XY plane manually. Rejected because it duplicates `look_along` and would require re-specifying pole fallback behavior.

## 2. Upright Horizontal Lock in Free Mode with Pivot Preservation

- **Decision**: When `Mode::Free` has `camera_settings.upright_lock == true`, compute the orientation delta using `OrbitCamera::turntable(rotate)` for mouse/keyboard/gamepad rotation and `set_yaw_pitch(yaw + motion.yaw, pitch + motion.pitch)` for SpaceMouse rotation (ignoring `motion.roll`), then apply the existing `orbit_about(pivot, turn)` step.
- **Rationale**: In `Navigation::update`, `turn = new_orientation * old_orientation.inverse()` applied via `orbit_about(pivot, turn)` rotates both `target` and `orientation` around the active Free pivot (either the double-click focus-locked part center or the ground pivot). This preserves Free mode's panning, arbitrary pivot, and focus lock while guaranteeing an upright horizon with pitch safely clamped to `±89°`. When `upright_lock` is toggled from `false` to `true`, calling `self.level_upright()` smoothly levels any existing roll before subsequent upright turns.
- **Alternatives considered**: Clamping roll after `trackball()`. Rejected because post-hoc roll removal causes uneven drag speed near high elevations and diverges from Turntable's clean yaw/pitch feel.

## 3. Embedded Phosphor Icon Codepoint Verification

- **Decision**: Add `pub const GEAR: &str = "\u{e270}";` to `crates/theme/src/lib.rs`.
- **Rationale**: Direct inspection of `crates/theme/assets/Phosphor.ttf`'s `cmap` table confirmed `U+E270` (`gear`, glyph ID 334) is present in the bundled font. Using the embedded Phosphor font avoids missing-glyph boxes and obeys Constitution V.
- **Alternatives considered**: Using Unicode `⚙` (`U+2699`). Rejected per `HANDOFF.md` ("Arial and egui's bundled fonts lack ▣ △ ◆ ⚙ — use Phosphor").

## 4. Properties Inspector Sidebar Layout for 3D Mouse & Gamepad

- **Decision**: Render the 3D Mouse settings inside the 280 pt Properties inspector using compact two-line stacked axis cards (Line 1: axis name, live deflection bar, Reverse checkbox; Line 2: Action combo box, speed DragValue, Lin/Prog/Degr toggle) inside a collapsible section, alongside collapsible `Zoom & Dolly` and `Gamepad` sections.
- **Rationale**: The old modal 6-column `egui::Grid` in `settings.rs` required ~650 pt horizontally and would overflow the 280 pt docked Properties panel. Stacked axis cards preserve every existing 3D mouse control and live meter while fitting cleanly at 280 pt without horizontal scrolling.
- **Alternatives considered**: Wrapping the 6-column grid in a horizontal `ScrollArea`. Rejected because horizontal scrolling inside a vertical inspector sidebar degrades usability and hides controls.

## 5. Properties Inspector Focus State and Storage Compatibility

- **Decision**: Keep `panels::Layout` serialization (`layout.v1`) unchanged and hold `inspector_camera: bool` as runtime UI state on `App`. Clicking the dock cog button (or the link in `Cmd+,` Settings) sets `layout.right = true` and `inspector_camera = true`; clicking a ribbon tab sets `inspector_camera = false`. A small header switch in the Properties panel lets the user return to ribbon-tab properties or open Camera settings directly.
- **Rationale**: Side panels always start collapsed on launch (`Layout::load` resets `left` and `right` to `false`), so runtime state avoids any migration risk on `layout.v1`. Camera preferences live in dedicated `camera_settings.v1` and `gamepad_settings.v1` keys with `#[serde(default)]`, keeping `cap_settings.v2` untouched and 100% backward-compatible.
- **Alternatives considered**: Adding a `Tab::Camera` variant to `panels::Tab`. Rejected because Camera is controlled by the bottom viewport dock rather than a top ribbon tab, and mutating `Tab` would alter persisted `layout.v1` enum variants.
