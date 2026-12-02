# Research: Name the Free mode "Free" in code too

## Which "orbit" words change
- **Decision**: only words naming the navigation mode: `Mode::Orbit` and the comments at navigation.rs:1, 208, 219 and space_mouse.rs:198.
- **Rationale**: FR-003 — `OrbitCamera`, `self.orbit`, "orbit target" and orbit dragging describe the camera motion, which Turntable mode uses too.
- **Alternatives considered**: renaming every "orbit" — rejected; it would mislabel the camera and touch the render crate for no gain.

## Menu item ids
- **Decision**: let `mode.{m:?}` become `mode.Free` with no compatibility shim.
- **Rationale**: ids are built and matched at run time from the same table (menu.rs:122, 278) and never stored.
