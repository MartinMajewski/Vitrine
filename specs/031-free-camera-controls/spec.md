# Feature Specification: Free Camera Controls and Camera Mode Sub-Menus

**Feature Branch**: `031-free-camera-controls`

**Created**: 2026-12-27

**Status**: Draft

**Input**: User description: "Orbit should be the default behavior. The Camera options should get a sub-menu that opens underneath the camera modes allowing to change the camera mode's behavior. The free camera should get the upright horizontal lock, a reset upright vector button, and a zoom invert checkbox. Moreover each camera submenu should have a settings button (cog or wrench) that opens the properties inspector panel to the right, where more advanced settings can be accessed and saved as preferences in the app. In those advanced settings 3D mouse, gamepad mappings, zoom or dolly behavior should reside."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Free Camera Upright Horizon Lock, Reset Upright, and Zoom Invert (Priority: P1)

The user views a 3D model in Free mode (the default orbit camera mode) and controls how the camera turns and zooms directly from a sub-menu beneath the camera mode switcher. The user can enable or disable upright horizontal lock so the camera either keeps the horizon level around world up or rolls freely like a trackball. When the view is rolled or tilted off upright, the user can click a reset upright button to level the camera horizon without losing the current viewing direction or distance. The user can also toggle a zoom invert checkbox so scrolling and zoom gestures reverse direction immediately.

**Why this priority**: Improving the Free camera rotation feel and quick behavior controls is the primary user request and delivers immediate value on every model inspection.

**Independent Test**: Open a model in Free mode, orbit with upright horizontal lock enabled and disabled, click the reset upright button after rolling the camera, and toggle zoom invert while scrolling to confirm immediate behavior changes.

**Acceptance Scenarios**:

1. **Given** Vitrine launches with a model open, **When** the user drags in the viewport without changing modes, **Then** the camera uses Free orbit mode with [NEEDS CLARIFICATION: upright horizontal lock ON by default (standard upright orbit, disabling lock allows trackball roll) vs. OFF by default (current trackball roll)].
2. **Given** Free mode with upright horizontal lock enabled, **When** the user orbits horizontally and vertically (including past steep elevations), **Then** the horizon stays level with world up and the view does not roll unintentionally.
3. **Given** Free mode with upright horizontal lock disabled, **When** the user drags diagonally or rolls with a 3D mouse, **Then** the camera rotates freely like a trackball and can roll.
4. **Given** a rolled camera orientation in Free mode, **When** the user activates the reset upright button, **Then** the camera levels its up axis to world up while preserving the current target, viewing direction (or closest non-degenerate direction near poles), and distance.
5. **Given** Free mode, **When** the user toggles the zoom invert checkbox and scrolls or pinches, **Then** zoom direction reverses immediately and remains inverted until unchecked.

---

### User Story 2 - Camera Mode Sub-Menu Underneath Camera Modes (Priority: P1)

When the user works in any camera mode (Free, Turntable, or Game), a contextual sub-menu opens underneath the camera mode selector to expose quick controls for that active mode along with a settings button (cog or wrench). Switching between Free, Turntable, and Game updates the sub-menu to show the controls relevant to the selected mode.

**Why this priority**: The sub-menu is the entry point for all Free camera quick controls, Turntable's Spin toggle, and access to advanced camera settings.

**Independent Test**: Switch between Free, Turntable, and Game modes via the mode switcher or keys 1/2/3 and verify the sub-menu updates underneath the mode selector for each mode, fits at the minimum window size (800×500), and does not block viewport interaction outside its bounds.

**Acceptance Scenarios**:

1. **Given** Free mode is active, **When** the user views the camera mode selector, **Then** a sub-menu underneath it displays the upright horizontal lock toggle, the reset upright vector button, the zoom invert checkbox, and a settings button.
2. **Given** Turntable mode is active, **When** the user views the camera mode selector, **Then** the sub-menu underneath it displays Turntable behavior controls (Spin toggle) and the settings button.
3. **Given** Game mode is active, **When** the user views the camera mode selector, **Then** the sub-menu underneath it displays the settings button (and any Game mode quick controls if applicable) without obstructing the crosshair or minimap.
4. **Given** the viewport is resized to the minimum window size (800×500), **When** the sub-menu is open, **Then** all controls remain legible, clickable, and clear of the status bar, axis indicator, scale bar, and view cube.

---

### User Story 3 - Advanced Camera Settings in the Right Properties Inspector (Priority: P2)

From any camera mode's sub-menu, the user clicks the settings button (cog or wrench) to open the right-side Properties inspector panel directly to advanced camera preferences. In this inspector, the user configures 3D mouse axes and curves, gamepad mappings and sensitivity/inversion, and zoom or dolly behavior (such as zoom direction, speed/sensitivity, and zoom-to-cursor or dolly response). All changes apply live and persist automatically across application launches.

**Why this priority**: Centralizing advanced camera configuration in the docked Properties inspector keeps the viewport sub-menu compact while giving full control over input devices and zoom/dolly preferences.

**Independent Test**: Click the settings button in the camera sub-menu while the right Properties panel is collapsed; verify the Properties panel opens showing advanced camera settings (3D mouse, gamepad mappings, zoom/dolly behavior), modify values in each section, restart the application, and confirm every preference is restored.

**Acceptance Scenarios**:

1. **Given** the Properties inspector panel is collapsed, **When** the user clicks the settings button in any camera mode sub-menu, **Then** the Properties panel expands and displays the advanced camera settings sections.
2. **Given** the Properties panel is already open on another section (such as Lighting or Display), **When** the user clicks the camera sub-menu settings button, **Then** the Properties panel switches focus to or reveals the advanced camera settings.
3. **Given** advanced camera settings are open, **When** the user modifies 3D mouse settings, gamepad mappings, or zoom/dolly behavior, **Then** the camera responds immediately to the new values without restarting.
4. **Given** the user changed camera quick toggles and advanced camera settings, **When** the user quits and relaunches Vitrine, **Then** all modified preferences (upright lock, zoom invert, 3D mouse, gamepad mappings, zoom/dolly behavior) are restored.
5. **Given** the user wants to undo customizations, **When** the user activates Reset to defaults in an advanced camera settings section, **Then** that section returns to its default preferences immediately.

---

### Edge Cases

- **Reset upright near vertical poles**: If the camera looks nearly straight down or straight up along ±Z when the user clicks Reset upright, the up vector must resolve cleanly without NaN, view flip glitches, or loss of orientation (matching the existing pole conventions: top view has +Y up, bottom view has −Y up).
- **Enabling upright horizontal lock while already rolled**: Turning upright horizontal lock ON when the camera currently has roll should either level the horizon smoothly (or immediately if Reduce Motion is active) so subsequent upright drags do not snap abruptly.
- **Gamepad disconnected**: Gamepad mapping controls remain viewable and editable even when no controller is connected, with a clear status label ("no gamepad found" vs. "connected").
- **3D mouse disconnected**: 3D mouse controls remain viewable and editable when no 3D mouse is connected, with existing live meters and connection status preserved.
- **Focus lock interaction**: Toggling upright lock, resetting upright, or inverting zoom in Free mode must preserve an active double-click focus lock on a part's center.
- **Narrow Properties panel width**: Advanced camera settings (especially 3D mouse and gamepad tables) must remain usable without horizontal clipping at the default right panel width (280 pt) and when resized.
- **Corrupted or older saved preferences**: Launching with a settings file from an earlier build (that has `cap_settings.v2` but no new camera/gamepad/zoom keys) must load cleanly, preserving existing 3D mouse settings and filling new preferences with defaults.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Free mode (orbit around pivot) MUST remain the default navigation mode on launch.
- **FR-002**: Free mode MUST provide an **Upright horizontal lock** toggle that constrains camera rotation to stay upright around the world up axis (+Z) when enabled, and permits unconstrained trackball roll when disabled. The default initial state is [NEEDS CLARIFICATION: upright horizontal lock ON by default vs. OFF by default].
- **FR-003**: Free mode MUST provide a **Reset upright** button that removes camera roll and realigns screen up with world +Z while preserving the camera's target, distance, and viewing direction (respecting pole conventions when looking vertically).
- **FR-004**: Free mode MUST provide a **Zoom invert** checkbox that reverses the direction of scroll, pinch, and zoom gestures.
- **FR-005**: The camera mode switcher MUST open a contextual sub-menu directly underneath the camera modes to display mode-specific behavior controls for the active mode. The placement and visibility behavior MUST follow [NEEDS CLARIFICATION: Option A (two-row bottom floating dock always showing active mode sub-menu), Option B (top-center floating pill with downward sub-menu tray), or Option C (compact bottom pill with collapsible sub-menu drawer)].
- **FR-006**: Every camera mode sub-menu (Free, Turntable, Game) MUST include a settings button (cog or wrench icon) that opens the right-side Properties inspector panel to the advanced camera settings.
- **FR-007**: In Turntable mode, the sub-menu underneath the camera modes MUST host Turntable's quick controls (including the existing Spin toggle) and the settings button.
- **FR-008**: The right-side Properties inspector panel MUST expose advanced camera settings organized into clear sections for:
  - **Zoom and dolly behavior** (including zoom invert synchronized with the Free sub-menu, zoom sensitivity/speed, and dolly behavior options),
  - **3D mouse** (all existing per-axis action, reverse, speed, curve, speed scale, live meters, and reset controls),
  - **Gamepad mappings** (stick and trigger axis assignments or swap/invert options, deadzone/sensitivity, and reset to defaults).
- **FR-009**: The relationship between advanced camera settings in the right-side Properties inspector and the existing Settings window (`Cmd+,`) MUST follow [NEEDS CLARIFICATION: Option A (Properties inspector is the single home for camera/3D mouse/gamepad settings; remove duplicate 3D mouse section from Settings window or link to Properties), Option B (keep synchronized controls in both Properties inspector and Settings window), or Option C (mode-filtered Properties inspector + full device tables in Settings window)].
- **FR-010**: All Free camera quick toggles (upright horizontal lock, zoom invert) and all advanced camera settings (3D mouse, gamepad mappings, zoom/dolly behavior) MUST persist automatically as application preferences across launches and remain backward-compatible with existing saved `cap_settings.v2` data.
- **FR-011**: Resetting upright or toggling upright horizontal lock when a camera flight is running MUST handle the transition cleanly without visual jumps or NaN camera states; with macOS Reduce Motion enabled, transitions jump immediately.
- **FR-012**: All new UI controls MUST use corporate design tokens for colors, spacing, typography, and radii, with no hard-coded literal colors.

### Key Entities

- **Camera Preferences**: Persisted user settings for camera behavior across sessions: Free mode upright horizontal lock state, zoom invert flag, zoom sensitivity/dolly settings, gamepad mapping preferences, and 3D mouse settings.
- **Camera Mode Sub-Menu**: Contextual bar/tray displayed underneath the active camera mode selector showing quick mode controls and the settings button.
- **Gamepad Settings**: Persisted configuration for connected game controllers: rotate/pan/zoom sensitivity, axis inversion (X/Y for rotate and pan, zoom invert), stick swap option, and deadzone.
- **Inspector Target / Section**: The active content focus of the right-side Properties inspector panel so clicking the camera settings button opens and focuses camera preferences without requiring the user to switch ribbon tabs.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With upright horizontal lock enabled in Free mode, 100% of arbitrary horizontal and vertical mouse, keyboard, gamepad, and 3D mouse orbit inputs keep screen up aligned with world +Z (within numerical tolerance, elevation clamped safely below ±90°).
- **SC-002**: Activating Reset upright from any rolled orientation (including extreme rolls and near-pole views) restores an upright horizon within 1 click/action with zero NaN or inverted-pole glitches, verified by unit tests across full orientation space.
- **SC-003**: Clicking the settings button in Free, Turntable, or Game sub-menu opens the right Properties inspector to advanced camera settings in 1 click (including when the panel starts collapsed).
- **SC-004**: 100% of modified camera, zoom/dolly, gamepad, and 3D mouse preferences survive an app restart and load cleanly over previous-build storage files.
- **SC-005**: At the minimum window size (800×500) with both side panels open, the camera mode switcher, sub-menu, and Properties camera inspector remain readable with zero overlapping viewport overlays.

## Assumptions

- "Orbit should be the default behavior" confirms Free mode (target-centric orbit camera) remains the startup mode and default interaction paradigm rather than switching startup to Turntable or camera-centric free-fly.
- Gamepad hardware support continues to use the existing controller polling layer; mappings cover standard dual-stick + trigger controls (left stick, right stick, triggers, invert/sensitivity/swap/deadzone) without requiring raw OS HID remapping.
- Turntable mode continues to enforce upright rotation without panning around the model center (as established in `021-focus-lock`); its Spin toggle moves cleanly into its sub-menu so all modes share one consistent sub-menu pattern.
- Keyboard shortcuts (`1`, `2`, `3`, `F`, arrows, `+`/`−`) continue to work unchanged.
