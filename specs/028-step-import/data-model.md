# Data Model: Open STEP files

## MeshPrecision
- `max_deviation_mm: f32` — 0.001…10
- `max_angle_deg: f32` — 1…45
- `preset: Coarse | Normal | Fine | Custom` — Coarse (0.1, 30), Normal (0.05, 15), Fine (0.01, 5)
- Persisted: last confirmed value (eframe storage key `mesh_precision.v1`). Display import always uses Normal.

## OpenModel (host, extends the existing `(Scene, PathBuf, usize)`)
- `original: Option<Vec<u8>>` — the opened file's bytes, kept only when the importing plug-in cannot export (import-only format)
- `reoriented: bool` — derived: scene orientation differs from import (existing reorient state)

## STEP scene (plug-in output, existing WIT `scene`)
- `unit-meters` from the file's length unit (R6)
- one `node` per representation in the assembly graph: `name` = product name, `transform` = placement, `children` = sub-assemblies, `meshes` = its breps
- `mesh.colors` = per-vertex linear RGBA from the brep colour, or empty
- no materials/textures

## PrecisionPreview (sheet job result)
- `triangles: usize`, `bytes: Exported` (exact file contents to write)
- State: Idle → Computing → Ready | Failed(msg); a newer request supersedes an older one
