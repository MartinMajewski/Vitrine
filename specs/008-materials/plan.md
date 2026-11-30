# Implementation Plan: Materials and display modes

## Technical Context
`image` 0.25 in the render crate (decode + CPU mip chain); wgpu `POLYGON_MODE_LINE` requested by the app when the adapter has it.

## Constitution Check
II: one vertex buffer per attribute with defaults for missing ones; one material bind group per part. III: GPU tests for textures, colour-only mode and wireframe culling. Pass.

## Structure
- `crates/render/src/mesh.rs` — `decode_textures`, texture upload (Rgba8Unorm with an sRGB view), per-part material bind group (factors + 5 maps + sampler), opaque/blended split
- `crates/render/src/lit.wgsl` — `fs_mesh` PBR with maps, alpha mask, normal map via cotangent frame; `fs_wire`
- `crates/render/src/viewport.rs` — `Display`, blended and wireframe pipelines (cull none / back)
- `apps/vitrine` — device feature, decoding in the loader thread, Display row in the Look panel

## Decisions
- shortcut: blended parts are not depth-sorted.
- shortcut: the scene-tree sphere preview still uses the CPU shader from 004.
