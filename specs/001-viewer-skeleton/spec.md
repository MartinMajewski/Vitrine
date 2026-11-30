# Feature Specification: Viewer skeleton

**Created**: 2026-11-30 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Launch and look around (P1)
Martin starts Vitrine and sees a full-window 3D viewport with a ground grid in the corporate style. He drags with the mouse to orbit, pans and zooms.
**Acceptance**: Given the app starts, then a grid with X (red) and Y (green) axis lines fills the viewport within 2 s. Left-drag orbits, right- or middle-drag pans, scroll zooms; the view never flips over the pole.

### User Story 2 — Branded glass shell (P1)
The window uses shell layout "B · Vitrine glass" (owner's pick 2026-11-30): full-bleed viewport, translucent floating "Scene" panel (left) and "Look" panel (right) that can collapse, a mode pill at the bottom centre, and a small status readout (fps) bottom right.
**Acceptance**: Panels use token colours, radius and font; collapsing a panel leaves the viewport usable underneath.

### User Story 3 — Test build (P1)
A bundle script produces `dist/Vitrine.app`, ad-hoc signed, that launches from Finder.

### Edge Cases
- Window resize and Retina scale: grid stays sharp, no stretch.
- Camera zoomed very close or far: clamped distance, grid fades at the horizon instead of aliasing.

## Requirements
- **FR-001** World is Z-up, units millimetres; grid minor 10 mm, major 100 mm.
- **FR-002** Colours come from `assets/design-tokens.json` only.
- **FR-003** Orbit camera: yaw/pitch around a target, pitch clamped to ±89°, distance clamped.
- **FR-004** Mode pill shows Orbit (active), Turntable and Game (arrive in feature 005).
- **FR-005** Minimum macOS 27.2 in the bundle's Info.plist.

## Success Criteria
- **SC-001** 120 fps on an empty scene on Apple silicon at window size 1600×1000.
- **SC-002** Cold start to first frame under 2 s.

## Assumptions
No model loading yet (feature 002). Panels hold empty states.
