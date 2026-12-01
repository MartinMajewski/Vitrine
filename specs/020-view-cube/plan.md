# Implementation Plan: View cube overhaul

## Structure
- `apps/vitrine/src/view_cube.rs`: `zones` builds the chamfered solid (half-extent of a face square `A = 0.62`), back-facing polygons skipped; a `Zone` keeps its `normal` (culling, tests) and click `dir`. Labels: `painter.layout_no_wrap` gives a galley; its row meshes (font-atlas texels) are mapped onto the face plane, UVs divided by the atlas size, and added as one `Shape::Mesh`. `bounds` anchors top right. New `axes(painter, viewport, rotation)` draws the triad in the bottom-left corner.
- `apps/vitrine/src/main.rs`: draw `axes` beside the cube; Look panel anchored below the cube (`view_cube::bounds` height).

## Constitution Check
II: no new dependency (egui text meshes, no extra texture). III: geometry tests updated; corner direction test. V: colours from tokens. Pass.
