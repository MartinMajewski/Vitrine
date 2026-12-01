# Feature 012: Quick Look — not built (decision, 2026-12-01)

**Status**: Skipped by the owner.

## Why
macOS 27.2 already previews our formats: `com.apple.SceneKitQLPreviewExtension` shows an interactive 3D view for every type conforming to `public.3d-content`, which includes STL (`public.standard-tesselated-geometry-format`), OBJ (`public.geometry-definition-format`), glTF (`org.khronos.gltf`) and GLB (`org.khronos.glb`). Checked with `pluginkit -mAv -p com.apple.quicklook.preview` and `mdls -name kMDItemContentTypeTree`.

Only 3MF has no preview (`com.bambulab.3mf` is plain data, and SceneKit can't read 3MF).

## If it comes back
- Cheapest useful step: a thumbnail/preview extension for 3MF that shows the thumbnail slicers embed in the package (`Metadata/thumbnail.png`).
- Full Vitrine-styled previews need a sandboxed app extension running the WASM plug-ins and wgpu offscreen; SolidCraft's `apps/solidcraft-quicklook` is the reference.
