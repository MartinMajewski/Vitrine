# Tasks
- [x] T001 Camera helpers and numerical regression tests.
- [x] T002 Projected cube geometry, hit tests, labels, arrows and Home.
- [x] T003 Selection bounds cache, pivot routing, ground retargeting and viewport input isolation.
- [x] T004 Workspace fmt/clippy/tests; build and launch bundle; owner review handoff.

## Validation
- Workspace: 93 tests passed, one existing large-model test ignored; no failures.
- Final app tests after polygon winding/label correction: 17 passed. Clippy all-targets with warnings denied and fmt checks passed.
- Ad-hoc signed bundle built and opened with samples/parts.obj. Observed cube Top snap, Home response, selection and orbit drag, Game cube hiding and Escape return.
- Hardware SpaceMouse/gamepad behavior and owner acceptance remain pending. No merge performed.
- 016 native menu integration remains deferred. Narrow projected faces omit text to avoid overflow; named hover tooltips remain available.
