# UI Contract: camera moves

| Trigger | Reduce motion off | Reduce motion on |
|---------|-------------------|------------------|
| Cube face/edge/corner click | 0.4 s eased flight to the view | instant |
| Home (cube icon, View menu) | flight to origin + default view, zoom kept | instant |
| Frame Model (F, menu, 3D-mouse button) | flight to framing | instant |
| Double-click focus (Orbit) | flight to the part's framing | instant |
| Open model | instant | instant |

In Turntable the target stays on the model centre during and after a flight; only the direction changes.

Interrupt: drag, scroll/pinch, arrow keys, 3D-mouse movement stop a flight where it is.
