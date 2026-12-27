# Data Model: Free Camera Controls and Camera Mode Sub-Menus

**Feature**: `031-free-camera-controls` | **Date**: 2026-12-27

## Entities

### 1. `CameraSettings` (`apps/vitrine/src/navigation/camera_settings.rs`)

Persisted in `eframe::Storage` under key `camera_settings.v1` (JSON via `serde`). Uses `#[serde(default)]` so missing fields from older or partial saves fall back safely to defaults.

| Field | Type | Default | Constraints | Purpose |
|---|---|---|---|---|
| `upright_lock` | `bool` | `true` | — | Keeps Free mode upright around world `+Z` when `true`; allows trackball roll when `false`. |
| `zoom_invert` | `bool` | `false` | — | Reverses scroll wheel and pinch zoom direction when `true`. |
| `zoom_speed` | `f32` | `1.0` | `0.25..=4.0` (clamped on use) | Multiplier applied to scroll/pinch/key zoom delta. |
| `dolly_invert` | `bool` | `false` | — | Reverses camera dolly forward/backward motion (3D mouse forward axis). |
| `dolly_speed` | `f32` | `1.0` | `0.25..=4.0` (clamped on use) | Multiplier applied to camera dolly distance delta. |

### 2. `GamepadSettings` (`apps/vitrine/src/gamepad.rs`)

Persisted in `eframe::Storage` under key `gamepad_settings.v1` (JSON via `serde`). Uses `#[serde(default)]`.

| Field | Type | Default | Constraints | Purpose |
|---|---|---|---|---|
| `swap_sticks` | `bool` | `false` | — | Swaps left stick (pan/walk) and right stick (rotate/look). |
| `invert_rotate_x` | `bool` | `false` | — | Inverts horizontal rotation stick axis. |
| `invert_rotate_y` | `bool` | `false` | — | Inverts vertical rotation stick axis. |
| `invert_pan_x` | `bool` | `false` | — | Inverts horizontal pan/strafe stick axis. |
| `invert_pan_y` | `bool` | `false` | — | Inverts vertical pan/forward stick axis. |
| `invert_zoom` | `bool` | `false` | — | Inverts trigger zoom axis. |
| `rotate_speed` | `f32` | `1.0` | `0.25..=4.0` | Multiplier for gamepad rotation speed. |
| `pan_speed` | `f32` | `1.0` | `0.25..=4.0` | Multiplier for gamepad pan speed. |
| `zoom_speed` | `f32` | `1.0` | `0.25..=4.0` | Multiplier for gamepad trigger zoom speed. |
| `deadzone` | `f32` | `0.15` | `0.05..=0.50` | Stick magnitude threshold below which input reads zero. |

### 3. `CapSettings` (`apps/vitrine/src/navigation/cap_settings.rs`)

Existing entity, unchanged schema, persisted under `cap_settings.v2` for 100% backward compatibility. Edited in `camera_panel.rs` inside the right Properties inspector.

### 4. `DockAction` (`apps/vitrine/src/navigation.rs`)

Value returned by `Navigation::mode_pill` each frame:

| Variant / Field | Meaning |
|---|---|
| `open_camera_settings: bool` | `true` on the frame the user clicks the cog (`icons::GEAR`) button in any camera mode's sub-menu. |

### 5. `App::inspector_camera: bool` (`apps/vitrine/src/main.rs`)

Runtime UI state controlling the right-side Properties panel mode:
- `false` (default): Shows Selection + active ribbon tab properties (`look::details`).
- `true`: Shows the dedicated Camera inspector (`camera_panel::show`) with Zoom & Dolly, 3D Mouse, and Gamepad sections.
- Transitions:
  - Dock cog button clicked OR Settings window `"Open Camera settings…"` clicked → `layout.right = true`, `inspector_camera = true`.
  - Ribbon tab clicked (or `Action::PropertiesPanel` from Lighting › `More…`) → `inspector_camera = false`.
  - Properties panel header toggle lets the user switch between `Camera` and the active tab view at any time.
