# Data Model: camera flight

## Flight
- **Fields**: start camera, goal camera, progress 0–1.
- **States**: none → flying (cube click, Home, Frame Model, focus; skipped when Reduce motion is on) → none (progress reaches 1, manual input, new model).
- **Rules**: a new move starts from the current pose towards the new goal; the goal is applied exactly at the end.
