# Implementation Plan: Up-vector context menu

## Structure
- `crates/scene`: `Scene::reorient(up)` rotates every root transform so `up` becomes +Z (glam `Quat::from_rotation_arc`).
- `apps/vitrine/src/scene_tree.rs`: `orient_menu(ui) -> Option<Orient>` shared by the tree (root rows) and the viewport; the tree reports a request.
- `apps/vitrine/src/main.rs`: keeps the file's root transforms and the decoded textures; applies a request (restore, then rotate), re-uploads to the GPU and resets navigation; right-click picks and opens the menu.

## Constitution Check
II: one scene function, one shared menu. III: scene unit test. Pass.
