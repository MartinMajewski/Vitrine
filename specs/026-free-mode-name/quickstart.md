# Quickstart: verify "Free" mode name

## Prerequisites
Worktree `.worktrees/026-free-mode-name` built.

## Checks
1. `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` — all pass.
2. `grep -rnE '"[^"]*\bOrbit\b' apps crates --include='*.rs'` — no user-visible "Orbit" label remains (only `Mode::Orbit` identifiers).
3. `scripts/bundle.sh` then `open dist/Vitrine.app`:
   - The mode pill at the top of the scene reads **Free · Turntable · Game**; hovering "Free" shows "Key 1".
   - The menu bar's mode items list **Free** first.
   - Settings → shortcut list reads "1 2 3 — Free, Turntable, Game".
   - Press 2, then 1: the pill goes back to Free and dragging orbits the model as before. Tab cycles Free → Turntable → Game → Free.
4. Quit with `osascript -e 'tell application id "net.martinmajewski.vitrine" to quit'`.
