# Samples

Test models used while building Vitrine. Open them with ⌘O or drag them onto the window.

| File | Format | What it shows |
|---|---|---|
| `torus.stl` | STL, binary | 9,216 triangles, smooth shape for lighting, shadows and game mode |
| `cube-ascii.stl` | STL, ASCII | 10 mm cube, 12 triangles |
| `cube-cm.3mf` | 3MF | Centimetre units, a component transform, a colour group and a base material |
| `parts.obj` | OBJ | Three separate parts (plate, two posts) for selection, hide and ghost |
| `obj/cube.obj` | OBJ + MTL + PNG | Material colour and a base-colour texture (keep the three files together) |
| `gltf/tri.gltf` | glTF | One triangle, buffer and texture embedded as data URIs; Y-up converted to Z-up |
| `gltf/tri-external.gltf` | glTF | Same triangle with its buffer in `tri data.bin` next to it (keep both together) |
# Samples

Test models used while building Vitrine. Open them with ⌘O or drag them onto the window.

| File | Format | What it shows |
|---|---|---|
| `torus.stl` | STL, binary | 9,216 triangles, smooth shape for lighting, shadows and game mode |
| `cube-ascii.stl` | STL, ASCII | 10 mm cube, 12 triangles |
| `cube-cm.3mf` | 3MF | Centimetre units, a component transform, a colour group and a base material |
| `parts.obj` | OBJ | Three separate parts (plate, two posts) for selection, hide and ghost |
| `obj/cube.obj` | OBJ + MTL + PNG | Material colour and a base-colour texture (keep the three files together) |
| `gltf/tri.gltf` | glTF | One triangle, buffer and texture embedded as data URIs; Y-up converted to Z-up |
| `gltf/tri-external.gltf` | glTF | Same triangle with its buffer in `tri data.bin` next to it (keep both together) |
| `step/bracket.step` | STEP (AP214, mm) | Single part from SolidCraft: 80×50×6 mm plate, filleted corners, 4 counterbored holes, Ø20 boss with rounded top (cylinders, torus, B-spline edges) |
| `step/bracket-inch.step` | STEP (inch) | Same bracket with lengths converted to inches and the unit declared as INCH (scripted; 2D parameter-space points left as they were). Must open at the same size as `bracket.step` |
| `step/assembly.step` | STEP assembly | 7 named parts (Base, Post ×4, Lid, Knob) in 4 colours, from SolidCraft components |
| `step/freeform.step` | STEP | Loft from a Ø50 circle to an offset 40×30 rectangle: 6 B-spline surfaces, for the deviation limit |
| `step/truncated.step` | broken STEP | First half of `bracket.step`; must give an error, not a crash |
| `Meshy_AI_Mario_Kart_Go_Kart_20261130_texture_obj/` | OBJ + MTL + PNG | Large Meshy texture model (~80 MB OBJ) for load-time and memory tests. **Local only**: git-ignored, not in the repo; keep the three files together |
| `meshy-go-kart.glb` | GLB (2.3 MB) | Small textured Meshy model (meshy-6-lite, ~10k faces), made through the API for the 029 gallery test; the same model appears in Vitrine's Meshy Library |

The originals the tests use live in `crates/plugin-host/tests/fixtures/`; these are copies, so editing them doesn't change the tests.
 live in `crates/plugin-host/tests/fixtures/`; these are copies, so editing them doesn't change the tests.
