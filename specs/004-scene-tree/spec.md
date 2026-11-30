# Feature Specification: Scene tree and preview

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Browse the model (P1)
The Scene panel shows the model's hierarchy: nodes, their parts (meshes), and under each part its material with the shader and every texture map as leaves.
**Acceptance**: Opening the OBJ fixture shows file › cube › Material: red › Shader, Texture: base colour.

### User Story 2 — Preview (P1)
Selecting an item opens a floating preview card beside the Scene panel (owner's pick "B", 2026-11-30):
- texture: the image with R, G, B, A toggles (one channel shows as grey), size and type;
- material: the material shaded on a sphere, with its factors;
- part: vertex/triangle counts and which attributes it has;
- node: its move/turn/scale; shader: the shading model used.
The card closes with its × and when another model opens.

### Edge Cases
- Image that can't be decoded: the card says so.
- Deep or cyclic node graphs: depth capped at 64.
- Large textures: decoded once per texture and cached.

## Requirements
- **FR-001** No format knowledge: the tree reads only the neutral scene.
- **FR-002** Texture bytes are untrusted: decode with size limits.

## Success Criteria
- **SC-001** Any texture or material can be previewed in two clicks.
