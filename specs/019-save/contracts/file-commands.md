# UI Contract: File commands

| Menu item | Shortcut | Enabled when | Effect |
|-----------|----------|--------------|--------|
| Save | ⌘S | a model is open | write to the open path in its format; confirm before replacing differing companion files. If no turned-on plug-in writes that format, open Save As instead |
| Save As… | ⇧⌘S | a model is open | save dialog in the model's folder, name pre-filled, one filter per plug-in that can export and is turned on; on success the new path is the open document |

While an open or save job runs, both commands are ignored (the menu items stay enabled).

Messages in the Scene panel: "Saving…" while running, "Saved <file>" on success, the error text on failure, "Save cancelled" when the confirmation is declined.
