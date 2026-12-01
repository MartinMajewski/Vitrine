# UI Contract: File commands

| Menu item | Shortcut | Enabled when | Effect |
|-----------|----------|--------------|--------|
| Save | ⌘S | a model is open and no job runs | write to the open path in its format; confirm before replacing differing companion files |
| Save As… | ⇧⌘S | a model is open and no job runs | save dialog in the model's folder, name pre-filled, one filter per writable format; on success the new path is the open document |

Messages in the Scene panel: "Saving…" while running, "Saved <file>" on success, the error text on failure, "Save cancelled" when the confirmation is declined.
