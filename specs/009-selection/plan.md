# Implementation Plan: Selection with show, hide and ghost

## Constitution Check
II: CPU picking (one O(n) ray test per click) instead of a GPU ID buffer; part state rides in the existing per-part uniform. III: picking and GPU tests. V: selection colour token. Pass.

## Structure
- `crates/scene` — `Placed` gains `node` and `mesh_index` (the placement key).
- `crates/render` — `PartStates { hidden, ghosted, selected }` in the viewport callback; each GPU mesh keeps its key and part buffer and gets its flags written when they change; hidden parts are skipped, ghosted ones drawn in the blended pass at low alpha, neither cast shadows; the shader tints the selected part.
- `apps/vitrine/src/selection.rs` — `pick(scene, ray, states)` (Möller–Trumbore, nearest hit) + tests.
- `apps/vitrine/src/scene_tree.rs` — eye/ghost toggles on node and part rows; holds `PartStates`; part items carry their node.
- `apps/vitrine/src/main.rs` — click in the viewport → ray from the camera → pick.
