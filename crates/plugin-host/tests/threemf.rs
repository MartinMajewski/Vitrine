use glam::Vec3;
use vitrine_plugin_host::PluginHost;

fn host() -> PluginHost {
    PluginHost::with_builtins().expect("built-in plug-ins compile")
}

const CUBE_CM: &[u8] = include_bytes!("fixtures/cube-cm.3mf");

#[test]
fn imports_units_components_and_colours() {
    let scene = host().import(CUBE_CM, "cube-cm.3mf", None).unwrap();
    assert_eq!(scene.unit_meters, 0.01);
    assert_eq!(scene.triangle_count(), 24);
    // Component +2 cm in x inside an item lifted +1 cm, plus a plain cube at the origin.
    assert_eq!(
        scene.bounds(),
        Some((Vec3::ZERO, Vec3::new(30.0, 10.0, 20.0)))
    );
    let coloured = scene.meshes.iter().find(|m| m.name == "coloured").unwrap();
    assert_eq!(
        coloured.colors.len(),
        12 * 3 * 4,
        "un-indexed, one RGBA per corner"
    );
    assert_eq!(&coloured.colors[..4], &[0.0, 1.0, 0.0, 1.0]);
    assert_eq!(&coloured.colors[12..16], &[0.0, 0.0, 1.0, 1.0]);
    let red = scene.meshes.iter().find(|m| m.name == "red").unwrap();
    assert!(red.colors.is_empty());
    assert_eq!(
        scene.materials[red.material.unwrap() as usize].base_color,
        [1.0, 0.0, 0.0, 1.0]
    );
}

#[test]
fn round_trips_in_millimetres() {
    let h = host();
    let scene = h.import(CUBE_CM, "cube-cm.3mf", None).unwrap();
    let out = h.export(&scene, "out.3mf").unwrap().data;
    let again = h.import(&out, "again.3mf", None).unwrap();
    assert_eq!(again.unit_meters, 0.001);
    assert_eq!(again.triangle_count(), 24);
    let ((a, b), (c, d)) = (scene.bounds().unwrap(), again.bounds().unwrap());
    assert!(a.abs_diff_eq(c, 1e-3) && b.abs_diff_eq(d, 1e-3));
}

#[test]
fn malformed_input_is_an_error_not_a_crash() {
    let h = host();
    assert!(h.import(b"PK\x03\x04 not really", "x.3mf", None).is_err());
    assert!(
        h.import(&CUBE_CM[..CUBE_CM.len() / 2], "x.3mf", None)
            .is_err()
    );
    assert!(h.import(CUBE_CM, "ok.3mf", None).is_ok());
}
