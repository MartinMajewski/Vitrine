use glam::Vec3;
use std::path::Path;
use vitrine_plugin_host::PluginHost;

fn host() -> PluginHost {
    PluginHost::with_builtins().expect("built-in plug-ins compile")
}

fn dir() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/obj"))
}

#[test]
fn imports_obj_with_mtl_and_texture_beside_it() {
    let h = host();
    let bytes = std::fs::read(dir().join("cube.obj")).unwrap();
    let scene = h.import(&bytes, "cube.obj", Some(dir())).unwrap();
    assert_eq!(scene.triangle_count(), 12);
    assert_eq!(scene.unit_meters, 0.001);
    assert_eq!(scene.bounds(), Some((Vec3::ZERO, Vec3::splat(10.0))));
    let mat = &scene.materials[0];
    assert_eq!(mat.base_color, [0.5, 0.25, 0.125, 1.0]);
    let tex = &scene.textures[mat.base_color_texture.unwrap() as usize];
    assert_eq!(tex.mime_type, "image/png");
    assert_eq!(tex.data, std::fs::read(dir().join("tex.png")).unwrap());
    assert_eq!(scene.meshes[0].material, Some(0));
    assert!(!scene.meshes[0].uvs.is_empty());
}

#[test]
fn without_a_folder_the_mtl_is_skipped() {
    let bytes = std::fs::read(dir().join("cube.obj")).unwrap();
    let scene = host().import(&bytes, "cube.obj", None).unwrap();
    assert_eq!(scene.triangle_count(), 12);
    assert!(scene.materials.is_empty() && scene.textures.is_empty());
}

#[test]
fn round_trips() {
    let h = host();
    let bytes = std::fs::read(dir().join("cube.obj")).unwrap();
    let scene = h.import(&bytes, "cube.obj", Some(dir())).unwrap();
    let out = h.export(&scene, "out.obj").unwrap().data;
    let again = h.import(&out, "again.obj", None).unwrap();
    assert_eq!(again.triangle_count(), 12);
    assert_eq!(again.bounds(), scene.bounds());
    assert_eq!(again.meshes[0].uvs, scene.meshes[0].uvs);
}

#[test]
fn export_writes_mtl_and_texture_beside_the_obj() {
    let h = host();
    let bytes = std::fs::read(dir().join("cube.obj")).unwrap();
    let scene = h.import(&bytes, "cube.obj", Some(dir())).unwrap();
    let out = h.export(&scene, "my kart.obj").unwrap();
    let names: Vec<&str> = out.related.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["my_kart.mtl", "tex.png"]);

    let folder = std::env::temp_dir().join(format!("vitrine-obj-export-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for (name, data) in &out.related {
        std::fs::write(folder.join(name), data).unwrap();
    }
    let again = h.import(&out.data, "my kart.obj", Some(&folder)).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(again.materials[0].base_color, scene.materials[0].base_color);
    let tex = |s: &vitrine_scene::Scene| {
        s.textures[s.materials[0].base_color_texture.unwrap() as usize]
            .data
            .clone()
    };
    assert_eq!(tex(&again), tex(&scene));
    assert_eq!(again.meshes[0].material, Some(0));
    assert_eq!(again.meshes[0].uvs, scene.meshes[0].uvs);
}

#[test]
fn malformed_input_is_an_error_not_a_crash() {
    let h = host();
    assert!(h.import(b"v 0 0 0\nf 1 2 3\n", "x.obj", None).is_err());
    assert!(h.import(&[0xff; 64], "x.obj", None).is_err());
    assert!(
        h.import(b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n", "ok.obj", None)
            .is_ok()
    );
}
