# Implementation Plan: Camera modes, input and physics

## Technical Context
rapier3d 0.36 (character controller + trimesh queries only), gilrs 0.11, glam.

## Constitution Check
II: no rigid-body solver for the model (vertical fall is enough for the spec); one navigation module in the app. III: camera and physics unit tests. Pass.

## Structure
- `crates/render/src/camera.rs` — `OrbitCamera` now stores an orientation quaternion: `trackball` (free) and `turntable` (upright, pitch clamped); first-person view/projection helpers. The viewport callback takes view, projection, eye and a model matrix.
- `crates/physics` — `World`: half-space ground, model offset under gravity, kinematic player capsule moved by rapier's character controller against a trimesh collider built on demand; everything scaled by player height.
- `apps/vitrine/src/navigation.rs` — modes, input mapping, cursor lock, mode pill with Spin toggle, crosshair and minimap.
- `apps/vitrine/src/gamepad.rs` — gilrs polling with dead zone.

## Decisions
- shortcut: model falls without rotation; use a rapier dynamic body with a convex decomposition if tipping is wanted.
- Mesh positions stay baked in file space; the model offset is one matrix for the whole scene.
