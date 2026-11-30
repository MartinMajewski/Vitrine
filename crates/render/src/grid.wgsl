// Infinite ground grid on z = 0 (Z-up, millimetres), drawn as one full-screen triangle.
// It writes the plane's depth, so geometry below the ground is hidden.
struct Uniforms {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    bg: vec4<f32>,
    minor: vec4<f32>,
    major: vec4<f32>,
    axis_x: vec4<f32>,
    axis_y: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

struct FOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VOut {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var out: VOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.ndc = p;
    return out;
}

fn unproject(ndc: vec2<f32>, z: f32) -> vec3<f32> {
    let h = u.inv_view_proj * vec4<f32>(ndc, z, 1.0);
    return h.xyz / h.w;
}

// 1 on a line of the given spacing, 0 between, anti-aliased over one pixel.
fn lines(coord: vec2<f32>, spacing: f32) -> f32 {
    let g = coord / spacing;
    let d = abs(fract(g - 0.5) - 0.5) / max(fwidth(g), vec2<f32>(1e-6));
    return 1.0 - min(min(d.x, d.y), 1.0);
}

fn axis(c: f32) -> f32 {
    return 1.0 - min(abs(c) / max(fwidth(c) * 1.5, 1e-6), 1.0);
}

@fragment
fn fs(in: VOut) -> FOut {
    let near = unproject(in.ndc, 0.0);
    let far = unproject(in.ndc, 1.0);
    let dir = far - near;
    let t = -near.z / dir.z;
    let p = near + t * dir;

    // Derivatives first: they must run in uniform control flow.
    let minor = lines(p.xy, 10.0);
    let major = lines(p.xy, 100.0);
    let ax = axis(p.y);
    let ay = axis(p.x);

    let hit = t > 0.0 && t < 1.0;
    let reach = max(4000.0, abs(u.eye.z) * 60.0);
    let fade = select(0.0, 1.0, hit) * (1.0 - smoothstep(0.25 * reach, reach, distance(p.xy, u.eye.xy)))
        * smoothstep(0.0, 0.08, abs(normalize(dir).z));

    var c = u.bg.rgb;
    c = mix(c, u.minor.rgb, minor * u.minor.a * fade);
    c = mix(c, u.major.rgb, major * u.major.a * fade);
    c = mix(c, u.axis_x.rgb, ax * fade);
    c = mix(c, u.axis_y.rgb, ay * fade);

    let clip = u.view_proj * vec4<f32>(p, 1.0);
    var out: FOut;
    out.color = vec4<f32>(c, 1.0);
    out.depth = select(1.0, clamp(clip.z / clip.w, 0.0, 1.0), hit);
    return out;
}
