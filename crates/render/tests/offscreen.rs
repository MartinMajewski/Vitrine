//! Renders a cube on the ground with the real pipelines (validates every shader) and checks
//! that shadows and ambient occlusion darken the image.

use eframe::wgpu;
use glam::{Mat4, Vec3};
use vitrine_render::{
    Colors, Display, Lighting, OrbitCamera, PartStates, Shadows, ViewportCallback,
    ViewportRenderer, decode_textures,
};
use vitrine_scene::{Mesh, Node, Scene};

const SIZE: u32 = 256;

fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
    let desc = wgpu::DeviceDescriptor {
        required_features: adapter.features() & wgpu::Features::POLYGON_MODE_LINE,
        ..Default::default()
    };
    pollster::block_on(adapter.request_device(&desc)).ok()
}

fn cube() -> Scene {
    let (lo, hi) = (Vec3::new(-50., -50., 0.), Vec3::new(50., 50., 100.));
    let positions = (0..8)
        .flat_map(|i| {
            [
                [lo.x, hi.x][i & 1],
                [lo.y, hi.y][(i >> 1) & 1],
                [lo.z, hi.z][i >> 2],
            ]
        })
        .collect();
    let indices = vec![
        0, 2, 1, 1, 2, 3, 4, 5, 6, 5, 7, 6, 0, 1, 4, 1, 5, 4, 2, 6, 3, 3, 6, 7, 0, 4, 2, 2, 4, 6,
        1, 3, 5, 3, 7, 5,
    ];
    Scene {
        name: "cube".into(),
        unit_meters: 0.001,
        roots: vec![0],
        nodes: vec![Node {
            name: "cube".into(),
            transform: Mat4::IDENTITY,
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
    }
}

fn render(device: &wgpu::Device, queue: &wgpu::Queue, lighting: Lighting) -> Vec<u8> {
    render_scene(device, queue, &cube(), lighting, Display::Textured)
}

fn render_scene(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &Scene,
    lighting: Lighting,
    display: Display,
) -> Vec<u8> {
    render_parts(
        device,
        queue,
        scene,
        lighting,
        display,
        PartStates::default(),
    )
}

fn render_parts(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &Scene,
    lighting: Lighting,
    display: Display,
    parts: PartStates,
) -> Vec<u8> {
    let mut cam = OrbitCamera::default();
    cam.frame(Vec3::new(-50., -50., 0.), Vec3::new(50., 50., 100.));
    cam.distance *= 1.6;
    render_from(device, queue, scene, lighting, display, parts, (cam, None))
}

fn render_from(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &Scene,
    lighting: Lighting,
    display: Display,
    parts: PartStates,
    // Some(step): draw the grid visibly with that major spacing.
    (cam, grid): (OrbitCamera, Option<f32>),
) -> Vec<u8> {
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut r = ViewportRenderer::new(device, format);
    let grey = [0.5, 0.5, 0.5, 1.0];
    r.upload(device, queue, scene, &decode_textures(scene), grey);
    let f = ViewportCallback {
        view: cam.view(),
        proj: cam.proj(1.0),
        eye: cam.eye(),
        model: Mat4::IDENTITY,
        colors: Colors {
            bg: [0.02, 0.03, 0.04, 1.0],
            grid_minor: [0.8, 0.9, 1.0, grid.map_or(0.0, |_| 1.0)],
            grid_major: [0.8, 0.9, 1.0, grid.map_or(0.0, |_| 1.0)],
            axis_x: [0.0; 4],
            axis_y: [0.0; 4],
            model: grey,
            ground: [0.3, 0.3, 0.32, 1.0],
            wireframe: [0.0, 1.0, 0.0, 1.0],
            selection: [0.9, 0.0, 0.0, 1.0],
        },
        lighting,
        focus: (Vec3::new(0.0, 0.0, 50.0), 90.0),
        size_px: [SIZE, SIZE],
        display,
        parts,
        grid_step: grid.unwrap_or(100.0),
    };
    let out = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = out.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    r.render(device, queue, &mut encoder, &f);
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: Default::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        r.composite(&mut pass);
    }
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (SIZE * SIZE * 4) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        out.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(SIZE * 4),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let data = buffer
        .slice(..)
        .get_mapped_range()
        .expect("mapped")
        .to_vec();
    if std::env::var_os("VITRINE_SAVE_RENDERS").is_some() {
        let path = std::env::temp_dir().join(format!(
            "vitrine-{:?}-{}.ppm",
            lighting_tag(&f.lighting),
            f.lighting.ao
        ));
        let mut ppm = format!("P6 {SIZE} {SIZE} 255\n").into_bytes();
        ppm.extend(
            data.as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| [p[0], p[1], p[2]]),
        );
        std::fs::write(&path, ppm).unwrap();
        eprintln!("saved {}", path.display());
    }
    data
}

fn lighting_tag(l: &Lighting) -> Shadows {
    l.shadows
}

fn brightness(img: &[u8]) -> u64 {
    img.as_chunks::<4>()
        .0
        .iter()
        .map(|p| p[0] as u64 + p[1] as u64 + p[2] as u64)
        .sum()
}

/// Pixels at least 20 levels darker in `b` than in `a`.
fn darkened(a: &[u8], b: &[u8]) -> usize {
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .filter(|(p, q)| p[1] as i32 - q[1] as i32 >= 20)
        .count()
}

#[test]
fn shadows_and_ao_darken_the_image() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter; skipping");
        return;
    };
    let lit = |shadows, ao| Lighting {
        shadows,
        ao,
        ..Lighting::default()
    };
    let plain = render(&device, &queue, lit(Shadows::Off, false));
    let shadowed = render(&device, &queue, lit(Shadows::Soft, false));
    let occluded = render(&device, &queue, lit(Shadows::Off, true));
    let hard = render(&device, &queue, lit(Shadows::Hard, true));

    assert!(brightness(&plain) > 0, "something is drawn");
    let centre = ((SIZE / 2 * SIZE + SIZE / 2) * 4) as usize;
    assert!(plain[centre] > 20, "the cube is in the middle and lit");
    // The cube covers ~1/6 of the image; its shadow and contact AO a few hundred pixels.
    assert!(
        darkened(&plain, &shadowed) > 300,
        "soft shadow: {}",
        darkened(&plain, &shadowed)
    );
    assert!(
        darkened(&plain, &occluded) > 40, // calibrated for the dimmer Studio preset (fix 007)
        "AO: {}",
        darkened(&plain, &occluded)
    );
    assert!(
        darkened(&occluded, &hard) > 300,
        "hard shadow on top of AO: {}",
        darkened(&occluded, &hard)
    );
    assert_eq!(darkened(&shadowed, &plain), 0, "shadows never brighten");
}

/// A 100 mm square facing up at z = 60 with a red/blue checker texture (2×2 squares of 32 px).
fn checker_quad() -> Scene {
    use vitrine_scene::{AlphaMode, Material, Texture};
    let mut png = Vec::new();
    let img = image::RgbaImage::from_fn(64, 64, |x, y| {
        if (x / 32 + y / 32) % 2 == 0 {
            image::Rgba([255, 0, 0, 255])
        } else {
            image::Rgba([0, 0, 255, 255])
        }
    });
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    Scene {
        name: "quad".into(),
        unit_meters: 0.001,
        roots: vec![0],
        nodes: vec![Node {
            name: "quad".into(),
            transform: Mat4::IDENTITY,
            meshes: vec![0],
            children: vec![],
        }],
        meshes: vec![Mesh {
            positions: vec![
                -50., -50., 60., 50., -50., 60., 50., 50., 60., -50., 50., 60.,
            ],
            normals: vec![0., 0., 1., 0., 0., 1., 0., 0., 1., 0., 0., 1.],
            uvs: vec![0., 1., 1., 1., 1., 0., 0., 0.],
            indices: vec![0, 1, 2, 0, 2, 3],
            material: Some(0),
            ..Default::default()
        }],
        materials: vec![Material {
            name: "checker".into(),
            base_color: [1.0; 4],
            base_color_texture: Some(0),
            metallic: 0.0,
            roughness: 0.8,
            metallic_roughness_texture: None,
            normal_texture: None,
            occlusion_texture: None,
            emissive: [0.0; 3],
            emissive_texture: None,
            alpha_mode: AlphaMode::Opaque,
            alpha_cutoff: 0.5,
            double_sided: true,
        }],
        textures: vec![Texture {
            name: "checker".into(),
            mime_type: "image/png".into(),
            data: png,
        }],
    }
}

fn count(img: &[u8], f: impl Fn(&[u8; 4]) -> bool) -> usize {
    img.as_chunks::<4>().0.iter().filter(|p| f(p)).count()
}

#[test]
fn textures_and_vertex_colour_mode() {
    let Some((device, queue)) = device() else {
        return;
    };
    let flat = Lighting::preset(vitrine_render::Preset::Flat);
    let red = |p: &[u8; 4]| p[0] > 120 && p[2] < 60;
    let blue = |p: &[u8; 4]| p[2] > 120 && p[0] < 60;
    let textured = render_scene(
        &device,
        &queue,
        &checker_quad(),
        flat.clone(),
        Display::Textured,
    );
    assert!(
        count(&textured, red) > 500 && count(&textured, blue) > 500,
        "checker visible: red {} blue {}",
        count(&textured, red),
        count(&textured, blue)
    );
    let plain = render_scene(
        &device,
        &queue,
        &checker_quad(),
        flat,
        Display::VertexColors,
    );
    assert_eq!(
        count(&plain, red) + count(&plain, blue),
        0,
        "no texture in vertex-colour mode"
    );
}

#[test]
fn wireframe_with_and_without_culling() {
    let Some((device, queue)) = device() else {
        return;
    };
    if !device
        .features()
        .contains(wgpu::Features::POLYGON_MODE_LINE)
    {
        return;
    }
    let green = |p: &[u8; 4]| p[1] > 150 && p[0] < 80;
    let all = count(
        &render_scene(
            &device,
            &queue,
            &cube(),
            Lighting::default(),
            Display::Wireframe { cull_back: false },
        ),
        green,
    );
    let front = count(
        &render_scene(
            &device,
            &queue,
            &cube(),
            Lighting::default(),
            Display::Wireframe { cull_back: true },
        ),
        green,
    );
    assert!(front > 50, "front edges drawn: {front}");
    assert!(
        all > front,
        "back edges hidden when culling: {all} vs {front}"
    );
}

#[test]
fn hidden_part_leaves_no_pixels_and_selection_tints() {
    let Some((device, queue)) = device() else {
        return;
    };
    let mut empty = cube();
    empty.nodes[0].meshes.clear();
    let nothing = render_scene(
        &device,
        &queue,
        &empty,
        Lighting::default(),
        Display::Textured,
    );
    let hidden = render_parts(
        &device,
        &queue,
        &cube(),
        Lighting::default(),
        Display::Textured,
        PartStates {
            hidden: [(0, 0)].into(),
            ..Default::default()
        },
    );
    assert!(
        hidden == nothing,
        "a hidden part draws nothing and casts no shadow"
    );

    let plain = render(&device, &queue, Lighting::default());
    let picked = render_parts(
        &device,
        &queue,
        &cube(),
        Lighting::default(),
        Display::Textured,
        PartStates {
            selected: Some((0, 0)),
            ..Default::default()
        },
    );
    let centre = ((SIZE / 2 * SIZE + SIZE / 2) * 4) as usize;
    assert!(
        picked[centre] > plain[centre] + 20 && picked[centre + 1] < plain[centre + 1],
        "selected part is tinted red: {:?} vs {:?}",
        &picked[centre..centre + 3],
        &plain[centre..centre + 3]
    );
}

#[test]
fn model_shows_through_the_grid_from_below() {
    let Some((device, queue)) = device() else {
        return;
    };
    let mut cam = OrbitCamera::default();
    cam.frame(Vec3::new(-50., -50., 0.), Vec3::new(50., 50., 100.));
    cam.distance *= 1.6;
    let (yaw, _) = cam.yaw_pitch();
    cam.set_yaw_pitch(yaw, -25f32.to_radians());
    assert!(cam.eye().z < 0.0, "camera is under the grid");
    let mut empty = cube();
    empty.nodes[0].meshes.clear();
    // No shadows or AO: only the cube itself can make the two pictures differ.
    let light = Lighting {
        shadows: Shadows::Off,
        ao: false,
        ..Lighting::default()
    };
    let look = |scene: &Scene| {
        render_from(
            &device,
            &queue,
            scene,
            light.clone(),
            Display::Textured,
            PartStates::default(),
            (cam.clone(), None),
        )
    };
    let (with, without) = (look(&cube()), look(&empty));
    let differing = with
        .as_chunks::<4>()
        .0
        .iter()
        .zip(without.as_chunks::<4>().0)
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        differing > 2000,
        "the cube is visible from below: {differing} pixels differ"
    );
}

#[test]
fn finer_grid_step_draws_more_lines() {
    let Some((device, queue)) = device() else {
        return;
    };
    let mut empty = cube();
    empty.nodes[0].meshes.clear();
    let light = Lighting {
        shadows: Shadows::Off,
        ao: false,
        ..Lighting::default()
    };
    let mut cam = OrbitCamera::default();
    cam.frame(Vec3::new(-50., -50., 0.), Vec3::new(50., 50., 100.));
    let bright = |step: f32| {
        let img = render_from(
            &device,
            &queue,
            &empty,
            light.clone(),
            Display::Textured,
            PartStates::default(),
            (cam.clone(), Some(step)),
        );
        count(&img, |p| p[2] > 120)
    };
    let (coarse, fine) = (bright(100.0), bright(10.0));
    // Dense distant lines blend, so the gain is well below 10×, but clear.
    assert!(
        fine * 4 > coarse * 5,
        "fine {fine} vs coarse {coarse} line pixels"
    );
}
