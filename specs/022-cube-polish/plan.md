# Implementation Plan: Clean view cube and camera flights

## Structure
- `apps/vitrine/src/view_cube.rs`: skip zones with facing < 0.05; fill colour = `core.bg` blended towards `core.surface` (hover `viewport.hover`) by facing; no stroke on bevels/corners; face squares keep the `semantic.border` stroke.
- `apps/vitrine/src/navigation.rs`: `fly: Option<(OrbitCamera, OrbitCamera, f32)>`; `fly_to(change)` runs the change on a copy and starts a flight; `update` advances it before input (smoothstep, slerp/lerp) and drops it on drag, scroll or keys; `goal()` for tests.

## Constitution Check
II: no new dependency, one field. III: flight test. V: colours from tokens. Pass.
