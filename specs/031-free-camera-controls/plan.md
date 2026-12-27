# Implementation Plan: Free Camera Controls and Camera Mode Sub-Menus

**Branch**: `031-free-camera-controls` | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/031-free-camera-controls/spec.md`

## Summary

Improve Vitrine's Free camera mode and reorganize camera settings into a cohesive two-tier UI:
1. Add `OrbitCamera::level_upright()` in `crates/render/src/camera.rs` and default-ON upright horizontal lock, smooth reset-upright flight, and zoom/dolly preferences (`CameraSettings`) in `apps/vitrine/src/navigation`.
2. Upgrade the bottom floating mode pill into a two-row floating dock (`Free | Turntable | Game` on row 1; contextual sub-menu row underneath with Free quick controls, Turntable's Spin toggle, and a `GEAR` settings button on every mode).
3. Make the right-side Properties inspector panel the single home for advanced Camera settings (Zoom & Dolly, 3D Mouse adapted for sidebar width, and new configurable `GamepadSettings`), persisted via `eframe::Storage` alongside existing `cap_settings.v2`, while updating `Cmd+,` Settings to link directly to Camera Properties without duplicating the 3D mouse table.

## Technical Context

**Language/Version**: Rust (edition 2024, workspace toolchain)

**Primary Dependencies**: `egui`/`eframe` 0.37, `wgpu` 30, `glam`, `gilrs`, `serde`/`serde_json`, `vitrine_theme`, `vitrine_render` (zero new dependencies)

**Storage**: `eframe::Storage` (`cap_settings.v2` preserved unchanged; new `camera_settings.v1` and `gamepad_settings.v1`)

**Testing**: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`

**Target Platform**: macOS 27.2+ (Apple silicon first)

**Project Type**: Native desktop application (Cargo workspace: `apps/vitrine` + `crates/*`)

**Performance Goals**: 60 fps viewport rendering; zero allocations per frame in camera input path

**Constraints**: No literal colors in UI code (tokens from `crates/theme` only); minimum window size 800×500 with no overlapping overlays; backward-compatible storage migration; preserve `navigation::shutdown_space_mouse()` and hardened-runtime entitlements

**Scale/Scope**: 6–8 source files across `crates/render`, `crates/theme`, and `apps/vitrine`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Format-Agnostic Core**: PASS — No format parsing or WASM plug-in contract changes.
- **II. Smallest Complete Change**: PASS — Reuses `OrbitCamera::look_along`/`turntable`/`orbit_about`, `Navigation::fly_to`, `CapSettings`, `Gamepads`, `eframe::Storage`, and `crates/theme`. No new crate dependencies.
- **III. Tested Features (NON-NEGOTIABLE)**: PASS — Unit tests cover upright leveling (including poles and 180° roll), upright horizontal lock across mouse/keyboard/gamepad/SpaceMouse, zoom/dolly inversion and speed scaling, `GamepadSettings` mapping and deadzone, persistence round-trips, and 800×500 layout checks.
- **IV. Spec Kit Workflow, One Commit per Step**: PASS — Working in `.worktrees/031-free-camera-controls` with separate `spec(031)`, `plan(031)`, `tasks(031)`, and `feat(031)` commits.
- **V. Corporate Design**: PASS — All colors, spacing, radii, and icons come from `crates/theme` (`assets/design-tokens.json` and embedded `Phosphor.ttf`).
- **Review Gates**: PASS — UI previews shown and approved by owner (Option A dock, upright lock ON by default, single home in Properties); local `dist/Vitrine.app` bundle will be built for final owner approval.

Post-Phase 1 re-check: All gates remain PASS with zero violations.

## Project Structure

### Documentation (this feature)

```text
specs/031-free-camera-controls/
├── spec.md
├── checklists/
│   └── requirements.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/
├── render/src/
│   └── camera.rs                    # Add OrbitCamera::level_upright() + math tests
└── theme/src/
    └── lib.rs                       # Add verified Phosphor icon constant icons::GEAR (\u{e270})

apps/vitrine/src/
├── gamepad.rs                       # Add GamepadSettings, apply mapping/inversion/sensitivity/deadzone + tests
├── navigation.rs                    # Add CameraSettings, upright lock in Free mode, level_upright(), zoom/dolly scaling, two-row bottom dock + tests
├── navigation/
│   ├── camera_settings.rs           # CameraSettings struct, defaults, clamping, serde tests (or inline module)
│   ├── cap_settings.rs              # Existing CapSettings (unchanged storage format)
│   └── space_mouse.rs               # Existing SpaceMouse driver + orbit_turn
├── camera_panel.rs                  # Properties inspector Camera view (Zoom & Dolly, sidebar-friendly 3D Mouse, Gamepad)
├── settings.rs                      # Replace duplicate 3D mouse table with link button to Camera Properties
├── main.rs                          # Persist camera_settings.v1 + gamepad_settings.v1, inspector_camera state, wire dock cog & Properties view
└── panels.rs                        # Layout tests updated for Camera inspector view
```

**Structure Decision**: Keep domain camera math in `crates/render/src/camera.rs`, input settings structs alongside their input modules (`gamepad.rs`, `navigation/`), and the Properties Camera UI in a focused `apps/vitrine/src/camera_panel.rs` module so `main.rs` and `settings.rs` stay small and readable.

## Complexity Tracking

No constitution violations; no extra complexity justification required.
