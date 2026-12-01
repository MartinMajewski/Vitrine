// Shared by every Vitrine viewport pass. Colours are linear. World is Z-up, millimetres.
struct Frame {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    view: mat4x4<f32>,
    proj: mat4x4<f32>,
    inv_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    key_dir: vec4<f32>,      // xyz towards the light, w intensity
    key_color: vec4<f32>,
    fill_dir: vec4<f32>,
    fill_color: vec4<f32>,
    rim_dir: vec4<f32>,
    rim_color: vec4<f32>,
    sky_zenith: vec4<f32>,   // w = 1 draws the sky
    sky_horizon: vec4<f32>,
    ground_bounce: vec4<f32>, // w ambient intensity
    ground_albedo: vec4<f32>,
    bg: vec4<f32>,
    grid_minor: vec4<f32>,
    grid_major: vec4<f32>,
    axis_x: vec4<f32>,
    axis_y: vec4<f32>,
    shadow: vec4<f32>,       // x mode (0 off, 1 hard, 2 soft), y softness texels, z texel world size, w map size
    ao: vec4<f32>,           // x on, y radius mm, z strength
    post: vec4<f32>,         // x exposure multiplier, y 1 = encode sRGB, zw viewport px
    display: vec4<f32>,      // x 0 textured, 1 vertex colours only, 2 wireframe; y major grid spacing mm
    wire_color: vec4<f32>,
    selection: vec4<f32>,
};
@group(0) @binding(0) var<uniform> frame: Frame;

struct FullOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_full(@builtin(vertex_index) i: u32) -> FullOut {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    var out: FullOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.ndc = p;
    return out;
}

fn sky_color(dir: vec3<f32>) -> vec3<f32> {
    let up = clamp(dir.z, -1.0, 1.0);
    let above = mix(frame.sky_horizon.rgb, frame.sky_zenith.rgb, pow(max(up, 0.0), 0.6));
    let below = mix(frame.sky_horizon.rgb, frame.ground_bounce.rgb, smoothstep(0.0, 0.25, -up));
    return select(below, above, up >= 0.0);
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let x = max(c, vec3<f32>(0.0));
    return select(1.055 * pow(x, vec3<f32>(1.0 / 2.4)) - 0.055, x * 12.92, x <= vec3<f32>(0.0031308));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}
