# Feature Specification: In-scene menu overhaul (ribbon, scene graph, properties)

**Feature Branch**: `024-scene-menus`

**Created**: 2026-12-01

**Status**: Draft

**Input**: User description: "In-scene menu overhaul." Owner's direction (2026-12-01, from layout previews): "I want a ribbon band on top like SolidCraft, Fusion, Word, etc. uses where the different categories like Lighting, Object visualization, Tools (e.g. a Scale tool in the future) will live. The Scene Graph should be on the left as a collapsable panel and context sensitive value inputs should have a collapsable panel to the right. Movement Options can stay on the bottom." Panels stay until closed (no auto-hide). In scope: Scene panel, Look panel, mode pill, status readout.

## Clarifications

### Session 2026-12-01

- Q: Which layout concept? → A: Ribbon on top (like SolidCraft, Fusion, Word) with categories such as Lighting, Object visualisation, later Tools; scene graph as a collapsible left panel; context-sensitive values in a collapsible right panel; movement options stay at the bottom.
- Q: Which elements are in scope? → A: Scene panel, Look panel, mode pill, status readout.
- Q: Should panels auto-hide while navigating? → A: No; they stay until closed.
- Q: Which ribbon tabs first? → A: View · Display · Lighting (Tools added with its first tool).
- Q: What does the right panel show? → A: Follows the ribbon and the selection: Part section when a part is selected, then the active tab's details.
- Q: Where does the status readout go? → A: A thin status bar along the window bottom.
- Q: What happens to the floating part preview card? → A: Its content (texture with R/G/B/A channels, material sphere) moves into the right panel's Part section; the card is retired.
- Q: How should the ribbon's buttons look? → A: Large icon with the label underneath, grouped with the group name below (SolidCraft/Fusion style), about 72 pt tall.

### Session 2026-12-02

- Owner approved build 182 with one change: the side panels start collapsed at every launch ("looks cleaner"), and the collapsed bars show their names "Scene tree" and "Properties" written vertically.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ribbon across the top (Priority: P1)

A ribbon band runs along the top of the window with tabs for categories. Each tab shows its commands as labelled buttons and compact controls grouped in sections. The first tabs are **View** (Frame Model, Home, standard views, Statistics), **Display** (Textured / Colours only / Wireframe, Hide back edges, grid) and **Lighting** (presets Studio / Sky / Night / Flat; Shadows, Ambient occlusion and Sky toggles; More… opens the details in the context panel). A Tools tab is added with its first tool. Choosing a tab swaps the commands; the 3D view below stays put.

**Why this priority**: The ribbon replaces the floating Look panel and gives future tools (e.g. a Scale tool) a home.

**Independent Test**: Click each tab: its commands appear; using one changes the view as the old Look panel did.

**Acceptance Scenarios**:

1. **Given** a model is open, **When** the owner clicks a ribbon tab, **Then** that tab's command groups show and the previously shown ones hide.
2. **Given** the Lighting commands, **When** the owner picks a lighting preset, **Then** the view relights exactly as the old Look panel's preset buttons did.
3. **Given** the ribbon, **When** the owner collapses it (double-click a tab or a collapse control), **Then** only the tab names remain and the 3D view grows.

---

### User Story 2 - Scene graph on the left (Priority: P1)

The part tree (file name, triangle count, parts with show/hide/ghost) lives in a panel docked to the left edge, full height below the ribbon. It can be collapsed to a thin edge and expanded again.

**Why this priority**: Navigating parts is a core task; a docked panel no longer floats over the model.

**Independent Test**: Collapse and expand the left panel; the tree keeps its state.

**Acceptance Scenarios**:

1. **Given** a model is open, **Then** the left panel lists its parts with the existing show/hide/ghost controls.
2. **Given** the left panel, **When** the owner collapses it, **Then** it shrinks to an edge tab and the 3D view widens; expanding restores it.

---

### User Story 3 - Context panel on the right (Priority: P1)

A collapsible panel docked to the right shows the value inputs for what is currently in focus: a **Part** section on top while a part is selected (name, material, texture preview, visibility), and below it the detailed values of the active ribbon tab (e.g. Lighting → key/fill/rim sliders, shadow softness, AO radius and strength, ambient, exposure).

**Why this priority**: Detailed sliders no longer crowd the ribbon or float over the model.

**Independent Test**: Change focus (e.g. select a part or a ribbon command): the right panel's content follows.

**Acceptance Scenarios**:

1. **Given** the right panel, **When** the owner collapses it, **Then** it shrinks to an edge tab and the view widens.

---

### User Story 4 - Movement options and status at the bottom (Priority: P2)

The mode pill (Orbit / Turntable / Game, Spin) stays at the bottom centre. The status readout moves into a thin full-width status bar along the bottom of the window (file name, triangles, parts, fps); the mode pill floats just above it.

**Why this priority**: The owner wants movement options to stay where they are; status is secondary.

**Independent Test**: Switch modes from the pill; read fps.

**Acceptance Scenarios**:

1. **Given** any layout state, **Then** the mode pill is reachable at the bottom centre and never covered by the side panels.

### Edge Cases

- No model open: ribbon and panels show, the scene graph shows "File › Open… or drop a model here".
- Narrow window (minimum 800 × 500): both side panels expanded still leave a usable 3D view; the ribbon's groups shrink to icons or scroll rather than overlap.
- View cube, axis indicator and scale bar stay inside the 3D view area (between the panels, below the ribbon).
- The View menu's Scene Panel / Look Panel items toggle the new left / right panels.
- Game mode: ribbon and panels stay; mouse capture still works in the 3D view only.
- Panels stay open until the owner closes them (no auto-hide).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A ribbon with category tabs MUST run along the top of the window; each tab MUST show its commands in labelled groups.
- **FR-002**: The ribbon MUST be collapsible to its tab row and expandable again.
- **FR-003**: The scene graph MUST be a panel docked to the left edge, collapsible to an edge tab.
- **FR-004**: A context panel MUST be docked to the right edge, collapsible to an edge tab, showing the value inputs for the current focus.
- **FR-005**: Every control of the former Look panel MUST be reachable from the ribbon or the context panel; none may be lost.
- **FR-006**: The mode pill MUST stay at the bottom centre of the 3D view.
- **FR-009**: The ribbon MUST offer the tabs View, Display and Lighting with the commands listed in User Story 1.
- **FR-010**: The context panel MUST show a Part section while a part is selected and the active tab's detailed values below it.
- **FR-012**: Ribbon commands MUST be large icon buttons with the label underneath, grouped with the group name below, in a band about 72 pt tall.
- **FR-013**: The Part section MUST show what the former preview card showed: texture with R/G/B/A channel views and the material sphere.
- **FR-011**: A status bar along the window bottom MUST show file name, triangle count, part count and fps.
- **FR-007**: The ribbon's collapsed/expanded state and tab MUST persist across launches; both side panels MUST start collapsed at every launch.
- **FR-014**: A collapsed side panel's bar MUST show its name ("Scene tree", "Properties") written vertically; clicking anywhere on the bar expands it.
- **FR-008**: The 3D view (and the view cube, axis indicator and scale bar in it) MUST occupy the space between the panels and below the ribbon; nothing floats over the model except the mode pill, the view cube, axes and scale bar (plus the Game-mode minimap and the separate Settings window, which are not in-scene panels; the part preview card is retired; its content lives in the context panel).

### Key Entities

- **Ribbon tab**: a named category with groups of commands.
- **Panel state**: for ribbon, left and right panel: expanded or collapsed; persisted.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With both side panels collapsed and the ribbon collapsed, the 3D view covers at least 90 % of the window.
- **SC-002**: Every former Look-panel setting can be reached in at most 2 clicks.
- **SC-003**: At the minimum window size, no panel overlaps another or the mode pill.
- **SC-004**: Panel states are the same after a relaunch in 100 % of tries.

## Assumptions

- The native macOS menu bar (016) stays as it is; the ribbon complements it.
- A future Tools tab may start with a placeholder or be added with its first tool (e.g. Scale).
- Visual style follows the corporate design tokens (Constitution V).
