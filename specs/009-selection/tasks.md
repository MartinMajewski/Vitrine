# Tasks: Selection with show, hide and ghost
- [x] T001 Placement key in `Scene::placed` (FR-002)
- [x] T002 `pick` + tests (FR-001, SC-001)
- [x] T003 Renderer part states, selection tint, ghost and hide + GPU test (SC-002, FR-003)
- [x] T004 Tree toggles, viewport click, reset on open (US1, US2)
- [x] T005 Bundle, check in the app
- Checked in the app: hide (part and its shadow gone), ghost (see-through, no shadow), selecting from the tree (red tint, row, preview). Clicking a part in the viewport is unit-tested (ray + pick) but not confirmed by hand: synthetic clicks land at the wrong viewport position.
- Toggle glyphs are ● ○ ◊ (in Arial); the emoji eye and ghost are missing from every bundled font.
