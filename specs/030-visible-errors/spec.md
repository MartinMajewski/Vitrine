# Feature Specification: Visible Open Errors

**Feature Branch**: `030-visible-errors`
**Created**: 2026-12-04
**Status**: Draft
**Input**: User description: "Show open/import errors where the user can see them. Today, when opening a model fails (for example \"No plug-in opens .stl files\" because the STL plug-in is switched off in Settings → Plug-ins), the error and the \"Opening…\" spinner are drawn only inside the Scene tree side panel. When that panel is collapsed the user sees nothing. Make job progress and the last message also appear in the bottom status bar. For a format whose plug-in is switched off, say so and point to Settings → Plug-ins. Keep it small: no new windows or toasts."

## Clarifications

### Session 2026-12-04

- Q: Where should open progress and errors appear in the bottom status bar? → A: They replace the left-hand text (model name and statistics) while a job runs or a message is shown; the frame time stays on the right.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See why a file did not open (Priority: P1)

The owner double-clicks a model in Finder while the Scene tree panel is collapsed. Opening fails. The status bar at the bottom of the window shows the error in the danger colour, so the owner knows what went wrong without opening any panel.

**Why this priority**: This is the bug that was reported: a valid 72 MB STL scan "would not open" and the app gave no feedback at all.

**Independent Test**: Collapse the Scene tree panel, open a file no plug-in reads (e.g. `model.xyz`), and check that the status bar shows the error.

**Acceptance Scenarios**:

1. **Given** the Scene tree panel is collapsed, **When** opening a file fails, **Then** the status bar shows the error message in the danger colour.
2. **Given** the Scene tree panel is open, **When** opening a file fails, **Then** the error still shows in the panel as before and also in the status bar.
3. **Given** an error is shown, **When** a later file opens successfully, **Then** the error is gone and the status bar shows the model's name and statistics.

---

### User Story 2 - See that a file is still loading (Priority: P2)

While a large file opens, saves, or downloads, the status bar shows a spinner with the job's text ("Opening Mesh.stl…", "Saving…", "Downloading …"), so the owner knows the app is busy and not stuck.

**Why this priority**: Large scans take seconds to open; without feedback the owner cannot tell "slow" from "failed".

**Independent Test**: Collapse the Scene tree panel, open a large model, and watch the status bar while it loads.

**Acceptance Scenarios**:

1. **Given** any job is running, **When** the owner looks at the status bar, **Then** it shows a spinner and the job's text.
2. **Given** the job finishes, **When** the next frame is drawn, **Then** the spinner is gone.

---

### User Story 3 - Know when a plug-in is switched off (Priority: P2)

The owner opens a file whose format belongs to a plug-in that is turned off in Settings › Plug-ins. The error names the plug-in and says where to turn it back on, instead of claiming no plug-in exists.

**Why this priority**: This was the actual cause of the reported failure; the old message ("No plug-in opens .stl files") was wrong, because one does.

**Independent Test**: Turn off the STL plug-in in Settings › Plug-ins, open an STL file, and read the message.

**Acceptance Scenarios**:

1. **Given** the STL plug-in is turned off, **When** the owner opens an `.stl` file, **Then** the message reads "The STL plug-in is turned off — turn it on in Settings › Plug-ins".
2. **Given** no plug-in at all claims an extension, **When** the owner opens such a file, **Then** the message stays "No plug-in opens .xyz files".

### Edge Cases

- A message is longer than the status bar is wide: it is cut off at the end with an ellipsis rather than pushing the frame-time readout off screen; the full text stays readable in the Scene tree panel.
- A note (not an error), such as import warnings or "Saved …", shows muted, not in the danger colour.
- A job and a message at the same time: the spinner and job text take priority while the job runs.
- Two plug-ins claim the same extension and only one is turned off: the file opens with the enabled one; no error.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The status bar MUST show the current job (spinner and its text) whenever a job runs, whether or not the Scene tree panel is open, in place of the left-hand model text; the frame time stays on the right.
- **FR-002**: When no job runs, the status bar MUST show the last message in place of the left-hand model text, in the danger colour for errors and muted for notes.
- **FR-003**: The status bar MUST keep showing the model name and statistics when there is no job and no message, as today.
- **FR-004**: The Scene tree panel MUST keep showing jobs and messages as today.
- **FR-005**: When a file's extension is claimed only by plug-ins that are turned off, the error MUST name the plug-in and point to Settings › Plug-ins.
- **FR-006**: When no plug-in claims the extension, the existing "No plug-in opens .<ext> files" message MUST stay unchanged.
- **FR-007**: No new windows, sheets, toasts or dialogs.
- **FR-008**: Colours MUST come from design tokens (Constitution V).

### Key Entities

- **Job**: a running open, save or download, with a short text.
- **Message**: the last result text, either an error or a note.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the Scene tree panel collapsed, a failed open is visible in the status bar within one second, in 100% of failure cases.
- **SC-002**: Opening a file whose plug-in is turned off tells the owner the plug-in name and where to turn it on, with no other investigation needed.
- **SC-003**: While a large model (≥ 1 million triangles) opens, the owner sees a busy indicator for the whole load.

## Assumptions

- The status bar has room for one line; long messages are shortened there, and the Scene tree panel stays the place for the full text.
- A message stays until the next job or message replaces it, as it does in the Scene tree panel today; no timed dismissal.
- The plug-in's display name (e.g. "STL") comes from the plug-in's own information, so the core stays format-agnostic.
