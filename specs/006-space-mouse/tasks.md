# Tasks: 3D mouse (3Dconnexion)
- [x] T001 Vendor SolidCraft's HID descriptor parser as `crates/space-mouse` with its tests; `NOTICE` (FR-001)
- [x] T002 Background hidapi reader, shared open, retry, channel to the UI (FR-001, FR-005)
- [x] T003 Dead zone and per-mode mapping as pure functions + tests (FR-002, FR-003)
- [x] T004 Wire into `Navigation::update`: modes, buttons, jump, repaint (US1–US3, FR-004)
- [x] T005 fmt, clippy, test, bundle, launch without a device (SC-001, SC-002)

## Fix after first hardware test (SpaceMouse Wireless BT, 3DxWare running)
- [x] T-fix Direct HID open failed with "exclusive access and device already open": 3DxWare holds the device. Vendored SolidCraft's `threedx-client` (3DxWare client API, loaded with dlopen) as `crates/threedx-client`; the reader registers with the driver first and falls back to HID only without it. Unregisters on quit. Probe: registration OK, `DeviceAdded` received.
