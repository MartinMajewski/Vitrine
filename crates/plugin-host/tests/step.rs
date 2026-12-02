//! STEP plug-in through the host (028): precision reaches the plug-in, import only, errors.

use vitrine_plugin_host::{PluginHost, Precision};

const BRACKET: &[u8] = include_bytes!("fixtures/bracket.step");

fn host() -> PluginHost {
    PluginHost::with_builtins().unwrap()
}

fn triangles(s: &vitrine_scene::Scene) -> usize {
    s.meshes.iter().map(|m| m.indices.len() / 3).sum()
}

#[test]
fn precision_reaches_the_plugin() {
    let h = host();
    let (coarse, w1) = h
        .import_with(BRACKET, "bracket.step", None, Precision::COARSE)
        .unwrap();
    let (fine, w2) = h
        .import_with(BRACKET, "bracket.stp", None, Precision::FINE)
        .unwrap();
    assert!(w1.is_empty() && w2.is_empty(), "{w1:?} {w2:?}");
    assert!(triangles(&fine) > 3 * triangles(&coarse));
    // `import` meshes at Normal.
    let normal = h.import(BRACKET, "BRACKET.STEP", None).unwrap();
    assert!(triangles(&coarse) < triangles(&normal) && triangles(&normal) < triangles(&fine));
    assert_eq!(normal.unit_meters, 0.001);
}

#[test]
fn step_is_import_only() {
    let h = host();
    let p = h
        .plugins()
        .iter()
        .find(|p| p.info.id == "net.martinmajewski.vitrine.step")
        .unwrap();
    assert!(p.info.can_import && !p.info.can_export);
    assert_eq!(p.info.extensions, ["step", "stp"]);
    let scene = h.import(BRACKET, "bracket.step", None).unwrap();
    assert!(h.export(&scene, "copy.step").is_err());
}

#[test]
fn broken_step_files_are_errors() {
    let h = host();
    assert!(
        h.import(&BRACKET[..BRACKET.len() / 2], "half.step", None)
            .is_err()
    );
    assert!(h.import(b"not a step file at all", "x.step", None).is_err());
}

#[test]
fn precision_is_clamped() {
    let p = Precision {
        max_deviation_mm: 0.0,
        max_angle_deg: 90.0,
    }
    .clamped();
    assert_eq!((p.max_deviation_mm, p.max_angle_deg), (0.001, 45.0));
    let p = Precision {
        max_deviation_mm: f32::NAN,
        max_angle_deg: 0.5,
    }
    .clamped();
    assert_eq!((p.max_deviation_mm, p.max_angle_deg), (0.05, 1.0));
}
