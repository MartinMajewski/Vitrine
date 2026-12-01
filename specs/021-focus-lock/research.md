# Research: Focus lock and a pan-free turntable

## Lock trigger
- **Decision**: double-click (primary button) on a part in Orbit; single click only selects.
- **Rationale**: owner's request; a hidden pivot change on selection was not noticeable.
- **Alternatives considered**: keep pivot-on-select (017) — rejected by the owner.

## Unlock events
- **Decision**: any pan input, a selection change, Frame Model, Home, opening a model.
- **Rationale**: owner listed pan, deselection, another selection; F/Home/new model reset the view, so a lock pointing at an old part would be wrong.

## Turntable pivot and limits
- **Decision**: always the model's centre (clarified); pan inputs ignored; elevation clamped to ±89°.
- **Rationale**: owner's choice; ±90° leaves the screen-up direction undefined.

## Lock indicator (clarified)
- **Decision**: small crosshair at the locked centre, drawn by the UI on top of the 3D view.
- **Alternatives considered**: note in the mode pill; nothing (both shown as previews; owner picked the crosshair).
