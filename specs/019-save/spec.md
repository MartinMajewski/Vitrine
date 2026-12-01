# Feature Specification: Save and Save As

**Feature Branch**: `019-save`

**Created**: 2026-12-01 (backfilled through `/speckit-specify` on 2026-12-01)

**Status**: Implemented (build 140), awaiting owner approval

**Input**: User description: "Change the wording from Export to Save (Saves the object with same name and same extension) / Save As (Gives the save dialog where the user can chose a name and a new format)"

## Clarifications

### Session 2026-12-01

- Q: If a format's plug-in is turned off in Settings › Plug-ins, should Save As still offer that format? → A: No, hide it; Save As lists only formats it can write.
- Q: When the open file's own format can't be written (its plug-in is turned off), what should Save do? → A: Open the Save As dialog instead.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Save writes back to the open file (Priority: P1)

The owner opens a model, changes it (for example its up axis) and chooses File › Save or presses ⌘S. The model is written over the file it was opened from, keeping its name and its format, with no dialog.

**Why this priority**: Saving a change in place is the everyday action; today it needs a dialog and a manual overwrite.

**Independent Test**: Open a sample, change its up axis, Save, reopen the same file: the change is there.

**Acceptance Scenarios**:

1. **Given** an open model loaded from `kart.obj`, **When** the owner chooses Save, **Then** `kart.obj` is rewritten in OBJ format and the panel reports "Saved kart.obj".
2. **Given** the save also writes companion files (material file, textures) that already exist with different content, **When** the owner chooses Save, **Then** Vitrine asks once before replacing them, and Cancel writes nothing.
3. **Given** writing fails (e.g. the file is read-only), **When** the owner chooses Save, **Then** an error is shown and the open document is unchanged.

---

### User Story 2 - Save As picks a new name and format (Priority: P1)

The owner chooses File › Save As… or presses ⇧⌘S. The save dialog opens in the model's folder with its name filled in; the owner picks a name and any format that can be written. After a successful save the new file is the open document, so a later Save writes there.

**Why this priority**: It replaces Export, the only way to convert a model to another format.

**Independent Test**: Save As `.stl`, then Save: only the `.stl` changes, the original file is untouched.

**Acceptance Scenarios**:

1. **Given** an open `kart.obj`, **When** the owner Saves As `kart.stl`, **Then** `kart.stl` is written as STL and the panel shows `kart.stl` as the open model.
2. **Given** that Save As, **When** the owner then chooses Save, **Then** `kart.stl` is rewritten and `kart.obj` is not touched.
3. **Given** the dialog is cancelled, **Then** nothing is written and the open document stays the same.

---

### User Story 3 - Commands are discoverable (Priority: P2)

The File menu shows Save and Save As… with their shortcuts in place of Export…; Settings › Shortcuts lists both.

**Why this priority**: Wording and listing only; the actions work without it.

**Independent Test**: Open the File menu and Settings › Shortcuts.

**Acceptance Scenarios**:

1. **Given** no model is open, **Then** Save and Save As… are disabled.
2. **Given** a model is open, **Then** both are enabled and show ⌘S and ⇧⌘S.

### Edge Cases

- A save or open is already running: Save and Save As do nothing until it finishes.
- The format of the open file cannot be written (its plug-in is turned off): Save opens the Save As dialog instead; Save As does not list that format.
- Save rewrites the file through the format's writer, so data Vitrine does not read (e.g. animations) is dropped, as with the former Export.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The File menu MUST offer "Save" (⌘S) and "Save As…" (⇧⌘S) instead of "Export…".
- **FR-002**: Save MUST write the open model to the file it was opened from (or last saved as), in that file's format, without a dialog; if that format cannot be written, Save MUST open the Save As dialog instead.
- **FR-003**: Save As MUST open a save dialog pre-filled with the model's name and folder, offering only formats whose plug-in can write and is turned on in Settings › Plug-ins.
- **FR-004**: After a successful Save As, the saved file MUST become the open document (shown name and target of the next Save).
- **FR-005**: Companion files that already exist with different content MUST only be replaced after one confirmation (018's rule); Cancel MUST write nothing.
- **FR-006**: Save and Save As MUST be disabled when no model is open.
- **FR-007**: Settings › Shortcuts MUST list ⌘S Save and ⇧⌘S Save As.

### Key Entities

- **Open document**: the model on screen and the file it belongs to; Save writes to that file, Save As changes it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Saving a change in place takes one keystroke (⌘S) and no dialog.
- **SC-002**: After Save, reopening the file shows the change in 100 % of tries with each built-in format (STL, OBJ, 3MF, glTF/GLB).
- **SC-003**: After Save As to another format followed by Save, the original file's modification time is unchanged.

## Assumptions

- Vitrine has no "unsaved changes" marker or close-without-saving prompt; there is no document model beyond the open file.
- The former Export behaviour (dialog, format choice, confirmation for companion files) is reused unchanged by Save As.
