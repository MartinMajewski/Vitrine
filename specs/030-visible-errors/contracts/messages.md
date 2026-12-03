# Contract: Open error messages

| Situation | Message |
|---|---|
| A plug-in claims `.ext` but is turned off, none enabled claims it | `The {plug-in name} plug-in is turned off — turn it on in Settings › Plug-ins` |
| No plug-in claims `.ext` | `No plug-in opens .ext files` (unchanged) |
| An enabled plug-in claims `.ext` | Opens with it (unchanged) |

Status bar left text: job (spinner + text) › message (errors in `semantic.danger`, notes muted) › model info. Frame time on the right is unchanged.
