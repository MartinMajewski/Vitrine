# Implementation Plan: Plug-in host and STL

## Technical Context
wasmtime 51 (component model) + wasmtime-wasi (empty context: no preopens, env, args or sockets); plug-ins built for `wasm32-wasip2` with wit-bindgen 0.63; stl_io 0.11 inside the STL plug-in; rfd for dialogs.

## Constitution Check
I: the host sees only `scene` records. II: one plug-in, flat-normal shading, no plug-in manager UI (that is 010). III: host tests cover import, round-trip and malformed input. Pass.

## Structure
- `wit/format.wit` — contract (see `contracts/format.wit`)
- `crates/scene` — neutral scene model (plain Rust structs mirroring the WIT records), bounds, world-space flattening
- `crates/plugin-host` — engine, embedded built-ins, `PluginHost::{plugins, import, export}`; `build.rs` compiles `plugins/` (a separate Cargo workspace) for wasm32-wasip2 and embeds the `.wasm`
- `plugins/stl` — STL import (ASCII/binary) and binary export
- `crates/render/src/mesh.rs` — GPU meshes in world space, flat-normal headlight shader, depth 32F
- `apps/vitrine` — Open/Export buttons and shortcuts, drag-and-drop, background load thread, error display, frame camera

## Decisions
- Plug-ins embedded with `include_bytes!` and compiled once at startup; user-imported plug-ins (010) load from a folder through the same `PluginHost`.
- Meshes are uploaded pre-transformed to world space. shortcut: re-upload on transform change; switch to per-node model matrices when physics moves models (005).
- Flat normals from screen-space derivatives; vertex normals arrive with materials (008).
