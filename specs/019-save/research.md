# Research: Save and Save As

## Where Save writes
- **Decision**: the path the model was opened from, or the last Save As target.
- **Rationale**: matches macOS document apps; the owner asked for "same name and same extension".
- **Alternatives considered**: always ask on first Save (rejected: the owner wants no dialog); write a copy next to the original (rejected: not what was asked).

## Format for Save
- **Decision**: the plug-in that handles the open file's extension.
- **Rationale**: the host already selects the exporter by file name (018 contract 0.2.0).
- **Alternatives considered**: remember the importer plug-in id (rejected: same result for every built-in format, more state).

## Unsaved-changes tracking
- **Decision**: none.
- **Rationale**: not requested; Vitrine has no document model (Constitution II).
- **Alternatives considered**: an edited dot in the title and a prompt on close (deferred until asked).

## Formats offered by Save As (clarified 2026-12-01)
- **Decision**: only plug-ins that can export and are turned on.
- **Rationale**: the owner chose to hide turned-off formats; picking one could only fail.
- **Alternatives considered**: list them and show the error; list them greyed out (rfd's native dialog cannot grey out filters).

## Save when the open format can't be written (clarified 2026-12-01)
- **Decision**: Save opens the Save As dialog.
- **Rationale**: the owner's choice; nothing fails silently and the change can still be saved.
- **Alternatives considered**: show the "No plug-in saves .x files" error (previous behaviour).
