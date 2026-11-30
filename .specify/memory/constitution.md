# Vitrine Constitution

## Core Principles

### I. Format-Agnostic Core
The viewer core never parses a file format. Every importer and exporter is a sandboxed WASM component that implements `wit/format.wit`. Built-in formats (STL, OBJ, 3MF, glTF) are plug-ins too. The core only knows the neutral scene model in `crates/scene`.

### II. Smallest Complete Change
Each feature is the least code that fully meets its spec. No options, abstractions or "for later" code the spec does not ask for. Reuse what exists in the workspace, then std, then an installed dependency. Known limits get a `shortcut: <limit>, <when to upgrade>` comment.

### III. Tested Features (NON-NEGOTIABLE)
Every feature ships with tests for its new logic: plug-in round-trips and malformed-input tests, physics/camera math unit tests, offscreen render checks where a renderer feature changes pixels. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass before a feature is done.

### IV. Spec Kit Workflow, One Commit per Step
Each feature runs specify → clarify → plan → tasks → analyze → implement. Each step ends in a commit (`spec(NNN): …`, `plan(NNN): …`, `tasks(NNN): …`, `feat(NNN): …`). Parallel features use worktrees in `.worktrees/` and merge to `main` when finished.

### V. Corporate Design
UI colours, radii, spacing and typography come from `assets/design-tokens.json`, a copy of `tokens.json` from the corporate design repository (`~/Documents/MartinMajewskiNet/04 Marketing & Web/Branding/CorperateDesignStyleSheet`). Never hard-code a colour in UI code; add a token there first.

## Platform and Security
- macOS 27.2+, Apple silicon first. Rust edition 2024, egui/eframe 0.37, wgpu 30 (the SolidCraft stack).
- Plug-ins get bytes in and return data: no filesystem (except `read-related-file`, limited to the opened file's folder), network, environment or arguments (WASI clocks and random stay available). Memory (2 GiB) and run time (60 s) are limited; every returned scene is validated by the host.
- Secrets (Meshy API key, signing identities) live in the macOS Keychain or environment, never in git.
- Signing: ad-hoc by default; Developer ID + notarization when `VITRINE_SIGN_ID` and a notarytool profile exist.

## Review Gates
- After each feature set, build a local test app (`scripts/bundle.sh` → `dist/Vitrine.app`) and stop for the owner's approval before the next set.
- UI/UX choices are shown to the owner as 2–4 inline visual previews before implementation.

## Governance
This constitution overrides other practice. Amendments are a commit that edits this file and states why. `AGENTS.md` holds day-to-day rules and must not contradict it.

**Version**: 1.0.2 | **Ratified**: 2026-11-30 | **Last Amended**: 2026-11-30
