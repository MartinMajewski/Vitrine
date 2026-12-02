# Contract: `wit/format.wit` addition

```wit
world format-plugin {
    /// Mesh precision for formats that triangulate exact geometry (STEP):
    /// (max. deviation in millimetres, max. angle in degrees). Plug-ins that
    /// store triangles ignore it.
    import mesh-precision: func() -> tuple<f32, f32>;
    /// A non-fatal problem the user should know about ("12 faces could not be shown").
    import report-warning: func(message: string);
    …unchanged…
}
```

- Package stays `vitrine:format@0.2.0`; the change is additive (existing plug-ins don't import it).
- Host returns the precision passed to `PluginHost::import_with`; `import` (no precision) returns Normal (0.05, 15).
- `report-warning`: host keeps at most 20 messages per call, each cut to 200 characters; `import_with` returns them with the scene.
- Values are clamped by the host to 0.001…10 mm and 1…45°.
- The STEP plug-in: `info()` → id `net.martinmajewski.vitrine.step`, name "STEP", extensions `["step","stp"]`, `can-import: true`, `can-export: false`.
