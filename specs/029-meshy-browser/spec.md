# Feature Specification: Meshy Library Gallery

**Feature Branch**: `029-meshy-browser` (work happens on `MartinMajewski/meshy-browser`)

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Meshy library gallery: a floating overlay panel under the ribbon, opened from a new ribbon group "Online Services" with a Meshy-logo button. Login with a Meshy API key (kept in the macOS Keychain) plus an "Open Meshy dashboard" button. Logged in: scrollable grid of square cards for every finished model in the account, newest first, thumbnail with name/prompt caption. Click a card → context menu "Show in Vitrine" → model downloads and opens like a local file. Refresh and Log out. Downloads are never silently overwritten by Save and do not appear in Recent."

## Clarifications

### Session 2026-12-03

- Q: Where does the ribbon button's Meshy logo come from? → A: A simple monochrome mark drawn for Vitrine in theme colours (no official artwork shipped); swappable later.
- Q: How many models load for a very large library? → A: First page quickly, further pages as the owner scrolls to the end.
- Q: What happens to downloaded files after quit? → A: They are deleted when Vitrine quits.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Log in to Meshy (Priority: P1)

The owner clicks the Meshy-logo button in the ribbon's "Online Services" group. A panel appears directly under the ribbon. Not being logged in, it shows a login form: a field for the Meshy API key, a "Log in" button, and an "Open Meshy dashboard" button that opens the page where keys are created.

**Why this priority**: Nothing else works without it.

**Independent Test**: Open the panel with no stored key, paste a valid key, press Log in; the form is replaced by the gallery. Restart the app: the panel goes straight to the gallery.

**Acceptance Scenarios**:

1. **Given** no stored key, **When** the panel opens, **Then** the login form is shown.
2. **Given** the login form, **When** the owner presses "Open Meshy dashboard", **Then** the Meshy API-keys page opens in the default browser.
3. **Given** a wrong key, **When** the owner presses Log in, **Then** a plain-language error is shown, the key is not stored, and the form stays.
4. **Given** a valid key, **When** the owner logs in, **Then** the key is stored in the macOS Keychain and the gallery loads.
5. **Given** a logged-in owner, **When** they press Log out, **Then** the stored key is deleted and the form returns.

---

### User Story 2 - Browse the Meshy library (Priority: P1)

Logged in, the panel shows a scrollable grid of square cards, one per finished model in the account, across text-to-3D, image-to-3D, multi-image-to-3D, remesh and retexture, newest first. Each card shows the model's picture with its name or prompt as a caption below.

**Why this priority**: This is the gallery itself.

**Independent Test**: Log in with an account that has models; the grid shows only finished ones, newest first, with pictures and captions.

**Acceptance Scenarios**:

1. **Given** an account with finished and failed/in-progress tasks, **When** the gallery loads, **Then** only finished models appear.
2. **Given** several task types, **When** the gallery loads, **Then** all appear in one list ordered by creation time, newest first.
3. **Given** a long caption, **When** a card is drawn, **Then** it is shortened to one line.
4. **Given** the gallery, **When** the owner presses Refresh, **Then** the list is fetched again.
5. **Given** an account with no finished models, **Then** an empty-state message is shown.

---

### User Story 3 - Show a model in Vitrine (Priority: P1)

Clicking a card opens a context menu with "Show in Vitrine". Choosing it downloads the model and opens it in the main window like a locally opened model: it can be viewed, edited, saved and exported with all the usual options.

**Why this priority**: The purpose of the whole feature.

**Independent Test**: Click a card, choose "Show in Vitrine"; the model appears in the viewport, and Save As writes it to a chosen location.

**Acceptance Scenarios**:

1. **Given** a card, **When** the owner clicks it, **Then** a context menu with "Show in Vitrine" appears.
2. **Given** the menu, **When** "Show in Vitrine" is chosen, **Then** progress is shown, then the model is displayed in the main window.
3. **Given** a downloaded model is open, **When** the owner chooses Save, **Then** the Save As dialog opens; the downloaded copy is never silently overwritten.
4. **Given** a downloaded model was opened, **Then** it does not appear in the Recent files list.
5. **Given** another open or export is running, **When** "Show in Vitrine" is chosen, **Then** the owner is told to wait; nothing is lost.

### Edge Cases

- No internet, Meshy unreachable, or the key later revoked: a plain-language message with the form or a Retry offered; the app never crashes or hangs.
- A model has no downloadable GLB or its link has expired: the card's action reports this clearly; Refresh obtains fresh links.
- Very large libraries: only the first page loads at once; more pages load on scroll and pictures load only as cards become visible.
- A card has no picture: a neutral placeholder is shown.
- The panel is closed while loading: loading finishes quietly; reopening shows the current state.
- A crash or force-quit may leave downloads behind; they are removed at the next launch.
- The key must never appear in logs, the repository, or the UI after entry (masked field).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The ribbon MUST have an "Online Services" group with a button showing the Meshy logo that toggles the gallery panel.
- **FR-002**: The panel MUST float over the viewport, anchored directly under the ribbon, without displacing other panels.
- **FR-003**: When not logged in, the panel MUST show a masked API-key field, a Log in button, an "Open Meshy dashboard" button, and error text on failure.
- **FR-004**: The key MUST be verified against Meshy before being kept, and MUST be stored only in the macOS Keychain.
- **FR-005**: On later launches, a stored key MUST log in automatically when the panel opens.
- **FR-006**: Logged in, the panel MUST list all finished models from text-to-3D, image-to-3D, multi-image-to-3D, remesh and retexture, newest first.
- **FR-007**: Each card MUST be square, show the model picture, and show its name or prompt as a single-line caption below.
- **FR-008**: The panel MUST offer Refresh and Log out; Log out MUST delete the stored key.
- **FR-009**: Clicking a card MUST open a context menu with "Show in Vitrine".
- **FR-010**: "Show in Vitrine" MUST download the model and open it through the normal open path, so it behaves like a local file for viewing, Save, Save As and export.
- **FR-011**: Save on a downloaded model MUST go to Save As; downloaded copies MUST NOT be listed in Recent.
- **FR-012**: Network work MUST NOT block the UI; failures MUST show plain-language messages.
- **FR-013**: All colours and sizes MUST come from the design tokens.
- **FR-014**: The library MUST load in pages: the first page appears quickly and further pages load as the owner scrolls to the end.
- **FR-015**: Downloaded model files MUST be deleted when Vitrine quits and on Log out; files left by a crash MUST be removed at the next launch.
- **FR-016**: The ribbon button MUST use a simple monochrome mark in theme colours, not official Meshy artwork.

### Key Entities

- **Meshy account session**: the API key (in Keychain) and logged-in state.
- **Library item**: id, kind (text, image, multi-image, remesh, retexture), name/prompt, picture, model download, creation time.
- **Downloaded model**: a local temporary copy of a library item, treated as read-only source.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: From a fresh install, the owner goes from clicking the Meshy button to seeing their library in under 1 minute, given a key.
- **SC-002**: After the first login, the library is visible within 5 seconds of opening the panel on a normal connection (excluding pictures).
- **SC-003**: A chosen model is on screen within 10 seconds of "Show in Vitrine" for a typical model on a normal connection.
- **SC-004**: 100% of downloaded models can be saved to a user-chosen location, and 0 are written over silently.
- **SC-005**: The key appears nowhere in the repository, logs, or app UI after entry.

## Assumptions

- The owner has a Meshy account and can create an API key on the Meshy dashboard.
- GLB is the download format; Vitrine already imports it.
- Only models generated through the Meshy API are listed (the API does not expose models made on meshy.ai; confirmed 2026-12-03); the empty state says so and links to meshy.ai.
- Only finished models are shown; deleting or generating models is out of scope.
- Meshy download links expire after a few days, so the list is fetched fresh on each Refresh/login.
- A Vitrine-drawn mark identifies the Meshy button; official artwork is not shipped.
- macOS only, as with the rest of Vitrine.
