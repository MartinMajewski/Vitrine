# Implementation Plan: macOS Dock Icon Fix & Cyberpunk Neon Icon

**Branch**: `033-macos-dock-icon` | **Date**: 2026-12-28 | **Spec**: [spec.md](spec.md)

## Summary

1. Prevent `eframe 0.37` from overwriting the macOS Dock icon with the default egui logo by extracting a testable `viewport_builder()` helper in `apps/vitrine/src/main.rs` that sets `.with_icon(egui::IconData::default())` on `#[cfg(target_os = "macos")]`.
2. Replace `packaging/macos/icon.svg` with the owner-approved Option D ("Pure Neon Emblem") with dimmed single-layer neon glow calibrated to match SketchaNova (`stdDeviation` scaled to match SketchaNova's `5 / 93 * 824 ≈ 42`, `opacity="0.72"`, same stroke width as foreground, `#0b0e13` tile, `#c7eeff66` rim).
3. Update `scripts/make-icon.sh` to rasterize `packaging/macos/icon.svg` via macOS built-in `WebKit.WKWebView` (since `NSImage` / CoreSVG drops `<feGaussianBlur>`) and downsample from the Retina snapshot into all 10 `Vitrine.iconset` PNGs, then run `iconutil` to regenerate `packaging/macos/Vitrine.icns` and `packaging/macos/icon-1024.png`.

## Technical Context

**Language/Version**: Rust edition 2024, Swift (macOS system toolchain) + POSIX shell
**Primary Dependencies**: `eframe 0.37`, `egui`, macOS `AppKit` & `WebKit` (system frameworks)
**Storage**: N/A
**Testing**: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `iconutil` + visual inspection + `open dist/Vitrine.app`
**Target Platform**: macOS 27.2+ (Apple silicon)
**Project Type**: Native desktop application
**Constraints**: Zero new crate or external CLI dependencies; smallest complete change per Constitution II.

## Constitution Check

- **I. Format-Agnostic Core**: Pass (no format parsing changes).
- **II. Smallest Complete Change**: Pass (one helper + test in `main.rs`, updated `icon.svg`, updated `make-icon.sh`).
- **III. Tested Features**: Pass (unit test for `viewport_builder()` icon setting + workspace checks + bundle verification).
- **IV. Spec Kit Workflow**: Pass (`spec(033)` → `plan(033)` → `tasks(033)` → `feat(033)` commits on `.worktrees/033-macos-dock-icon`).
- **V. Corporate Design**: Pass (uses MartinMajewski.net design token colors `#0b0e13`, `#9fe0ff`, `#ff2a2a`, `#f2fbff`, `#c7eeff66`, matching SketchaNova's approved mark).

## Project Structure

```text
apps/vitrine/src/main.rs           # viewport_builder() with #[cfg(target_os = "macos")] .with_icon(IconData::default()) + unit test
packaging/macos/icon.svg           # Option D cyberpunk neon emblem with SketchaNova-matched glow
packaging/macos/icon-1024.png      # Regenerated 1024x1024 PNG master
packaging/macos/Vitrine.icns       # Regenerated macOS .icns bundle icon
scripts/make-icon.sh               # WKWebView SVG-filter-aware rasterizer -> iconutil
specs/033-macos-dock-icon/         # spec.md, plan.md, tasks.md
```

## Complexity Tracking

None.
