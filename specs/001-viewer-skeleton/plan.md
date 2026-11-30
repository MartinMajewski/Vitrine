# Implementation Plan: Viewer skeleton

## Technical Context
Rust 2024, eframe 0.37 (wgpu backend, re-exported `eframe::wgpu` to avoid version skew), glam, serde_json.

## Constitution Check
I format-agnostic (no formats yet) · II smallest: three crates only · III tests for camera math and token parsing · V colours from tokens. Pass.

## Structure
- `Cargo.toml` — workspace
- `crates/theme` — parse design tokens (hex 6/8 digit) → `egui::Visuals`, fonts (Arial from the system, fallback egui default)
- `crates/render` — `OrbitCamera` (Z-up) and `Viewport`: egui-wgpu paint callback; `prepare` renders the 3D scene into an offscreen colour+depth target (so later shadow/SSAO passes have room), `paint` blits it into the panel rect
- `crates/render/src/grid.wgsl` — full-screen infinite grid: ray–plane z=0, fwidth anti-aliased minor/major lines, axis lines, distance fade
- `apps/vitrine` — eframe app: full-bleed viewport, floating Scene/Look windows, mode pill, fps readout
- `scripts/bundle.sh` — release build → `dist/Vitrine.app` (Info.plist, ad-hoc `codesign -s -`)
