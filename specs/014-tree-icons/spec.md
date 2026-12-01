# Feature Specification: Eye and ghost icons

**Created**: 2026-12-01 | **Status**: Ready

## User Scenarios & Testing

### User Story 1 — Readable toggles (P1)
In the Scene tree, show/hide is an eye (open when shown, crossed out when hidden) and ghosting is a ghost, drawn bright when the part is ghosted and dim when solid. Tooltips stay (Hide/Show, Ghost/Solid).

## Requirements
- **FR-001** Icons come from the Phosphor icon font (MIT), embedded in the app; no network at run time.
- **FR-002** The font also provides the house icon for the view cube's Home button (feature 017).

## Success Criteria
- **SC-001** The icons render in the running app (Arial and egui's fonts have no eye or ghost).
