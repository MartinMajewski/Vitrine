# Research: View cube overhaul

## Cube shape
- **Decision**: convex chamfered cube with face half-size 0.62 (of 1); edge bevels at 45°; corner triangles normal to the space diagonal.
- **Rationale**: one planar triangle per corner, as asked; convexity means culled polygons never overlap, so no depth sorting.
- **Alternatives considered**: keep flat face-plane zones (rejected: the three-triangle corners the owner disliked); rounded corners (rejected: not a single chamfer).

## Corner view direction
- **Decision**: (±½, ±½, ±√½): 45° elevation, 45° azimuth, looking at the current orbit point (clarified).
- **Rationale**: the owner asked for 45°/45°; the space diagonal would be 35.3°.

## Flat labels
- **Decision**: lay out the text with egui, take the glyph mesh of each row, map every vertex onto the face plane and project it; UVs divided by the font-atlas size.
- **Rationale**: no extra texture upload or font rendering code; text stays crisp at UI size.
- **Alternatives considered**: render label textures with wgpu (rejected: much more code); rotated egui text (rejected: egui can rotate but not shear, so text would not lie on the face).

## Layout
- **Decision**: cube top right; axis indicator bottom left; Look panel on the right edge below the cube (owner picked from four previews).
