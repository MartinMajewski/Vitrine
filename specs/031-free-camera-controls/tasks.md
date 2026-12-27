# Tasks: Free Camera Controls and Camera Mode Sub-Menus

**Input**: Design documents from `/specs/031-free-camera-controls/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `quickstart.md`

**Tests**: Required by Constitution III (Tested Features — NON-NEGOTIABLE).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`)
- Exact file paths are relative to the repository root.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Add the verified embedded Phosphor icon constant required by the camera sub-menu settings button.

- [x] T001 [P] Add verified Phosphor icon constant `pub const GEAR: &str = "\u{e270}";` to `crates/theme/src/lib.rs` (FR-006, FR-012)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Define persisted camera and gamepad preference models and validation/mapping logic before wiring navigation and UI.

- [ ] T002 [P] Create `CameraSettings` (`upright_lock: bool = true`, `zoom_invert: bool = false`, `zoom_speed: f32 = 1.0` clamped `0.25..=4.0`, `dolly_invert: bool = false`, `dolly_speed: f32 = 1.0` clamped `0.25..=4.0`, `#[serde(default)]`) with serde round-trip, clamping, and partial-JSON default unit tests in `apps/vitrine/src/navigation/camera_settings.rs` and expose the module from `apps/vitrine/src/navigation.rs` (FR-002, FR-004, FR-008, FR-010)
- [ ] T003 [P] Add `GamepadSettings` (`swap_sticks: bool = false`, `invert_rotate_x: bool = false`, `invert_rotate_y: bool = false`, `invert_pan_x: bool = false`, `invert_pan_y: bool = false`, `invert_zoom: bool = false`, `rotate_speed: f32 = 1.0` in `0.25..=4.0`, `pan_speed: f32 = 1.0` in `0.25..=4.0`, `zoom_speed: f32 = 1.0` in `0.25..=4.0`, `deadzone: f32 = 0.15` in `0.05..=0.50`, `#[serde(default)]`) and pure `GamepadSettings::apply` mapping/deadzone logic with unit tests in `apps/vitrine/src/gamepad.rs` (FR-008, FR-010)

**Checkpoint**: Foundation models and tests compile and pass independently.

---

## Phase 3: User Story 1 - Free Camera Upright Horizon Lock, Reset Upright, and Zoom Invert (Priority: P1) 🎯 MVP

**Goal**: Free mode orbits upright around `+Z` by default, allows disabling upright lock for trackball roll, levels the horizon smoothly on Reset upright or lock re-enable, and supports zoom/dolly inversion and speed scaling.

**Independent Test**: Run `cargo test -p vitrine-render` and `cargo test -p vitrine navigation` to verify upright leveling across full orientation space, Free mode upright lock with focus-lock preservation, and zoom/dolly scaling.

- [x] T004 [P] [US1] Implement `OrbitCamera::level_upright(&mut self)` (delegating to `self.look_along(self.orientation * Vec3::Z)`) and unit tests covering rolled views, 180° upside-down roll, `±Z` poles, target/distance preservation, and `Quat::slerp` stability in `crates/render/src/camera.rs` (FR-003, FR-011, SC-002)
- [ ] T005 [US1] Integrate `CameraSettings` and `GamepadSettings` into `Navigation` in `apps/vitrine/src/navigation.rs`: keep `Mode::Free` default with `upright_lock = true`; when upright lock is ON in Free mode, use `turntable` for mouse/keyboard/gamepad rotation and `set_yaw_pitch` (ignoring roll) for SpaceMouse while still orbiting around `frame_pivot()`; add `Navigation::level_upright()` and `Navigation::set_upright_lock(bool)` using 0.4 s eased `fly_to` (instant with Reduce Motion) without clearing focus lock; apply `zoom_invert`, `zoom_speed`, `dolly_invert`, `dolly_speed`, and `GamepadSettings` in `Navigation::update` (FR-001, FR-002, FR-003, FR-004, FR-011)
- [ ] T006 [US1] Add unit tests in `apps/vitrine/src/navigation.rs` verifying default upright lock ON, upright invariant under mouse/keyboard/gamepad/SpaceMouse input when locked, trackball roll when unlocked, smooth flight and Reduce Motion jump for `level_upright` and toggling lock ON, focus-lock preservation, and zoom/dolly inversion and speed multipliers (SC-001, SC-002)

**Checkpoint**: Free camera math and behavior are fully implemented and verified by automated tests.

---

## Phase 4: User Story 2 - Camera Mode Sub-Menu Underneath Camera Modes (Priority: P1)

**Goal**: Present a two-row bottom-center floating dock where row 1 selects `Free | Turntable | Game` and row 2 directly underneath shows contextual mode controls and the cog settings button.

**Independent Test**: Switch between Free, Turntable, and Game modes and verify row 2 renders the matching controls (`Upright lock`, `Reset up`, `Invert zoom`, cog for Free; `Spin`, cog for Turntable; `First-person`, cog for Game) with zero literal colors.

- [ ] T007 [US2] Upgrade `Navigation::mode_pill` in `apps/vitrine/src/navigation.rs` into a two-row bottom floating dock returning `DockAction { pub open_camera_settings: bool }`: row 1 renders `Free | Turntable | Game` (removing inline Spin); row 2 directly beneath renders mode-specific controls (`Upright lock` checkbox invoking `set_upright_lock`, `Reset up` button invoking `level_upright`, `Invert zoom` checkbox for Free; `Spin` toggle for Turntable; muted mode label for Game) plus a separator and `icons::GEAR` settings button, styled strictly via `vitrine_theme` tokens (FR-005, FR-006, FR-007, FR-012)

**Checkpoint**: All three camera modes display consistent contextual sub-menus underneath the mode switcher.

---

## Phase 5: User Story 3 - Advanced Camera Settings in the Right Properties Inspector (Priority: P2)

**Goal**: Open advanced Camera settings (Zoom & Dolly, sidebar-friendly 3D Mouse, Gamepad) in the right-side Properties panel from any sub-menu cog button or `Cmd+,` Settings link, and persist all preferences across launches.

**Independent Test**: Verify `camera_panel` renders cleanly at 280 pt width, `Cmd+,` Settings has no duplicate 3D mouse table and triggers Camera Properties, and storage round-trips preserve `camera_settings.v1`, `gamepad_settings.v1`, and existing `cap_settings.v2`.

- [ ] T008 [P] [US3] Create `apps/vitrine/src/camera_panel.rs` implementing the right Properties Camera inspector view with collapsible sections for `Zoom & Dolly` (synced `Upright lock`, `Reset up`, `Invert zoom`, `Zoom speed`, `Invert dolly`, `Dolly speed`, `Reset to defaults`), `3D Mouse` (connection status, Absolute/Per metre speed scale, curve graph, compact 2-line stacked axis cards with live deflection bar, Action combo, Reverse, speed DragValue, Lin/Prog/Degr toggle, and `Reset to defaults` adapted for 280 pt sidebar width), and `Gamepad` (connection status, `Swap sticks`, `Invert rotate X/Y`, `Invert pan X/Y`, `Invert zoom`, Rotate/Pan/Zoom speed, `Deadzone`, and `Reset to defaults`), using only `vitrine_theme` tokens (FR-008, FR-012)
- [ ] T009 [P] [US3] Update `apps/vitrine/src/settings.rs` to remove the duplicate `3D mouse` section from the `Cmd+,` Settings window, keep `Plug-ins`, `Display`, and `Shortcuts`, and add a `Camera` section with an `"Open Camera settings in Properties…"` button returning `open_camera_settings: bool` (FR-009, FR-012)
- [ ] T010 [US3] Wire `mod camera_panel;`, `inspector_camera: bool`, Properties panel header switch (`Tab` vs `Camera`), dock cog click, Settings link click (closing Settings modal and expanding Properties to Camera), ribbon tab click resetting `inspector_camera = false`, and `eframe::Storage` load/save for `camera_settings.v1` and `gamepad_settings.v1` (keeping `cap_settings.v2` unchanged) in `apps/vitrine/src/main.rs` (FR-006, FR-008, FR-009, FR-010)
- [ ] T011 [US3] Add unit and layout tests in `apps/vitrine/src/main.rs` and `apps/vitrine/src/panels.rs` verifying storage persistence and legacy fallback for `camera_settings.v1`, `gamepad_settings.v1`, and `cap_settings.v2`, plus 800×500 layout non-overlap with both side panels open and the Camera inspector active (SC-003, SC-004, SC-005)

**Checkpoint**: End-to-end camera sub-menu, Properties inspector, Settings link, and persistence are complete and tested.

---

## Phase 6: Polish & Cross-Cutting Verification

**Purpose**: Run workspace quality gates, independent review, and build the local macOS app bundle for owner approval.

- [ ] T012 Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` in `.worktrees/031-free-camera-controls` and fix any issues (Constitution III)
- [ ] T013 Conduct independent strategic code and test review via supervised Orca worker (different model family) and apply any required fixes
- [ ] T014 Build `dist/Vitrine.app` via `scripts/bundle.sh` in `.worktrees/031-free-camera-controls`, verify bundle entitlements and clean launch, and wait for owner approval before merging `--no-ff` to `main` (Constitution Review Gates)

---

## Dependencies & Execution Order

- **Phase 1 (`T001`)** and **Phase 2 (`T002`, `T003`)** have no dependencies on each other and can run in parallel.
- **Phase 3 (`US1`)**: `T004` (`crates/render`) can run in parallel with `T001–T003`; `T005` depends on `T002`, `T003`, `T004`; `T006` depends on `T005`.
- **Phase 4 (`US2`)**: `T007` depends on `T001` and `T005`.
- **Phase 5 (`US3`)**: `T008` and `T009` can run in parallel after `T002` and `T003`; `T010` depends on `T007`, `T008`, `T009`; `T011` depends on `T010`.
- **Phase 6 (`T012` → `T013` → `T014`)**: Runs sequentially after Phase 5 completes.

## Implementation Strategy

- **MVP scope**: Phases 1–4 (`T001–T007`) deliver Free camera upright lock (ON by default), Reset upright, Zoom invert, and the two-row camera mode sub-menu dock.
- **Full feature**: Phase 5 (`T008–T011`) completes the Properties Camera inspector (Zoom & Dolly, 3D Mouse, Gamepad), Settings window deduplication, and full preference persistence.
