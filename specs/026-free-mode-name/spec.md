# Feature Specification: Rename Orbit mode to "Free"

**Feature Branch**: `026-free-mode-name`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "Rename Orbit to \"Free\"" — the owner's change request; the visible name of the Orbit navigation mode becomes "Free" everywhere the user sees it (mode switcher, menu bar, keyboard shortcut list in Settings). Only the visible name changes; behaviour, the "1" shortcut, and saved settings stay the same.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See "Free" as the name of the first navigation mode (Priority: P1)

The owner looks at the navigation modes and sees the first one named "Free" instead of "Orbit", next to Turntable and Game, in every place the mode is named.

**Why this priority**: It is the whole change request.

**Independent Test**: Launch the app and read the mode switcher, the menu bar's mode items, and the Settings shortcut list; each shows "Free" and none shows "Orbit".

**Acceptance Scenarios**:

1. **Given** the app is open, **When** the owner looks at the in-scene mode switcher, **Then** the first mode reads "Free" with its "1" shortcut hint.
2. **Given** the app is open, **When** the owner opens the menu bar's mode items, **Then** the first item reads "Free".
3. **Given** the Settings window is open, **When** the owner reads the keyboard shortcut list, **Then** the "1 2 3" line reads "Free, Turntable, Game".
4. **Given** the mode is Free, **When** the owner drags, scrolls, presses 1/2/3/Tab or uses the 3D mouse or gamepad, **Then** everything behaves exactly as Orbit did before.

### Edge Cases

- An existing settings file from an older build opens without error and keeps all its values (the mode name is not stored there).
- The longer or shorter label still fits the mode switcher at the smallest window size.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The first navigation mode MUST be shown as "Free" in the in-scene mode switcher.
- **FR-002**: The first navigation mode MUST be shown as "Free" in the menu bar.
- **FR-003**: The keyboard shortcut list in Settings MUST name the modes "Free, Turntable, Game".
- **FR-004**: No user-visible text MUST still name the mode "Orbit".
- **FR-005**: The mode's behaviour, its "1" shortcut, the Tab cycle order and the start-up mode MUST stay unchanged.
- **FR-006**: Settings saved by earlier builds MUST still load unchanged.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In all 3 places where a navigation mode is named, the first mode reads "Free"; 0 places read "Orbit".
- **SC-002**: All existing navigation tests pass without changes to their expected behaviour.
- **SC-003**: A settings file from the previous build loads with 100% of its values kept.

## Assumptions

- "Orbit" here means the navigation mode's name only; the general word "orbit" for the drag gesture inside the Free mode (e.g. in code or docs explaining how dragging works) is not user-visible text and is out of scope.
- Internal names in code may stay as they are; only what the user sees changes (smallest complete change, Constitution II).
- The 3D-mouse and gamepad settings do not show the mode name, so they need no change.
