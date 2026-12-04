# Data Model: Visible Open Errors

No new state. The status bar reads existing `App` fields:

| Field | Type | Meaning |
|---|---|---|
| `job` | `Option<(String, Receiver<Done>)>` | Running open/save/download and its text |
| `message` | `Option<(String, bool)>` | Last result text; `true` = error |
| `scene` | `Option<(Scene, PathBuf, usize)>` | Open model, for the default text |

Priority for the left text: `job` → `message` → model info / "No model".
