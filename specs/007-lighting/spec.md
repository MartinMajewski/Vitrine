# Feature Specification: Lighting

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Presets (P1)
The Look panel (owner's pick "A", 2026-11-30) starts with four presets: Studio (3-point light that turns with the camera, brand background, soft shadows, AO), Sky (sun fixed in the world, blue sky, bright ambient), Night (moonlight, dark sky), Flat (even light, no shadows or AO).

### User Story 2 — Adjust (P1)
Foldable groups below the presets: Light (key intensity/around/height; fill and rim; lights turn with the camera), Shadows (Off / Hard / Soft + softness), Ambient occlusion (on, radius, strength), Environment (show sky, ambient, exposure).

### User Story 3 — Grounded models (P1)
The model casts a shadow on a lit ground plane (token `viewport.ground`), and contact areas darken (AO), so it sits on the grid instead of floating.

### Edge Cases
- No model: ground and sky still render; shadows are skipped.
- Window resize / Retina: off-screen buffers follow the viewport's pixel size.

## Requirements
- **FR-001** Physically based shading (GGX) for key, fill and rim; sky-based ambient for diffuse and reflections.
- **FR-002** Directional shadow map fitted to the model; hard = one filtered tap, soft = 12-tap Poisson PCF.
- **FR-003** Screen-space AO, 16 samples, blurred in the composite.
- **FR-004** HDR rendering with exposure and Khronos PBR Neutral tone mapping (keeps brand colours true).

## Success Criteria
- **SC-001** Off-screen GPU test: shadows and AO darken the image; shadows never brighten it.
- **SC-002** Interactive frame rate at 1600×1000 on Apple silicon.

## Assumptions
HDRI environment maps (image-based lighting from a file) are out of scope here: the procedural sky lights the scene. Loading an `.hdr` file is a follow-up.
