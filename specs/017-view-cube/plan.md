# Implementation plan

Add camera orientation, rotate-about-pivot and ground-retarget helpers in render/camera. Add a pure projected polygon model and egui cube painter in the app. Partition each visible face into centre, four edge strips and four corner triangles, mapping shared zones to 26 integer directions. Consume pointer input in the cube rectangle. Navigation caches selected placement bounds, adds current model offset, and rotates target using the orientation delta for every input source. Frame/Home reset remembered pivot. Use existing theme tokens only.

Constitution: format-agnostic, no dependencies, tested maths and interaction geometry, existing approved UI design, isolated worktree. No renderer shader changes.
