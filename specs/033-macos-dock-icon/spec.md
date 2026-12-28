# Feature Specification: macOS Dock Icon Fix & Cyberpunk Neon Icon

**Feature Branch**: `033-macos-dock-icon`

**Created**: 2026-12-28

**Status**: Approved

**Input**: User description: "Vitrine still does not show its Icon in the mac's dock after opening. Check if the app package is correctly made." + "Fix via Spec Kit feature using native bundle icon on macOS (`IconData::default()`)." + "Moreover, refactor the icon to follow the current design and style guidelines. It is not cyberpunk-neon-glowing enough." + "Option D scales better, I like it. However, dim down the glow a bit to match SketchaNova."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Native Vitrine Icon in the macOS Dock (Priority: P1)

When a user opens `Vitrine.app` on macOS, the Dock shows Vitrine's own app icon rather than `eframe`'s default egui icon.

**Why this priority**: The Dock icon is the primary visual identity of a running macOS application; overwriting it at launch with the generic egui logo makes Vitrine look unpackaged.

**Independent Test**: Open `dist/Vitrine.app` on macOS, verify the running process keeps its native `.app` bundle icon (`Vitrine.icns`) without `eframe` replacing it via `setApplicationIconImage`, and verify the viewport options unit test confirms `IconData::default()` is supplied on macOS.

**Acceptance Scenarios**:

1. **Given** `Vitrine.app` is built with `scripts/bundle.sh`, **When** the user launches `dist/Vitrine.app`, **Then** macOS displays `Contents/Resources/Vitrine.icns` in the Dock and does not overwrite it with the default egui icon.
2. **Given** the viewport builder is constructed on macOS, **When** `eframe` initializes `AppTitleIconSetter`, **Then** `viewport.icon` is `Some(IconData::default())` so `eframe` skips `setApplicationIconImage`.

---

### User Story 2 - Cyberpunk Neon App Icon (Option D, SketchaNova Glow Parity) (Priority: P1)

Vitrine's app icon follows the MartinMajewski.net corporate design tokens (v1.4.0) and matches the SketchaNova sibling mark's restrained cyberpunk neon glow, scaling cleanly down to 16 px.

**Why this priority**: The user explicitly requested refactoring the icon to Option D ("Pure Neon Emblem") with dimmed-down glow matching SketchaNova.

**Independent Test**: Render `packaging/macos/icon.svg` through `scripts/make-icon.sh` into `packaging/macos/Vitrine.icns` and `packaging/macos/icon-1024.png`; inspect the rasterized output to confirm the neon glow is preserved (not stripped by CoreSVG) and matches SketchaNova's glow intensity.

**Acceptance Scenarios**:

1. **Given** `packaging/macos/icon.svg` defines Option D with a single SketchaNova-matched `<feGaussianBlur>` layer, **When** `scripts/make-icon.sh` runs, **Then** `packaging/macos/Vitrine.icns` and `packaging/macos/icon-1024.png` preserve the soft neon bloom around the ice-blue arm (`#9fe0ff`), red arm (`#ff2a2a`), and 4-point Nova apex spark (`#f2fbff`).
2. **Given** the generated `Vitrine.icns`, **When** unpacked with `iconutil`, **Then** all 10 standard macOS iconset PNGs (`16x16` through `512x512@2x`) exist with transparent corners and 10% tile margins (`824x824` inside `1024x1024`).

### Edge Cases

- Running `scripts/make-icon.sh` on macOS where `NSImage` (CoreSVG) ignores `<feGaussianBlur>`: the script MUST use a macOS-native renderer (`WKWebView`) that evaluates SVG filters so the glow is never silently dropped.
- Non-macOS targets (Linux/Windows): the macOS `IconData::default()` viewport icon setting is gated with `#[cfg(target_os = "macos")]` so non-macOS builds remain unaffected.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: On macOS (`#[cfg(target_os = "macos")]`), Vitrine's root `egui::ViewportBuilder` MUST set `.with_icon(egui::IconData::default())` so `eframe 0.37` does not overwrite the `.app` bundle's Dock icon with the default egui logo.
- **FR-002**: `packaging/macos/icon.svg` MUST implement the approved Option D ("Pure Neon Emblem") design: a `1024x1024` canvas with a `824x824` (`rx="185"`) dark glass tile (`#0b0e13`), `#c7eeff66` border, rounded ice-blue (`#9fe0ff`) left V arm, rounded brand-red (`#ff2a2a`) right V arm, and a 4-point Nova apex spark (`#f2fbff`), with a dimmed single-layer `<feGaussianBlur>` glow calibrated to match SketchaNova's approved mark.
- **FR-003**: `scripts/make-icon.sh` MUST rasterize `packaging/macos/icon.svg` with full SVG filter support (using built-in macOS `WebKit.WKWebView`, no third-party dependencies) to produce `packaging/macos/Vitrine.icns` and `packaging/macos/icon-1024.png`.
- **FR-004**: Automated unit tests MUST verify that Vitrine's macOS viewport configuration sets an empty `IconData::default()` so `eframe` preserves the native bundle icon.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all pass.
- **SC-002**: `scripts/make-icon.sh` succeeds cleanly and produces `packaging/macos/icon-1024.png` and `packaging/macos/Vitrine.icns` with visible, SketchaNova-matched neon glow around both arms and the apex spark.
- **SC-003**: `scripts/bundle.sh` produces a valid, strictly verified `dist/Vitrine.app` that displays the new neon Vitrine icon in the macOS Dock after opening.

## Assumptions

- `eframe 0.37.0` continues to treat `IconData::default()` as "do not call `setApplicationIconImage`" (verified in `eframe-0.37.0/src/native/app_icon.rs`).
- Built-in macOS `WebKit` (`WKWebView`) and `iconutil` are available on the developer's macOS build machine.
