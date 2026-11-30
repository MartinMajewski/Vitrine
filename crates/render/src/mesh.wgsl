// Shaded meshes in world space (millimetres). Flat normals from screen derivatives;
// a camera headlight plus sky/ground ambient. Full lighting arrives in feature 007.
struct Frame {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    eye: vec4<f32>,
    // x = 1 when the target expects sRGB-encoded values (non-sRGB format).
    flags: vec4<f32>,
};
@group(0) @binding(0) var<uniform> frame: Frame;

struct Part { color: vec4<f32> };
@group(1) @binding(0) var<uniform> part: Part;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
};

@vertex
fn vs(@location(0) position: vec3<f32>) -> VOut {
    var out: VOut;
    let world = frame.model * vec4<f32>(position, 1.0);
    out.pos = frame.view_proj * world;
    out.world = world.xyz;
    return out;
}

fn encode(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

@fragment
fn fs(in: VOut) -> @location(0) vec4<f32> {
    var n = normalize(cross(dpdx(in.world), dpdy(in.world)));
    let to_eye = normalize(frame.eye.xyz - in.world);
    n = select(n, -n, dot(n, to_eye) < 0.0);
    let key = max(dot(n, normalize(to_eye + vec3<f32>(0.0, 0.0, 0.6))), 0.0);
    let ambient = mix(vec3<f32>(0.04, 0.045, 0.05), vec3<f32>(0.16, 0.19, 0.22), n.z * 0.5 + 0.5);
    let c = part.color.rgb * (ambient + vec3<f32>(0.85) * key);
    return vec4<f32>(select(c, encode(c), frame.flags.x > 0.5), part.color.a);
}
