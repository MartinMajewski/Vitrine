# Data Model: In-scene layout

## Layout state (persisted as `layout.v1`)
- **Fields**: ribbon expanded (bool), left panel expanded (bool), right panel expanded (bool), active tab (View | Display | Lighting).
- **Defaults**: all expanded, tab Lighting. Fallback: left/right from `panels.v1` when `layout.v1` is missing.

## Ribbon tab
- **Fields**: name, groups.
- **Group**: name, buttons. **Button**: icon, label, action, selected (for toggles/presets).
- **Tabs (v1)**: View {Navigate: Frame, Home; Views: Front, Top, Right, Iso; Info: Statistics} · Display {Mode: Textured, Colours, Wireframe; Options: Back edges, Grid} · Lighting {Presets: Studio, Sky, Night, Flat; Effects: Shadows, AO, Sky, More…}.
