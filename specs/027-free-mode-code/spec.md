# Feature Specification: Name the Free mode "Free" in code too

**Feature Branch**: `027-free-mode-code`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "Change Mode::Orbit to Mode::Free, too." — follow-up to 026: the internal name of the first navigation mode becomes Free so code and UI use the same name. Behaviour, labels, shortcuts and settings unchanged.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - One name for the mode everywhere (Priority: P1)

A developer reading or changing the navigation code finds the first mode called "Free", the same word the owner sees in the app, so there is no Orbit/Free translation to keep in mind.

**Why this priority**: It is the whole request.

**Independent Test**: Search the source for the old mode name; none is found. Run the app; every mode works exactly as before.

**Acceptance Scenarios**:

1. **Given** the source code, **When** a developer searches for the old mode identifier, **Then** there are no matches; the mode is named Free.
2. **Given** the source code, **When** a developer reads the comments that describe the mode's behaviour, **Then** they call it Free mode.
3. **Given** the rebuilt app, **When** the owner switches modes with the pill, the View menu, keys 1/2/3 and Tab, and drags in Free mode, **Then** everything behaves as in build 190.

### Edge Cases

- The general camera word "orbit" (turning the camera around a target, the orbit camera, the orbit target) is a different thing from the mode name and stays.
- The View menu's internal item ids follow the mode name; they are not saved anywhere, so nothing breaks when they change.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The first navigation mode MUST be named Free in code.
- **FR-002**: Comments that refer to the mode by name MUST call it Free.
- **FR-003**: The camera's orbit behaviour and anything named after it (orbit camera, orbit target, orbit drag) MUST keep its name.
- **FR-004**: Behaviour, visible labels, shortcuts, menu actions and saved settings MUST stay as in build 190.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 0 occurrences of the old mode name remain in the source.
- **SC-002**: 100% of existing automated checks pass unchanged in what they expect.
- **SC-003**: The owner sees no difference in the app compared with build 190.

## Assumptions

- Spec documents of earlier features (005, 021, 026 …) are history and keep the name they used at the time.
- `HANDOFF.md` is updated where it describes current behaviour.
