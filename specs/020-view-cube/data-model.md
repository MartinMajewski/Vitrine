# Data Model: View cube overhaul

## Cube zone
- **Fields**: projected outline (screen points), outward normal, click direction, optional label (text + up vector), facing (0–1, added in 022).
- **Kinds**: face (label, direction = normal), edge bevel (direction = sum of the two face normals), corner (direction = (±½, ±½, ±√½)).
- **Rules**: zones whose normal faces away from the viewer are not drawn or hit; labels are hidden when their face is nearly edge-on.
