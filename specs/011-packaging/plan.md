# Implementation Plan: Packaging

## Structure
- `packaging/macos/icon.svg` → `scripts/make-icon.sh` (Swift + NSImage renders the iconset; `iconutil` makes `Vitrine.icns`, committed).
- `packaging/macos/Info.plist` — icon, document types, imported 3MF type.
- `apps/vitrine/src/open_documents.rs` — vendored from SolidCraft (MIT OR Apache-2.0), trimmed to files; `install()` before `run_native`, `set_ui` in `App::new`, `take()` each frame.
- `scripts/bundle.sh` — icon, `--dmg` (hdiutil), Developer ID signing with timestamp, notarization and stapling when the env vars are set.
