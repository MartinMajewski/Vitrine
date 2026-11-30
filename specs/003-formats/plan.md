# Implementation Plan: OBJ, 3MF and glTF plug-ins

## Technical Context
Same stack as 002 (wasmtime 51, wit-bindgen 0.63, `wasm32-wasip2`). New plug-in dependencies, all pure Rust and built with default features off:
- OBJ: `tobj` (`load_obj_buf`, triangulate + single index), MTL through `read-related-file`.
- 3MF: `zip` (only `deflate-flate2` + `flate2/rust_backend`, i.e. miniz_oxide; no zstd/bzip2/aes C code) and `quick-xml` (no features).
- glTF: `gltf` without `import` (that feature reads files with `std::fs` and decodes images), with `utils` + `names`; data URIs decoded with `base64`; export JSON through `gltf-json` (re-exported as `gltf::json`) and GLB through `gltf::binary::Glb`.

## Constitution Check
I: all parsing stays in plug-ins. The constitution says plug-ins get no filesystem; `read-related-file` is not a filesystem — the host serves single files from the opened file's folder after checking the name, the plug-in still has no WASI preopens. II: one host function, no options. III: host tests per format plus traversal tests. Pass.

## Contract change (see `contracts/format.wit`)
```wit
world format-plugin {
    import read-related-file: func(name: string) -> option<list<u8>>;
    ...
}
```
Host: `PluginHost::import(bytes, file_name, base_dir: Option<&Path>)`; the store carries the base dir. Checks, in order: name non-empty, relative, no `..`/root/prefix components; join, canonicalize, must start with the canonicalized base dir; must be a file ≤ 512 MiB. Any failure → none. The one app call site passes `path.parent()`.

## Structure
- `wit/format.wit`, `crates/plugin-host/src/lib.rs` — contract + `read_related` host function and its unit tests
- `plugins/obj`, `plugins/3mf`, `plugins/gltf` — one crate each, added to `plugins/Cargo.toml`
- `crates/plugin-host/tests/{obj,threemf,gltf,related}.rs` + `tests/fixtures/obj/`

## Decisions
- Each plug-in carries its own tiny column-major matrix helpers (as STL does); no shared plug-in crate. shortcut: duplicated ~15 lines of math per plug-in, extract a `plugins/common` crate when a fourth copy appears.
- OBJ export is geometry only (`v/vn/vt/f`, world space, one `o` per mesh). shortcut: no MTL export, add when the contract gets multi-file export.
- OBJ and STL assume millimetres. 3MF maps `unit` to metres; export writes millimetres. glTF is metres.
- 3MF meshes that use per-triangle colours (base materials or colour groups that differ per triangle) are un-indexed into per-vertex colours; meshes with one colour get a material instead.
- 3MF components: each object becomes a node; components become child nodes with the component transform (objects referenced twice are duplicated as nodes, mesh data shared).
- glTF Y-up → Z-up with one extra root node rotating +90° about X; export applies the inverse to every root.
- glTF texture bytes come from bufferView, data URI or related file; mime from the image, else by extension.
- glTF export writes factors and textures for every slot (textures embedded as bufferViews).
- UVs use glTF's top-left origin (now stated in the WIT); OBJ flips v both ways.
- 3MF export writes geometry only. shortcut: no colours/materials out, add a colour group when needed.
- glTF import skips non-triangle primitives. shortcut: convert strips/fans when a file needs it.
