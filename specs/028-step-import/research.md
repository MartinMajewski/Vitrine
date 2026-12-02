# Research: Open STEP files

## R1 — STEP library
- **Decision**: foxtrot (`step` parser + `triangulate`, Formlabs, MIT OR Apache-2.0), git rev `69fb376`.
- **Rationale**: Benchmark on 53 STEP files on the owner's Mac (66 KB–9.6 MB, 18 multi-body/assemblies, files read locally only):

  | | foxtrot | truck 0.3 |
  |---|---|---|
  | hung > 30 s | 0 | 19 |
  | panicked | 0 | 2 |
  | faces that failed to mesh | 347 / 100 232 (0.35 %) in 32 files | 1 file dropped faces |
  | slowest | 0.75 s | – |
  | colours, assembly placement | yes | no |

  Both compile for `wasm32-wasip2`.
- **Alternatives considered**: truck-stepio + truck-meshalgo (native tolerance, but hangs and no assemblies/colours); monstertruck-io 0.4 (maintained truck fork with product/assembly reading) — not benchmarked; fallback if foxtrot's 0.35 % failed faces prove visible; OpenCASCADE — C++, not buildable for the sandbox.

## R2 — Deviation-based meshing (FR-017)
- **Decision**: modify the vendored triangulate:
  - circles/ellipses: segments per full turn `n = max(ceil(2π/θ), ceil(π / acos(1 − d/r)))` (θ = max. angle, d = max. deviation in file units, r = radius; ellipse: major radius), at least 4;
  - B-spline/NURBS edges: recursive bisection of the parameter interval until the chord-midpoint distance ≤ d and the turning angle ≤ θ (depth cap 16);
  - surfaces: planes, cylinders, cones need no interior points (ruled; boundary sampling bounds the error); spheres and tori get a uv grid sized from d, θ and their radii; B-spline/NURBS surfaces get a uv grid refined by doubling the direction with the largest cell-midpoint error until ≤ d (cap 512 × 512); grid points are added as Steiner points as foxtrot already does for spheres/tori.
- **Rationale**: Reuses foxtrot's Steiner-point path and CDT; closed forms for analytic surfaces; uniform refinement for splines is simple and bounded.
- **Alternatives considered**: adaptive per-triangle refinement in 3D (better triangle counts, much more code); fixed counts (no control).

## R2b — Findings while implementing (2026-12-02)
- foxtrot's parser only accepts `.UNKNOWN.` for an unknown logical; files spell it `.U.` (SolidCraft's B-splines) → the plug-in's own pre-pass rewrites it, and keeps spaces inside names (foxtrot's `strip_flatten` dropped them: "Post (2)" became "Post(2)").
- Refinement: after each triangulation, the surface point under each triangle's centre is measured (closest point for analytic surfaces, the surface at the triangle's own (u, v) for splines — foxtrot's Newton inversion can converge to the wrong (u, v)) and inserted where a limit is broken; edges are sampled at half the deviation so triangles along them can meet it.
- Torus faces that go all the way round: the unrolling's wrap-around is put on the face's seam and seam points take the side of their loop neighbours; a seam walked out and back (unrolled cylinder) is a cut, not an outline.
- foxtrot's `cdt` panics on near-degenerate input once refinement adds points → replaced by `spade` (exact predicates, `can_add_constraint`), inside/outside by flood fill over outline edges.

## R3 — Passing precision into the plug-in
- **Decision**: new host function `mesh-precision: func() -> tuple<f32, f32>` (max. deviation in millimetres, max. angle in degrees) in the `format-plugin` world, package version unchanged.
- **Rationale**: Adding an import to the world is additive: existing plug-ins don't import it and still instantiate against the host linker; changing `import-scene`'s signature or the package version would break installed third-party plug-ins.
- **Alternatives considered**: new `import-scene` parameter (breaking); encoding it in the file name (hack).

## R3b — Warnings
- **Decision**: additive host function `report-warning: func(message: string)`; the host returns collected messages with the imported scene.
- **Rationale**: FR-006 needs "N faces skipped"; the WIT `scene` record has no place for it and changing the record would break installed plug-ins.

## R4 — Saving STEP as STEP
- **Decision**: host-side, format-neutral: when the plug-in that opened a file cannot export, the host keeps the file's bytes with the model. Save As lists that format as "<name> (original)"; writing it copies the bytes. Save (⌘S) on such a file writes the same bytes (a no-op on disk except the note). After a reorientation, a note says the reorientation is not in the STEP file (FR-012).
- **Rationale**: No STEP writer needed (owner); exact geometry; core never parses the bytes (Constitution I).

## R5 — Mesh precision sheet
- **Decision**: after the Save As file dialog, if the model has kept original bytes and the chosen extension belongs to an exporting plug-in, show an egui modal. On every change (debounced 300 ms) a background job re-imports the original bytes at the chosen precision, reorients if needed, exports to the chosen format and reports triangle count and byte size; Save writes exactly those bytes through the existing `write_export` path.
- **Rationale**: The preview is the real file, so the numbers are exact (SC-007) and Save is instant.

## R6 — Units
- **Decision**: the plug-in scans the file's `LENGTH_UNIT` declarations: `SI_UNIT(.MILLI.,.METRE.)` → 0.001, `SI_UNIT(.CENTI.,.METRE.)` → 0.01, `SI_UNIT($,.METRE.)` → 1, `CONVERSION_BASED_UNIT('INCH'…)` → 0.0254, `'FOOT'` → 0.3048; default millimetres. Deviation is converted to file units before meshing.

## R7 — Assembly tree and names
- **Decision**: foxtrot's transform stack (representation → child representation + transform) is the assembly graph; each representation becomes a scene node with its transform, named after the product whose `SHAPE_DEFINITION_REPRESENTATION` uses it (fallback: representation name, then "Part n"); its breps become meshes of that node. Colours: foxtrot's per-brep styled colour → per-vertex `colors`; no colour → empty `colors` (host default material).

## R8 — Finder
- **Decision**: Info.plist document type "STEP model" with `LSItemContentTypes` `com.bambulab.step` and an imported declaration `com.bambulab.step` (extensions `step`, `stp`), mirroring the 3MF entry.

## R9 — Samples
- **Decision**: generate the samples with SolidCraft (MCP, headless): a bracket with holes and fillets (single part, mm), a coloured 5-part assembly, the bracket in inches (unit edited in a copy), plus a free-form (B-spline) part if SolidCraft can write one; and a truncated file for the error path. Owner/customer files are not committed.
