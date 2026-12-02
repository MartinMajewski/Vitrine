# AGENTS.md — Vitrine

Vitrine is a native macOS 3D model viewer in Rust (egui/eframe 0.37 + wgpu 30). Read `.specify/memory/constitution.md` first; it wins over this file.

## Layout
- `apps/vitrine` — the app (window, panels, input routing)
- `crates/` — `scene` (neutral model), `render` (wgpu), `plugin-host` (wasmtime), `physics`, `space-mouse`, `threedx-client`, `theme`; gamepad and 3D mouse input live in `apps/vitrine/src/navigation*` and `gamepad.rs`
- `plugins/` — format plug-ins, each a `wasm32-wasip2` component
- `wit/format.wit` — the plug-in contract
- `specs/NNN-*/` — Spec Kit artefacts per feature
- `samples/` — test models to open by hand (see its README)
- `assets/design-tokens.json` — copy of the corporate design tokens (see Constitution V)
- `scripts/bundle.sh` — builds `dist/Vitrine.app`

## Commands
```bash
cargo run -p vitrine                      # run the app
cargo test --workspace                    # tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
scripts/bundle.sh [--dmg]                 # release build + .app (and .dmg) in dist/
scripts/make-icon.sh                      # packaging/macos/icon.svg → Vitrine.icns
```

## Rules for agents
1. Work feature by feature with Spec Kit (`/speckit-specify` … `/speckit-implement`); commit after every step. Never commit to `main` half-done code that fails tests.
2. Parallel features: `git worktree add .worktrees/NNN-name -b NNN-name`; one writer per set of files; merge with `--no-ff`.
3. After each feature set: build `dist/Vitrine.app`, give the owner the path and what to try, then **wait for approval**.
4. UI/UX decisions: generate ideas first, then show 2–4 options as inline visual previews in one message; build the one the owner picks.
5. Never parse a file format in the core; add or change a plug-in instead.
6. Colours and sizes come from design tokens via `crates/theme`; no literal colours in UI code.
7. No secrets in git. Meshy key → Keychain. Signing identity → `VITRINE_SIGN_ID` env.
8. Reused SolidCraft code (Apache-2.0/MIT) keeps its licence header and is listed in `NOTICE`.
9. Commit messages: `<type>(NNN): summary` with types `spec|plan|tasks|feat|fix|docs|chore`.
10. The app bundle needs `com.apple.security.cs.allow-unsigned-executable-memory` (wasmtime compiles plug-ins at run time); without it macOS kills the signed app. Always test the bundle with `open dist/Vitrine.app`, not just `target/release/vitrine`.
11. Quit the app with `osascript -e 'tell application id "net.martinmajewski.vitrine" to quit'`; killing it makes macOS ask to "reopen windows" on the next launch.
12. Every test model you make or use by hand goes into `samples/` with a line in `samples/README.md`, so the owner can open it later.
13. 3D mouse: with 3DxWare installed the device is only reachable through the driver client (`crates/threedx-client`); a direct HID open fails with "exclusive access". Never remove `navigation::shutdown_space_mouse()` from `on_exit`. The bundle needs `com.apple.security.cs.disable-library-validation` to dlopen 3Dconnexion's framework; without it the driver client silently reports NotInstalled.
14. Several builds share the bundle id: quit a specific one with `osascript -e 'tell application "/abs/path/dist/Vitrine.app" to quit'`, and check `pgrep -l vitrine` shows one process before testing Finder opening.
15. Distribution: `VITRINE_SIGN_ID="Developer ID Application: …" VITRINE_NOTARY_PROFILE=<profile> scripts/bundle.sh --dmg` signs, notarizes and staples; without them the build is ad-hoc.
16. Run the real Spec Kit skills for every feature (/speckit-specify → /speckit-clarify → /speckit-plan → /speckit-tasks → /speckit-analyze → /speckit-implement); never hand-write spec/plan/tasks. Small change requests are features too.
17. Every question to the owner (clarify questions, choices, "what next") goes through the interactive question dialog (AskUserQuestion), with the recommended option first; UI options use its preview field for the rule-4 visual previews.
