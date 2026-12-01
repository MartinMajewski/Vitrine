# Quickstart: validate Save and Save As

1. `scripts/bundle.sh`, quit other Vitrine builds, `open dist/Vitrine.app`.
2. Open a copy of `samples/parts.obj`. File menu shows Save ⌘S and Save As… ⇧⌘S, both enabled; with no model both are disabled.
3. Right-click the root row › Up Axis › +Y, press ⌘S. Expect "Saved parts.obj"; reopen it: it stands on +Y.
4. ⇧⌘S, choose STL, save `parts.stl`. The Scene panel shows `parts.stl`. Press ⌘S: only `parts.stl` gets a new modification time (`ls -l`).
5. Settings › Shortcuts lists ⌘S Save and ⇧⌘S Save As.
