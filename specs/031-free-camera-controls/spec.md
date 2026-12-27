# Feature Specification: Free Camera Controls and Camera Mode Sub-Menus

**Feature Branch**: `031-free-camera-controls`

**Created**: 2026-12-27

**Status**: Implemented

**Input**: User description: "Orbit should be the default behavior. The Camera options should get a sub-menu that opens underneath the camera modes allowing to change the camera mode's behavior. The free camera should get the upright horizontal lock, a reset upright vector button, and a zoom invert checkbox. Moreover each camera submenu should have a settings button (cog or wrench) that opens the properties inspector panel to the right, where more advanced settings can be accessed and saved as preferences in the app. In those advanced settings 3D mouse, gamepad mappings, zoom or dolly behavior should reside."

## Clarifications

### Session 2026-12-27

- Q: Which placement and visibility behavior do you want for the camera mode sub-menu? → A: Option A — Two-row bottom floating dock (always shows the active mode's sub-menu directly underneath `Free | Turntable | Game` above the status bar).
- Q: What should the default state of Upright horizontal lock be in Free mode? → A: Upright horizontal lock ON by default (Free mode orbits upright around +Z by default; unchecking enables free trackball roll).
- Q: How should advanced Camera settings in the Properties inspector relate to the Settings window (`Cmd+,`)? → A: Single home in the Properties inspector (clicking the cog opens Camera settings in Properties; Settings `Cmd+,` keeps Plug-ins, Display, Shortcuts and links to Camera Properties).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Free Camera Upright Horizon Lock, Reset Upright, and Zoom Invert (Priority: P1)

The user views a 3D model in Free mode (the default orbit camera mode) and controls how the camera turns and zooms directly from a sub-menu beneath the camera mode switcher. By default, upright horizontal lock is enabled so orbiting keeps the horizon level around world up (+Z). The user can uncheck upright horizontal lock to allow unconstrained trackball roll. When the view is rolled or tilted off upright, the user can click a reset upright button to level the camera horizon without losing the current viewing direction or distance. The user can also toggle a zoom invert checkbox so scrolling and zoom gestures reverse direction immediately.

**Why this priority**: Improving the Free camera rotation feel and quick behavior controls is the primary user request and delivers immediate value on every model inspection.

**Independent Test**: Open a model in Free mode, verify default upright orbiting, disable upright horizontal lock to roll the camera, click the reset upright button to level the view, and toggle zoom invert while scrolling to confirm immediate reversal.

**Acceptance Scenarios**:

1. **Given** Vitrine launches with a model open, **When** the user drags in the viewport without changing modes, **Then** the camera uses Free orbit mode with upright horizontal lock enabled by default so the horizon stays level around world +Z.
2. **Given** Free mode with upright horizontal lock enabled, **When** the user orbits horizontally and vertically (including past steep elevations), **Then** the horizon stays level with world up and the view does not roll unintentionally.
3. **Given** Free mode with upright horizontal lock disabled, **When** the user drags diagonally or rolls with a 3D mouse, **Then** the camera rotates freely like a trackball and can roll.
4. **Given** a rolled camera orientation in Free mode, **When** the user activates the reset upright button, **Then** the camera levels its up axis to world +Z while preserving the current target, viewing direction (or closest non-degenerate pole convention), and distance.
5. **Given** Free mode, **When** the user toggles the zoom invert checkbox and scrolls or pinches, **Then** pointer zoom direction reverses immediately and remains inverted until unchecked (while `+`/`−` keys keep semantic zoom in/out and Gamepad triggers follow Gamepad's own invert toggle).

---

### User Story 2 - Camera Mode Sub-Menu Underneath Camera Modes (Priority: P1)

At the bottom center of the 3D viewport (above the status bar), the camera mode switcher is a two-row floating dock: the top row selects the camera mode (`Free`, `Turntable`, `Game`) and the second row directly underneath always shows the contextual sub-menu for the active mode along with a settings button (cog icon). Switching between Free, Turntable, and Game updates the sub-menu row immediately.

**Why this priority**: The sub-menu is the entry point for all Free camera quick controls, Turntable's Spin toggle, and access to advanced camera settings.

**Independent Test**: Switch between Free, Turntable, and Game modes via the mode switcher or keys 1/2/3 and verify the sub-menu row underneath updates for each mode, fits at the minimum window size (800×500), and does not block viewport interaction outside its bounds.

**Acceptance Scenarios**:

1. **Given** Free mode is active, **When** the user views the bottom floating camera dock, **Then** the sub-menu row underneath `Free | Turntable | Game` displays the upright horizontal lock checkbox, the reset upright button, the zoom invert checkbox, and a cog settings button.
2. **Given** Turntable mode is active, **When** the user views the bottom floating camera dock, **Then** the sub-menu row underneath displays Turntable's Spin toggle and the cog settings button.
3. **Given** Game mode is active, **When** the user views the bottom floating camera dock, **Then** the sub-menu row underneath displays the Game mode status/controls and the cog settings button without obstructing the crosshair or minimap.
4. **Given** the viewport is resized to the minimum window size (800×500), **When** the two-row dock is shown, **Then** all controls remain legible, clickable, and clear of the status bar, axis indicator, scale bar, and view cube.

---

### User Story 3 - Advanced Camera Settings in the Right Properties Inspector (Priority: P2)

From any camera mode's sub-menu, the user clicks the cog settings button to open the right-side Properties inspector panel directly to the dedicated **Camera** inspector section (the single home for camera device and behavior preferences). In this inspector, the user configures zoom and dolly behavior, 3D mouse axes and curves, and gamepad mappings and sensitivity/inversion. The Settings window (`Cmd+,`) retains Plug-ins, Display, and Shortcuts and provides a direct link/button to open Camera settings in the Properties inspector instead of duplicating 3D mouse controls. All changes apply live and persist automatically across application launches.

**Why this priority**: Centralizing advanced camera configuration in the docked Properties inspector keeps the viewport sub-menu compact, avoids duplicate conflicting UI, and gives full control over input devices and zoom/dolly preferences.

**Independent Test**: Click the cog button in the camera sub-menu while the right Properties panel is collapsed; verify the Properties panel expands directly to Camera settings (Zoom & Dolly, 3D Mouse, Gamepad), modify values in each section, open `Cmd+,` Settings to verify the Camera link opens Properties without duplicate 3D mouse rows, restart the application, and confirm every preference is restored.

**Acceptance Scenarios**:

1. **Given** the Properties inspector panel is collapsed, **When** the user clicks the cog button in any camera mode sub-menu, **Then** the Properties panel expands and focuses the Camera settings sections.
2. **Given** the Properties panel is already open showing ribbon-tab properties (such as Lighting or Display), **When** the user clicks the camera sub-menu cog button, **Then** the Properties panel switches exclusively to Camera settings; clicking any ribbon tab or ribbon tool button switches Properties back to that focused ribbon tool.
3. **Given** advanced camera settings are open in Properties, **When** the user modifies Zoom & Dolly settings, 3D mouse axes/curves, or gamepad mappings, **Then** the camera responds immediately to the new values without restarting.
4. **Given** the Settings window (`Cmd+,`) is opened, **When** the user views its sections, **Then** Plug-ins, Display, and Shortcuts remain present, no duplicate 3D mouse table is shown, and a Camera entry opens the Properties panel to Camera settings.
5. **Given** the user changed camera quick toggles and advanced camera settings, **When** the user quits and relaunches Vitrine, **Then** all modified preferences (upright lock, zoom invert, zoom/dolly behavior, 3D mouse, gamepad mappings) are restored.
6. **Given** the user wants to undo customizations, **When** the user activates Reset to defaults in an advanced camera settings section, **Then** that section returns to its default preferences immediately.

---

### Edge Cases

- **Reset upright near vertical poles**: If the camera looks nearly straight down or straight up along ±Z when the user clicks Reset upright, the up vector resolves cleanly without NaN, view flip glitches, or loss of orientation (matching existing pole conventions: top view has +Y up, bottom view has −Y up).
- **Enabling upright horizontal lock while already rolled**: Turning upright horizontal lock ON when the camera currently has roll levels the horizon smoothly (or immediately if macOS Reduce Motion is active) so subsequent upright drags do not snap abruptly.
- **SpaceMouse roll with upright horizontal lock enabled**: When upright horizontal lock is ON in Free mode, SpaceMouse roll input is ignored and yaw/pitch keep the camera upright around world +Z; when upright horizontal lock is OFF, full 3-axis trackball rotation (including roll) applies.
- **Gamepad disconnected**: Gamepad mapping controls remain viewable and editable even when no controller is connected, with a clear status label ("no gamepad found" vs. "connected").
- **3D mouse disconnected**: 3D mouse controls remain viewable and editable when no 3D mouse is connected, with existing live meters and connection status preserved.
- **Focus lock interaction**: Toggling upright lock, resetting upright, or inverting zoom in Free mode preserves an active double-click focus lock on a part's center.
- **Narrow Properties panel width**: Advanced camera settings (especially 3D mouse and gamepad controls) remain usable without horizontal clipping at the default right panel width (280 pt) and when resized wider.
- **Corrupted or older saved preferences**: Launching with a settings file from an earlier build (that has `cap_settings.v2` but no new camera/gamepad/zoom keys) loads cleanly, preserves existing 3D mouse settings, and fills new preferences with defaults.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Free mode (orbit around pivot) MUST remain the default navigation mode on launch.
- **FR-002**: Free mode MUST provide an **Upright horizontal lock** checkbox, enabled (ON) by default, that constrains camera rotation (mouse drag, arrow keys, gamepad, and 3D mouse) to stay upright around the world up axis (+Z) when enabled, and permits unconstrained trackball roll when disabled.
- **FR-003**: Free mode MUST provide a **Reset upright** button that removes camera roll and realigns screen up with world +Z while preserving the camera's target, distance, and viewing direction (respecting pole conventions when looking vertically).
- **FR-004**: Free mode MUST provide a **Zoom invert** checkbox (OFF by default) that reverses the direction of pointer scroll and pinch zoom gestures (while `+`/`−` keys remain semantic zoom in/out and gamepad triggers use Gamepad's independent invert setting).
- **FR-005**: The camera mode switcher MUST be a two-row floating dock centered at the bottom of the 3D viewport above the status bar: row 1 selects the camera mode (`Free`, `Turntable`, `Game`) and row 2 directly underneath always displays the contextual sub-menu for the active mode.
- **FR-006**: Every camera mode sub-menu (Free, Turntable, Game) MUST include a cog settings button that expands the right-side Properties inspector panel (if collapsed) and switches it to the Camera settings view.
- **FR-007**: In Turntable mode, the sub-menu row underneath the camera modes MUST host Turntable's Spin toggle and the cog settings button (removing the inline Spin toggle from row 1).
- **FR-008**: The right-side Properties inspector panel MUST expose a dedicated **Camera** settings view organized into collapsible sections for:
  - **Zoom & Dolly** (zoom invert synchronized with the Free sub-menu, zoom speed multiplier, dolly speed/scaling behavior, and reset to defaults),
  - **3D Mouse** (connection status, speed scale Absolute vs. Per metre, curve preview, per-axis live meter, action, reverse, full-deflection speed, response curve, and reset to defaults — formatted cleanly for the sidebar width),
  - **Gamepad** (connection status, swap left/right sticks, invert rotate X/Y, invert pan X/Y, invert zoom, rotate/pan/zoom sensitivity multipliers, stick deadzone, and reset to defaults).
- **FR-009**: The Properties inspector panel MUST be the single home for advanced Camera settings (Zoom & Dolly, 3D Mouse, Gamepad). The Settings window (`Cmd+,`) MUST keep Plug-ins, Display, and Shortcuts, remove the duplicate 3D Mouse table, and provide a button/link that opens the Properties inspector to Camera settings.
- **FR-010**: All Free camera quick toggles (upright horizontal lock, zoom invert) and all advanced camera settings (Zoom & Dolly, 3D Mouse, Gamepad) MUST persist automatically as application preferences across launches and remain backward-compatible with existing saved `cap_settings.v2` data.
- **FR-011**: Resetting upright or enabling upright horizontal lock while rolled MUST transition smoothly using the existing eased camera flight (0.4 s), jumping immediately when macOS Reduce Motion is enabled, and never producing NaN or flipped orientations.
- **FR-012**: All new UI controls and icons MUST use corporate design tokens (`crates/theme`) and the embedded Phosphor icon font, with no hard-coded literal colors.

### Key Entities

- **Camera Preferences (`CameraSettings`)**: Persisted user preferences for camera behavior: `upright_lock: bool` (default `true`), `zoom_invert: bool` (default `false`), `zoom_speed: f32` (default `1.0`), `dolly_invert: bool` (default `false`), `dolly_speed: f32` (default `1.0`).
- **Gamepad Preferences (`GamepadSettings`)**: Persisted user preferences for controller input: `swap_sticks: bool`, `invert_rotate_x: bool`, `invert_rotate_y: bool`, `invert_pan_x: bool`, `invert_pan_y: bool`, `invert_zoom: bool`, `rotate_speed: f32`, `pan_speed: f32`, `zoom_speed: f32`, `deadzone: f32`.
- **3D Mouse Preferences (`CapSettings`)**: Existing persisted per-axis configuration (`cap_settings.v2`), edited in the Properties Camera view.
- **Properties Inspector Mode**: Tracks whether the right-side Properties panel shows the active ribbon tab's properties or the dedicated Camera settings view (switching ribbon tabs returns to tab properties; clicking the camera cog switches to Camera settings).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With upright horizontal lock enabled in Free mode (default), 100% of arbitrary horizontal and vertical mouse, keyboard, gamepad, and 3D mouse orbit inputs keep screen up aligned with world +Z (elevation clamped safely below ±90°, zero unintended roll).
- **SC-002**: Activating Reset upright from any rolled orientation (including extreme rolls and near-pole views) restores an upright horizon within 1 click with zero NaN or inverted-pole glitches, verified by unit tests across full orientation space.
- **SC-003**: Clicking the cog button in Free, Turntable, or Game sub-menu opens the right Properties inspector to Camera settings in 1 click (including when the panel starts collapsed).
- **SC-004**: 100% of modified camera, zoom/dolly, gamepad, and 3D mouse preferences survive an app restart and load cleanly over previous-build storage files (`cap_settings.v2` preserved).
- **SC-005**: At the minimum window size (800×500) with both side panels open, the two-row camera dock and Properties Camera inspector remain readable with zero overlapping viewport overlays.

## Assumptions

- "Orbit should be the default behavior" confirms Free mode (target-centric orbit camera) remains the startup mode with upright horizontal lock enabled by default.
- Gamepad hardware support continues to use `gilrs`; settings customize stick/trigger mapping, inversion, sensitivity, and deadzone cleanly without requiring raw OS HID remapping.
- Turntable mode continues to enforce upright rotation without panning around the model center (as established in `021-focus-lock`), with its Spin toggle placed in row 2 of the bottom dock.
- Keyboard shortcuts (`1`, `2`, `3`, `F`, arrows, `+`/`−`) continue to work unchanged.
