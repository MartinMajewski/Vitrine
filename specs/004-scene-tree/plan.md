# Implementation Plan: Scene tree and preview

## Technical Context
egui collapsing headers; `image` 0.25 (png, jpeg, webp) for texture decoding with its default memory limits.

## Constitution Check
II: material sphere rendered on the CPU (200 px) instead of a second GPU pass. III: tests for the sphere shader and channel mask. Pass.

## Structure
- `apps/vitrine/src/scene_tree.rs` — tree UI, selection, preview card, decode cache, CPU sphere renderer.
- `apps/vitrine/src/main.rs` — tree under the file name in the Scene panel; preview card drawn each frame.

## Decisions
- shortcut: the sphere uses Lambert + normalised Blinn-Phong, not the renderer's PBR; switch to an offscreen GPU render with 008.
- Icons are words ("Material:", "Texture:") because Arial lacks the box-drawing glyphs.
