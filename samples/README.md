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

The originals the tests use live in `crates/plugin-host/tests/fixtures/`; these are copies, so editing them doesn't change the tests.
