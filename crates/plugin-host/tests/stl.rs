use vitrine_plugin_host::PluginHost;

fn host() -> PluginHost {
    PluginHost::with_builtins().expect("built-in plug-ins compile")
}

#[test]
fn builtin_stl_is_registered() {
    let h = host();
    let stl = h
        .plugins()
        .iter()
        .find(|p| p.info.extensions.contains(&"stl".to_string()))
        .expect("STL plug-in");
    assert!(stl.info.can_import && stl.info.can_export);
}

#[test]
fn imports_ascii_cube_and_round_trips() {
    let h = host();
    let scene = h
        .import(include_bytes!("fixtures/cube-ascii.stl"), "cube-ascii.stl")
        .unwrap();
    assert_eq!(scene.triangle_count(), 12);
    let (lo, hi) = scene.bounds().unwrap();
    assert!(
        lo.abs_diff_eq(glam::Vec3::ZERO, 1e-4) && hi.abs_diff_eq(glam::Vec3::splat(10.0), 1e-4)
    );

    let binary = h.export(&scene, "stl").unwrap();
    assert_eq!(binary.len(), 84 + 12 * 50, "binary STL layout");
    let again = h.import(&binary, "again.STL").unwrap();
    assert_eq!(again.triangle_count(), 12);
    assert_eq!(again.bounds(), scene.bounds());
}

#[test]
fn malformed_input_is_an_error_not_a_crash() {
    let h = host();
    assert!(
        h.import(
            b"solid broken\n facet normal 0 0 1\n outer loop\n vertex 1 2",
            "x.stl"
        )
        .is_err()
    );
    assert!(h.import(&[0xff; 90], "x.stl").is_err());
    // Host still works afterwards.
    assert!(
        h.import(include_bytes!("fixtures/cube-ascii.stl"), "c.stl")
            .is_ok()
    );
}

#[test]
fn unknown_extension() {
    let e = host().import(b"", "model.xyz").unwrap_err();
    assert_eq!(e, "No plug-in opens .xyz files");
}
