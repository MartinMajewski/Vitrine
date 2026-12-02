# Contract: Mesh precision sheet

**Shown when**: Save As target chosen, the open model has `original` bytes, and the target extension is written by an export plug-in. Not shown for the original format, nor for models from mesh formats.

**Layout** (owner's pick): title "Mesh precision"; line "<source name> → <target name>"; radio Coarse / Normal / Fine / Custom; fields Max. deviation [mm], Max. angle [°] (editable only in Custom; show the preset's values otherwise); result line "≈ N triangles · ≈ X MB" (exact values, formatted), "Computing…" while busy, or the error; buttons Cancel / Save (Save disabled until Ready).

**Behaviour**: opens with the last confirmed precision; edits trigger a recompute after 300 ms; Save writes the computed file via the existing related-file clash check; Cancel closes without writing; Esc = Cancel, Return = Save when Ready.
