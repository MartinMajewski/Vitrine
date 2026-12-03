# Quickstart: validating 029

1. `cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
2. `scripts/bundle.sh`; `open dist/Vitrine.app` (test the bundle, AGENTS rule 10).
3. Ribbon → Online Services → Meshy button: overlay appears under the ribbon; button toggles it.
4. Wrong key → error, form stays. "Open Meshy dashboard" opens the browser.
5. Valid key → grid of square cards, captions, newest first; scroll to the end loads more; Refresh reloads.
6. Click card → menu "Show in Vitrine" → model shows in viewport; Save opens Save As; File > Open Recent has no entry.
7. Quit via `osascript -e 'tell application id "net.martinmajewski.vitrine" to quit'`; temp folder `vitrine-meshy-*` is gone. Relaunch: panel logs in automatically. Log out clears Keychain (`security find-generic-password -s net.martinmajewski.vitrine` finds nothing).
