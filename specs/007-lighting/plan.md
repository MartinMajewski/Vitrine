# Implementation Plan: Lighting

## Technical Context
wgpu 30 off-screen passes recorded in the egui-wgpu callback's `prepare`; composite in `paint`.

## Constitution Check
II: one uniform block shared by every pass, two shader modules (lit, post) built from a common prelude. III: GPU test renders a cube and checks shadow/AO pixels; lighting maths unit tests. V: ground colour is a new design token. Pass.

## Structure
- `crates/render/src/lighting.rs` — `Lighting` settings, presets, `light_view_proj`
- `crates/render/src/{common,lit,post}.wgsl` — shared frame block and sky; shadow, ground/sky and mesh passes (GGX + sky ambient + PCF); SSAO and composite (AO blur, exposure, ACES, sRGB encode when needed)
- `crates/render/src/viewport.rs` — targets (HDR colour, view normals, depth, AO, 2048² shadow map), pipelines, `render` + `composite`
- `crates/render/tests/offscreen.rs` — headless GPU test
- `apps/vitrine/src/look.rs` — Look panel; the app passes lighting, model focus and pixel size

## Decisions
- egui's own depth buffer is no longer needed (the scene has its own).
- shortcut: no anti-aliasing in the off-screen scene; add FXAA or MSAA resolve if edges bother.
- shortcut: procedural sky instead of HDRI files; add an `.hdr` loader and prefiltered environment for image-based lighting later.
