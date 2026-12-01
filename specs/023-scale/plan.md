# Implementation Plan: Scale bar and axis labels

## Structure
- New `apps/vitrine/src/scale.rs`: `nice_length(max_mm)`, `format_length(mm)` (tested); `bar(painter, viewport, mm_per_point)` right of the axis indicator; `axis_labels(painter, rect, view_proj)` projects (i·100, 0, 0) and (0, i·100, 0).
- `apps/vitrine/src/main.rs`: draw both with the axes when not in Game mode; mm per point = 2·distance·tan(fov/2) / viewport height (as `OrbitCamera::pan`).

## Constitution Check
I: no format code. II: one small module, no dependency. III: unit tests for the number logic. V: colours and sizes from tokens. Pass.
