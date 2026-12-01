# Data Model: Scale bar and axis labels

## Length
- **Fields**: millimetres (f32).
- **Rules**: shown as "<n> mm" below 1000 mm, "<n> m" from 1000 mm, up to three decimals, trailing zeros removed.

## Grid step
- **Fields**: major spacing in mm (round 1/2/5 × 10ⁿ); minor = major / 10.
- **Rules**: derived from the orbit distance each frame; the same value drives the ground grid and the axis labels.
