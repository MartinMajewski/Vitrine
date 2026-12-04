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
        .import(
            include_bytes!("fixtures/cube-ascii.stl"),
            "cube-ascii.stl",
            None,
        )
        .unwrap();
    assert_eq!(scene.triangle_count(), 12);
    let (lo, hi) = scene.bounds().unwrap();
    assert!(
        lo.abs_diff_eq(glam::Vec3::ZERO, 1e-4) && hi.abs_diff_eq(glam::Vec3::splat(10.0), 1e-4)
    );

    let binary = h.export(&scene, "out.stl").unwrap().data;
    assert_eq!(binary.len(), 84 + 12 * 50, "binary STL layout");
    let again = h.import(&binary, "again.STL", None).unwrap();
    assert_eq!(again.triangle_count(), 12);
    assert_eq!(again.bounds(), scene.bounds());
}

#[test]
fn malformed_input_is_an_error_not_a_crash() {
    let h = host();
    assert!(
        h.import(
            b"solid broken\n facet normal 0 0 1\n outer loop\n vertex 1 2",
            "x.stl",
            None
        )
        .is_err()
    );
    assert!(h.import(&[0xff; 90], "x.stl", None).is_err());
    // Host still works afterwards.
    assert!(
        h.import(include_bytes!("fixtures/cube-ascii.stl"), "c.stl", None)
            .is_ok()
    );
}

#[test]
fn turned_off_plugin_is_named() {
    let mut h = host();
    h.set_enabled("net.martinmajewski.vitrine.stl", false);
    let e = h
        .import(include_bytes!("fixtures/cube-ascii.stl"), "cube.STL", None)
        .unwrap_err();
    assert_eq!(
        e,
        "The STL plug-in is turned off — turn it on in Settings › Plug-ins"
    );
}

#[test]
fn unknown_extension() {
    let e = host().import(b"", "model.xyz", None).unwrap_err();
    assert_eq!(e, "No plug-in opens .xyz files");
}

/// SC-001. Run with `cargo test --release -p vitrine-plugin-host -- --ignored`.
#[test]
#[ignore = "timing; run in release"]
fn million_triangles_import_under_3s() {
    use vitrine_scene::{Mesh, Node, Scene};
    // A 1000 x 500 quad grid = 1,000,000 triangles.
    let (w, h) = (1001u32, 501u32);
    let positions = (0..h)
        .flat_map(|y| (0..w).flat_map(move |x| [x as f32, y as f32, ((x * y) % 7) as f32]))
        .collect();
    let indices = (0..h - 1)
        .flat_map(|y| {
            (0..w - 1).flat_map(move |x| {
                let i = y * w + x;
                [i, i + 1, i + w, i + 1, i + w + 1, i + w]
            })
        })
        .collect();
    let scene = Scene {
        name: "big".into(),
        unit_meters: 0.001,
        roots: vec![0],
        nodes: vec![Node {
            name: "big".into(),
            transform: glam::Mat4::IDENTITY,
            meshes: vec![0],
            children: vec![],
        }],
        meshes: vec![Mesh {
            positions,
            indices,
            ..Default::default()
        }],
        materials: vec![],
        textures: vec![],
    };
    let h = host();
    let bytes = h.export(&scene, "out.stl").unwrap().data;
    let start = std::time::Instant::now();
    let back = h.import(&bytes, "big.stl", None).unwrap();
    let took = start.elapsed();
    assert_eq!(back.triangle_count(), 1_000_000);
    eprintln!("1M-triangle STL import: {took:?}");
    assert!(took.as_secs_f32() < 3.0, "took {took:?}");
}
