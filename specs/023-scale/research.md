# Research: Scale bar and axis labels

## Bar length
- **Decision**: largest 1/2/5 × 10ⁿ mm not wider than 125 pt at the orbit target's depth (mm per point = 2·distance·tan(fov/2)/viewport height).
- **Alternatives considered**: fixed bar width with odd numbers (rejected: hard to read).

## Units (clarified)
- **Decision**: mm below 1 m, m from 1 m; trailing zeros trimmed.
- **Alternatives considered**: always mm; mm/cm/m (owner chose mm/m).

## Zoom-following grid (clarified)
- **Decision**: major spacing = `nice_length(orbit distance / 4)`, minor = major / 10; labels on the same majors. At the default 600 mm distance this gives today's 100 mm grid.
- **Rationale**: ten labelled majors then span about 2.5 × the view distance, i.e. the area around the model; a 1.9 mm model framed at ~3.3 mm gets 0.5 mm majors.
- **Alternatives considered**: base on model size (rejected: zooming would not change it); continuous fading between levels (deferred: steps are acceptable per spec assumptions).

## Bar vs grid (clarified)
- **Decision**: independent; both round, may differ.

## Passing the step to the shader
- **Decision**: reuse the unused `display.y` component of the frame uniform.
- **Rationale**: no layout or buffer-size change; the shader already reads `frame.display`.
