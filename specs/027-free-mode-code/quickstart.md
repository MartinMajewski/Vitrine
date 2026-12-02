# Quickstart: verify Mode::Free

1. `grep -rn 'Mode::Orbit\|Orbit,$' apps crates --include='*.rs'` → no matches (SC-001).
2. `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` → all pass (SC-002).
3. `scripts/bundle.sh`, `open dist/Vitrine.app`: pill reads Free · Turntable · Game; View menu Free item switches to Free and shows the check mark; keys 1/2/3 and Tab switch; double-click a part in Free mode still frames and locks it (SC-003).
4. Quit: `osascript -e 'tell application id "net.martinmajewski.vitrine" to quit'`.
