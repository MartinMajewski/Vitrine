# Tasks: 3D mouse (3Dconnexion)
- [x] T001 Vendor SolidCraft's HID descriptor parser as `crates/space-mouse` with its tests; `NOTICE` (FR-001)
- [x] T002 Background hidapi reader, shared open, retry, channel to the UI (FR-001, FR-005)
- [x] T003 Dead zone and per-mode mapping as pure functions + tests (FR-002, FR-003)
- [x] T004 Wire into `Navigation::update`: modes, buttons, jump, repaint (US1–US3, FR-004)
- [x] T005 fmt, clippy, test, bundle, launch without a device (SC-001, SC-002)

## Fix after first hardware test (SpaceMouse Wireless BT, 3DxWare running)
- [x] T-fix Direct HID open failed with "exclusive access and device already open": 3DxWare holds the device. Vendored SolidCraft's `threedx-client` (3DxWare client API, loaded with dlopen) as `crates/threedx-client`; the reader registers with the driver first and falls back to HID only without it. Unregisters on quit. Probe: registration OK, `DeviceAdded` received.
- [x] T-fix2 In the signed bundle the framework still failed to load (NotInstalled): the hardened runtime's library validation refuses 3Dconnexion-signed code. Added `com.apple.security.cs.disable-library-validation` (as SolidCraft does). Verified with a temporary event log: driver connects, axes and buttons stream while the cap moves.

## Extension: axis settings (User Story 4)
- [x] T020 Settings model, curves, units + tests (FR-010..013)
- [x] T021 Camera slide/dolly + tests
- [x] T022 Physics walker speed from m/s + test (FR-014)
- [x] T023 Cap mapping uses settings
- [x] T024 Settings window (table, live bars, curve graph), ⌘, and gear
- [x] T025 Persistence (FR-015); bundle, check in the app
- Checked in the app: Settings opens with ⌘, and the mode-pill button; live bars follow the real cap; settings survive a relaunch. The gear glyph is missing from the font, so the button reads "Settings".

## Extension: axis actions (User Story 5)
- [x] T030 Action per axis, natural axis directions, per-frame motion + tests (FR-016, FR-017)
- [x] T031 Orbit, turntable and game use the motion
- [x] T032 Action dropdown in the Settings table; new storage key (FR-018)
- [x] T033 Bundle, check in the app
- Checked in the app: Action column and new defaults shown; switching an action and its speed reset left to the owner (he was using the app at the same time).
