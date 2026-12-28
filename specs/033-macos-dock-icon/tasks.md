# Tasks: macOS Dock Icon Fix & Cyberpunk Neon Icon

**Input**: Design documents from `/specs/033-macos-dock-icon/`
**Prerequisites**: plan.md (required), spec.md (required)

## Phase 1: User Story 1 — Native Vitrine Icon in the macOS Dock (P1)

- [ ] T001 [US1] Add `viewport_builder()` helper in `apps/vitrine/src/main.rs` that sets `.with_icon(egui::IconData::default())` under `#[cfg(target_os = "macos")]` and use it in `main()`.
- [ ] T002 [US1] Add a unit test in `apps/vitrine/src/main.rs` verifying that `viewport_builder()` sets `icon` to `Some(IconData::default())` on macOS.

## Phase 2: User Story 2 — Cyberpunk Neon App Icon (Option D, SketchaNova Glow Parity) (P1)

- [ ] T003 [US2] Update `packaging/macos/icon.svg` to Option D ("Pure Neon Emblem") with dimmed single-layer glow calibrated to SketchaNova.
- [ ] T004 [US2] Update `scripts/make-icon.sh` to rasterize `packaging/macos/icon.svg` via macOS `WebKit.WKWebView` so `<feGaussianBlur>` is preserved across all 10 iconset PNGs.
- [ ] T005 [US2] Run `scripts/make-icon.sh` to regenerate `packaging/macos/Vitrine.icns` and `packaging/macos/icon-1024.png` and visually verify the rendered PNG.

## Phase 3: Verification & Packaging

- [ ] T006 Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- [ ] T007 Build `dist/Vitrine.app` via `scripts/bundle.sh`, launch `open dist/Vitrine.app`, verify runtime Dock icon and clean quit via `osascript`, and present the bundle path to the owner for approval.
