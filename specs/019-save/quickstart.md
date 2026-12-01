# Quickstart: validate Save and Save As

1. `scripts/bundle.sh`, quit other Vitrine builds, `open dist/Vitrine.app`.
2. With no model, File › Save and Save As… are disabled. Open a copy of `samples/parts.obj`: both are enabled and show ⌘S and ⇧⌘S.
3. Right-click the root row › Up Axis › +Y, press ⌘S. Expect "Saved parts.obj"; reopen it: it stands on +Y.
4. ⇧⌘S, choose STL, save `parts.stl`. The Scene panel shows `parts.stl`. Press ⌘S: only `parts.stl` gets a new modification time (`ls -l`).
5. Repeat step 4 with 3MF (`parts.3mf`) and glTF binary (`parts.glb`); reopen each after ⌘S: the model looks the same (SC-002).
6. Settings › Plug-ins: turn off STL. ⇧⌘S: STL is not in the format list. Open `parts.stl` was saved earlier — reopen is not possible with STL off, so instead open `parts.obj`, Save As `parts.stl` is not offered; turn STL back on, open `parts.stl`, turn STL off, press ⌘S: the Save As dialog opens instead of an error.
7. Settings › Shortcuts lists ⌘S Save and ⇧⌘S Save As.
