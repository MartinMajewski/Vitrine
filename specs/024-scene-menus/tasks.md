---
description: "Tasks for 024 In-scene menu overhaul"
---

# Tasks: In-scene menu overhaul (ribbon, scene graph, properties)

**Input**: Design documents from `/specs/024-scene-menus/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/layout.md, quickstart.md

**Tests**: Constitution III; included per story.

**Organization**: Tasks are grouped by user story.

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [x] T001 [P] Add Phosphor icon constants used by the ribbon and panels (SUN E472, CLOUD E1AA, MOON E330, SQUARE E45E, CIRCLE_HALF E18C, CUBE E1DA, GRID_FOUR E296, FRAME_CORNERS E626, CHART_BAR E150, PALETTE E6C8, POLYGON E6D0, CARET_UP E13C, CARET_DOWN E136, SIDEBAR_SIMPLE EC24, LIGHTBULB E2DC, CIRCLE_DASHED E602, CUBE_FOCUS ED0A) in crates/theme/src/lib.rs
- [x] T002 [P] Vendor SolidCraft's ribbon layout (`Fit`, `ButtonSize`, `PanelSize`, `Plan`, `panel_width`, `fit`, `gallery_columns` if needed, `label_lines`/`button_lines`/`label_width`/`button_width`/`cjk_word_break`) from /Users/martinmajewski/Developer/Projects/solidcraft/crates/ui-kit/src/ribbon.rs with the SolidCraft licence header, replacing SolidCraft token lookups with plain parameters or `vitrine_theme::number`; port its `fit` tests from ribbon_tests.rs, in apps/vitrine/src/ribbon.rs
- [x] T003 [P] Add the SolidCraft ribbon-layout entry (path, licence MIT OR Apache-2.0, commit) to NOTICE

---

## Phase 2: Foundational

- [x] T004 Move `Action` out of the macOS-only menu module into apps/vitrine/src/commands.rs (platform-independent) with new variants `StandardView(Vec3)`, `ToggleGrid`, `ToggleShadows`, `ToggleAo`, `ToggleSky`, `ToggleRibbon`; rename `App::menu_action` to `App::apply` (no `cfg`) and handle the new variants (grid hidden → transparent grid colours in the callback; Sky toggles `Lighting` sky flag); menu.rs re-exports `commands::Action`; update apps/vitrine/src/main.rs and apps/vitrine/src/menu.rs
- [x] T005 `Layout` state `{ ribbon, left, right: bool, tab: Tab }` (default all true, tab Lighting) persisted under `layout.v1`, falling back to `panels.v1` for left/right; unit test of the fallback and a round trip, in apps/vitrine/src/panels.rs

**Checkpoint**: commands and layout state exist; app still shows the old windows.

---

## Phase 3: User Story 1 - Ribbon across the top (P1) 🎯 MVP

**Goal**: View · Display · Lighting tabs with large icon+label buttons in named groups, fitted with the vendored layout, collapsible.

**Independent Test**: quickstart step 2; collapse/expand.

- [x] T006 [US1] Ribbon data: tabs → groups → buttons (icon, label, `Action`, selected) per data-model.md "Tabs (v1)", built from app state each frame, in apps/vitrine/src/ribbon.rs
- [x] T007 [US1] Draw the tab row (active tab accent `core.accent`, double-click or ⌃ toggles `ToggleRibbon`) and the group row: large icon (Phosphor, `typography.size.lg`+) above a wrapped label, group name underneath, separators; use `fit` for narrow widths (Collapsed → one drop-down button; More → » menu); return clicked `Action`s, in apps/vitrine/src/ribbon.rs
- [x] T008 [US1] Test: each tab's buttons map to the expected `Action`s; at 800 pt the Lighting groups fit without `More`; at 300 pt something collapses, in apps/vitrine/src/ribbon.rs
- [x] T009 [US1] Show the ribbon in a `TopBottomPanel::top` before the other panels; apply its actions through `App::apply`; remove the floating Look window, in apps/vitrine/src/main.rs

---

## Phase 4: User Story 2 - Scene graph on the left (P1)

**Independent Test**: quickstart step 3 (left).

- [x] T010 [US2] Left `SidePanel` (resizable, default 260 pt) with file name, triangle count, the scene tree, job spinner and messages (content of the old Scene window); collapsed state = 20 pt strip with ▸ button; header ◂ collapses; View › Scene Panel toggles it, in apps/vitrine/src/panels.rs and apps/vitrine/src/main.rs

---

## Phase 5: User Story 3 - Context panel on the right (P1)

**Independent Test**: quickstart step 3 (right).

- [x] T011 [US3] Turn the preview card body into `SceneTree::part_details(ui, scene, textures)` (name, material, texture with R/G/B/A, material sphere, visibility) and stop drawing the floating card, in apps/vitrine/src/scene_tree.rs
- [x] T012 [US3] Split look.rs: `details(ui, lighting, display, tab)` — Lighting: key/fill/rim, shadows, AO, environment, exposure; Display: wireframe back-edge option; View: statistics switch, in apps/vitrine/src/look.rs
- [x] T013 [US3] Right `SidePanel` "Properties": Part section (when a part is selected) then `look::details` for the active tab; collapsible like the left; View › Properties Panel (renamed from Look Panel) toggles it, in apps/vitrine/src/panels.rs, apps/vitrine/src/menu.rs and apps/vitrine/src/main.rs

---

## Phase 6: User Story 4 - Movement options and status at the bottom (P2)

**Independent Test**: quickstart step 4.

- [x] T014 [US4] Status bar `TopBottomPanel::bottom` (≈22 pt): file name · triangles · parts — fps (ms and vertices/textures when Statistics is on); remove the corner readout, in apps/vitrine/src/panels.rs and apps/vitrine/src/main.rs
- [x] T015 [US4] Draw the mode pill centred at the bottom of the 3D view rect (not the window), just above the status bar, in apps/vitrine/src/navigation.rs and apps/vitrine/src/main.rs

---

## Phase 7: Polish & Cross-Cutting Concerns

- [x] T016 Layout test (headless egui run at 800 × 500 with ribbon and both panels expanded): central 3D rect ≥ 200 × 150 pt and no panel rects overlap; with all collapsed the central rect ≥ 90 % of the window (SC-001, SC-003), in apps/vitrine/src/panels.rs
- [x] T017 Rename the menu item "Look Panel" to "Properties Panel" and update any Settings › Shortcuts text mentioning the Look panel, in apps/vitrine/src/menu.rs and apps/vitrine/src/settings.rs
- [x] T018 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `scripts/bundle.sh`; screenshot check at default and minimum window size
- [ ] T019 Owner runs quickstart.md in the bundle

## Phase 8: Owner's change after approval (2026-12-02)

- [x] T020 Side panels start collapsed at every launch (ribbon state and tab still restored); update the layout test, in apps/vitrine/src/panels.rs
- [x] T021 Collapsed bars show "Scene tree" / "Properties" vertically under the caret; the whole bar expands on click, in apps/vitrine/src/main.rs
- [x] T022 fmt, clippy, tests; bundle; screenshot

## Dependencies & Execution Order

- Setup T001–T003 in parallel → Foundational T004 → T005 → US1 (T006 → T007 → T008 → T009) → US2 (T010) and US3 (T011, T012 → T013) → US4 (T014, T015) → Polish.
- main.rs is touched by T004, T009, T010, T013, T014, T015: those run in order.

## Parallel Example

T001 (theme), T002 (ribbon.rs) and T003 (NOTICE) touch different files. T011 (scene_tree.rs) and T012 (look.rs) can run side by side.

## Implementation Strategy

MVP = US1 (ribbon replaces the Look window). Then US2/US3 dock the panels, US4 tidies the bottom. Each story is checked in the bundle by screenshot before the next.
- Checked by screenshot (build 179): ribbon, docked panels, status bar, pill. Not checked by hand: clicking, collapsing, minimum window size (covered by the headless layout test), Game/Esc (no Accessibility for UI automation).
