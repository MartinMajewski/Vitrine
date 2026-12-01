# UI Contract: View cube

| Pointer action on | Result |
|-------------------|--------|
| Face | camera looks along that axis (e.g. FRONT → from −Y); TOP shows BACK at the top of the screen, BOTTOM shows FRONT at the top |
| Edge bevel | camera 45° between the two faces |
| Corner chamfer | camera at 45° elevation, 45° azimuth in that octant |
| Home icon (top-right of the cube's box) | origin and default view, zoom kept |
| Hover | zone highlighted; tooltip names the direction (e.g. "Top · Front · Right") |

Placement: cube in the viewport's top-right corner; axis indicator in the bottom-left corner; Look panel on the right edge below the cube. All three hidden or unchanged in Game mode as before (cube and axes hidden).
