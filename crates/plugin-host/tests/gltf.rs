use glam::Vec3;
use std::path::Path;
use vitrine_plugin_host::PluginHost;

fn host() -> PluginHost {
    PluginHost::with_builtins().expect("built-in plug-ins compile")
}

fn dir() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/gltf"))
}

#[test]
fn data_uri_gltf_is_turned_z_up() {
    let bytes = std::fs::read(dir().join("tri.gltf")).unwrap();
    let scene = host().import(&bytes, "tri.gltf", None).unwrap();
    assert_eq!(scene.unit_meters, 1.0);
    assert_eq!(scene.triangle_count(), 1);
    // glTF +Y (1 m) is Vitrine +Z (1000 mm).
    let (lo, hi) = scene.bounds().unwrap();
    assert!(lo.abs_diff_eq(Vec3::ZERO, 1e-3));
    assert!(hi.abs_diff_eq(Vec3::new(1000.0, 0.0, 1000.0), 1e-3), "{hi}");
    let m = &scene.materials[0];
    assert_eq!(m.base_color, [0.25, 0.5, 0.75, 1.0]);
    assert_eq!((m.metallic, m.roughness), (0.1, 0.2));
    let t = &scene.textures[m.base_color_texture.unwrap() as usize];
    assert_eq!(t.mime_type, "image/png");
    assert!(t.data.starts_with(b"\x89PNG"));
}

#[test]
fn external_buffer_is_read_from_the_folder() {
    let h = host();
    let bytes = std::fs::read(dir().join("tri-external.gltf")).unwrap();
    assert_eq!(
        h.import(&bytes, "tri-external.gltf", Some(dir()))
            .unwrap()
            .triangle_count(),
        1
    );
    assert!(h.import(&bytes, "tri-external.gltf", None).is_err());
}

#[test]
fn glb_round_trip() {
    let h = host();
    let bytes = std::fs::read(dir().join("tri.gltf")).unwrap();
    let scene = h.import(&bytes, "tri.gltf", None).unwrap();
    let glb = h.export(&scene, "out.glb").unwrap().data;
    assert_eq!(&glb[..4], b"glTF");
    let again = h.import(&glb, "again.glb", None).unwrap();
    assert_eq!(again.triangle_count(), 1);
    let ((a, b), (c, d)) = (scene.bounds().unwrap(), again.bounds().unwrap());
    assert!(a.abs_diff_eq(c, 1e-3) && b.abs_diff_eq(d, 1e-3));
    assert_eq!(again.materials, scene.materials);
    assert_eq!(again.textures[0].data, scene.textures[0].data);

    // A millimetre STL comes back the same size.
    let stl = h
        .import(include_bytes!("fixtures/cube-ascii.stl"), "c.stl", None)
        .unwrap();
    let back = h
        .import(&h.export(&stl, "out.glb").unwrap().data, "c.glb", None)
        .unwrap();
    assert_eq!(back.triangle_count(), 12);
    let ((a, b), (c, d)) = (stl.bounds().unwrap(), back.bounds().unwrap());
    assert!(a.abs_diff_eq(c, 1e-3) && b.abs_diff_eq(d, 1e-3));
}

#[test]
fn malformed_input_is_an_error_not_a_crash() {
    let h = host();
    assert!(h.import(b"{", "x.gltf", None).is_err());
    assert!(
        h.import(b"glTF\x02\0\0\0\xff\xff\xff\xff", "x.glb", None)
            .is_err()
    );
    let bytes = std::fs::read(dir().join("tri.gltf")).unwrap();
    assert!(h.import(&bytes, "ok.gltf", None).is_ok());
}
