# Research: Clean view cube and camera flights

## Cause of the stray lines
- **Decision**: skip polygons whose facing is below 0.05; draw fills as one un-anti-aliased mesh; outline only faces.
- **Rationale**: nearly edge-on bevels and corners projected to slivers; egui's anti-aliasing feather turned them into spikes, and each polygon's own feather left seams between neighbours.
- **Alternatives considered**: keep per-polygon outlines and only raise the culling threshold (rejected: seams remain); render the cube with wgpu (rejected: far more code).

## Cube look (clarified)
- **Decision**: shade from `ramp.graphite.100` to `ramp.graphite.400` by facing; thin `semantic.border` around faces. Owner picked this from three previews.

## Flight
- **Decision**: 0.4 s smoothstep; orientation by slerp, target and distance linearly; any manual input cancels at the current pose; a new jump starts from the current pose.
- **Alternatives considered**: 0.25 s and 0.7 s (owner kept 0.4 s).

## Reduce motion (clarified)
- **Decision**: read `NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion` when a flight would start; if true, set the camera to the goal at once.
- **Rationale**: respects the macOS accessibility setting with no new dependency; reading on demand follows changes without observers.
- **Alternatives considered**: an app setting (rejected: duplicates the system one).
