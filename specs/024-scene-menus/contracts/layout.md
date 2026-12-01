# UI Contract: in-scene layout

```text
┌ View │ Display │ Lighting ───────────────────────────── ⌃ ┐  ribbon (≈72 pt; ⌃ collapses to the tab row)
├────────┬──────────────────────────────────┬─────────────┤
│ Scene  │                        ┌─cube─┐  │ Properties  │
│ tree   │        3D view         └──────┘  │ PART …      │
│ (◂)    │                                  │ LIGHTING …  │  (▸)
│        │ xyz ├20mm┤ [Orbit|Turntable|Game]│             │
├────────┴──────────────────────────────────┴─────────────┤
│ kart.obj · 764 252 triangles · 1 part            60 fps │  status bar
└──────────────────────────────────────────────────────────┘
```

| Control | Effect |
|---------|--------|
| Tab click | shows that tab's groups; context panel shows that tab's details |
| Double-click tab / ⌃ | collapse or expand the ribbon |
| ◂ / ▸ on a panel edge | collapse/expand left / right panel |
| View › Scene Panel / Properties Panel (menu) | same as ◂ / ▸ |
| Narrow window | ribbon groups shrink, collapse to a drop-down, then move into » (SolidCraft fit) |
