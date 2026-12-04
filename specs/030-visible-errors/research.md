# Research: Visible Open Errors

## R1 — Where the error text is built
- **Decision**: In `PluginHost::import_with`, when no enabled plug-in claims the extension, look for one that claims it but is turned off and return "The {name} plug-in is turned off — turn it on in Settings › Plug-ins".
- **Rationale**: The host already knows which plug-ins are turned off (`is_enabled`); building the text there keeps one source of truth for the app and tests.
- **Alternatives**: Building the text in the app (would duplicate the extension lookup).

## R2 — Status bar content
- **Decision**: The left label shows job › message › model info (owner's pick, clarify session 2026-12-04). A running job adds an egui `Spinner` sized to the bar's text. Errors use `color("semantic.danger")`, notes and model info stay muted. The left label truncates (`Label::truncate`) so the right-hand frame time keeps its place.
- **Rationale**: Reuses the job/message state the Scene tree panel already reads; one line of priority logic.
- **Alternatives**: Toasts or a sheet (excluded by FR-007); adding after the model info (owner rejected).

## R3 — Message lifetime
- **Decision**: Unchanged — a message stays until the next job result replaces it; a successful open with no warnings clears it (existing `poll_job` behaviour).
- **Rationale**: Matches the Scene tree panel today (spec assumption).
