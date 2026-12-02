# Quickstart: verify STEP import

## Automated
1. `cd plugins && cargo test -p vitrine-plugin-step` — units, tree/names, colours, deviation bound at Coarse/Normal/Fine on every sample, malformed input.
2. From the repo root: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.

## Manual (`scripts/bundle.sh`, `open dist/Vitrine.app`)
1. File › Open `samples/step/bracket.step`: smooth holes and fillets, scale bar shows real size; tree shows the part name.
2. Open `samples/step/assembly.step`: parts nested and coloured.
3. Open `samples/step/bracket-inch.step`: same size as bracket.step.
4. Open `samples/step/truncated.step`: error message, app still usable.
5. With bracket.step open: Save As → STEP "(original)" → `/tmp/b.step`; `cmp samples/step/bracket.step /tmp/b.step` → identical.
6. Save As → STL: sheet appears; switch Coarse ↔ Fine: triangle count and size change; Save; open the STL: triangle count equals the sheet's.
7. Reorient (scene tree), Save As STEP → note says the reorientation isn't included; Save As STL → saved mesh is reoriented.
8. Open an STL and Save As STL: no sheet.
9. Finder: right-click a `.step` → Open With → Vitrine.
10. Quit: `osascript -e 'tell application id "net.martinmajewski.vitrine" to quit'`.
