# Quickstart: Visible Open Errors

## Automated
```bash
cargo test -p vitrine-plugin-host --test stl     # turned-off message, unknown extension unchanged
cargo test -p vitrine status                     # status bar priority
cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --all --check
```

## By hand (bundle)
1. `scripts/bundle.sh` and `open dist/Vitrine.app`.
2. Collapse the Scene tree panel.
3. Settings › Plug-ins: turn STL off. Open `samples/torus.stl` → status bar shows, in red, "The STL plug-in is turned off — turn it on in Settings › Plug-ins".
4. Turn STL on, open a large STL (≥ 1 M triangles) → status bar shows a spinner and "Opening …" until the model appears, then the model info.
