# Implementation Plan: OBJ export keeps materials and textures

## Structure
- `wit/format.wit` → `vitrine:format@0.2.0`: `record related-file { name, data }`, `record exported { data, related: list<related-file> }`; `export-scene(scene, file-name) -> result<exported, string>`. Nobody used the old `extension` argument.
- `plugins/{stl,gltf,3mf}`: return `Exported { data, related: [] }`.
- `plugins/obj`: material names made MTL-safe and unique; texture file names from `texture.name` (basename) or `<stem>_<n>.<ext>`, unique; OBJ gets `mtllib <stem>.mtl` and `usemtl`; MTL gets `newmtl`, `Kd`, `d`, `map_Kd`; images are the texture bytes as imported.
- `crates/plugin-host`: `export(scene, file_name) -> Result<Exported, String>` (`data`, `related: Vec<(String, Vec<u8>)>`); rejects unsafe related names (`safe_related_name`, unit-tested).
- `apps/vitrine/src/main.rs`: the export job returns `Done::Exported(path, Exported)`; the UI thread lists related files that exist with different content, asks once (`rfd::MessageDialog`, Yes/No), then a write job writes main + related → `Done::Saved` / `Done::Failed`.

## Constitution Check
I: OBJ/MTL text stays in the plug-in; the host only writes named byte blobs. II: one record added, no options. III: round-trip test with texture, name-validation test. Pass.
