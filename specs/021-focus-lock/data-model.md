# Data Model: Focus lock

## Focus lock
- **Fields**: locked part centre in model space (before the model's fall offset). The part is the current selection; a selection change ends the lock.
- **States**: unlocked → locked (double-click in Orbit on a part) → unlocked (pan, selection change, F, Home, new model, mode switch).
- **Rules**: never locked in Turntable or Game; the crosshair is shown exactly while locked.
