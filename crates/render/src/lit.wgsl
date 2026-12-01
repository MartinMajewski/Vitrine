// Shadow map, ground/sky and meshes. Writes HDR colour and view-space normals.
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_sampler: sampler_comparison;

struct Part {
    color: vec4<f32>,
    pbr: vec4<f32>,      // x metallic, y roughness, z alpha cutoff, w alpha mode (0 opaque, 1 mask, 2 blend)
    flags: vec4<f32>,    // x has normals, y has uvs, z has normal map, w selected
    emissive: vec4<f32>, // w ghosted
};
@group(2) @binding(0) var<uniform> part: Part;
@group(2) @binding(1) var base_tex: texture_2d<f32>;
@group(2) @binding(2) var mr_tex: texture_2d<f32>;
@group(2) @binding(3) var normal_tex: texture_2d<f32>;
@group(2) @binding(4) var occlusion_tex: texture_2d<f32>;
@group(2) @binding(5) var emissive_tex: texture_2d<f32>;
@group(2) @binding(6) var material_sampler: sampler;

struct LitOut {
    @location(0) color: vec4<f32>,
    @location(1) normal: vec4<f32>,
};

const PI: f32 = 3.14159265;
const POISSON: array<vec2<f32>, 12> = array<vec2<f32>, 12>(
    vec2(-0.326, -0.406), vec2(-0.840, -0.074), vec2(-0.696, 0.457), vec2(-0.203, 0.621),
    vec2(0.962, -0.195), vec2(0.473, -0.480), vec2(0.519, 0.767), vec2(0.185, -0.893),
    vec2(0.507, 0.064), vec2(0.896, 0.412), vec2(-0.322, -0.933), vec2(-0.792, -0.598));

fn shadow_at(world: vec3<f32>, n: vec3<f32>) -> f32 {
    if (frame.shadow.x < 0.5) { return 1.0; }
    // Normal offset against acne, then project.
    let p = frame.light_view_proj * vec4<f32>(world + n * frame.shadow.z * 1.5, 1.0);
    let c = p.xyz / p.w;
    let uv = vec2<f32>(c.x * 0.5 + 0.5, 0.5 - c.y * 0.5);
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || c.z > 1.0) { return 1.0; }
    let depth = c.z - 0.0015;
    if (frame.shadow.x < 1.5) {
        return textureSampleCompareLevel(shadow_map, shadow_sampler, uv, depth);
    }
    let texel = frame.shadow.y / frame.shadow.w;
    var lit = 0.0;
    for (var i = 0; i < 12; i++) {
        lit += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + POISSON[i] * texel, depth);
    }
    return lit / 12.0;
}

fn ggx(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, base: vec3<f32>, metallic: f32, rough: f32) -> vec3<f32> {
    let h = normalize(v + l);
    let nl = max(dot(n, l), 0.0);
    let nv = max(dot(n, v), 1e-4);
    let nh = max(dot(n, h), 0.0);
    let a = rough * rough;
    let a2 = a * a;
    let d = a2 / (PI * pow(nh * nh * (a2 - 1.0) + 1.0, 2.0));
    let k = (rough + 1.0) * (rough + 1.0) / 8.0;
    let g = nv / (nv * (1.0 - k) + k) * nl / (nl * (1.0 - k) + k);
    let f0 = mix(vec3<f32>(0.04), base, metallic);
    let f = f0 + (1.0 - f0) * pow(1.0 - max(dot(h, v), 0.0), 5.0);
    let spec = d * g * f / max(4.0 * nv * nl, 1e-4);
    let diffuse = (1.0 - f) * (1.0 - metallic) * base / PI;
    return (diffuse + spec) * nl;
}

fn shade(world: vec3<f32>, n: vec3<f32>, base: vec3<f32>, metallic: f32, rough: f32) -> vec3<f32> {
    let v = normalize(frame.eye.xyz - world);
    let r = clamp(rough, 0.04, 1.0);
    var c = ggx(n, v, frame.key_dir.xyz, base, metallic, r) * frame.key_color.rgb * frame.key_dir.w * PI * shadow_at(world, n);
    c += ggx(n, v, frame.fill_dir.xyz, base, metallic, r) * frame.fill_color.rgb * frame.fill_dir.w * PI;
    c += ggx(n, v, frame.rim_dir.xyz, base, metallic, r) * frame.rim_color.rgb * frame.rim_dir.w * PI;
    // Ambient from the sky: diffuse by the normal, specular by the reflection blurred by roughness.
    let amb = frame.ground_bounce.w;
    let f0 = mix(vec3<f32>(0.04), base, metallic);
    let nv = max(dot(n, v), 0.0);
    let fr = f0 + (max(vec3<f32>(1.0 - r), f0) - f0) * pow(1.0 - nv, 5.0);
    let refl = mix(reflect(-v, n), n, r * r);
    c += (1.0 - fr) * (1.0 - metallic) * base * sky_color(n) * amb + fr * sky_color(refl) * amb;
    return c;
}

fn view_normal(n: vec3<f32>) -> vec4<f32> {
    return vec4<f32>(normalize((frame.view * vec4<f32>(n, 0.0)).xyz), 1.0);
}

// ---- shadow pass ----
@vertex
fn vs_shadow(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return frame.light_view_proj * frame.model * vec4<f32>(position, 1.0);
}

// ---- ground and sky ----
fn unproject(ndc: vec2<f32>, z: f32) -> vec3<f32> {
    let h = frame.inv_view_proj * vec4<f32>(ndc, z, 1.0);
    return h.xyz / h.w;
}

fn lines(coord: vec2<f32>, spacing: f32) -> f32 {
    let g = coord / spacing;
    let d = abs(fract(g - 0.5) - 0.5) / max(fwidth(g), vec2<f32>(1e-6));
    return 1.0 - min(min(d.x, d.y), 1.0);
}

fn axis(c: f32) -> f32 {
    return 1.0 - min(abs(c) / max(fwidth(c) * 1.5, 1e-6), 1.0);
}

struct GroundOut {
    @location(0) color: vec4<f32>,
    @location(1) normal: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

@fragment
fn fs_ground(in: FullOut) -> GroundOut {
    let near = unproject(in.ndc, 0.0);
    let far = unproject(in.ndc, 1.0);
    let dir = far - near;
    let t = -near.z / dir.z;
    let p = near + t * dir;
    let step = select(100.0, frame.display.y, frame.display.y > 0.0);
    let minor = lines(p.xy, step * 0.1);
    let major = lines(p.xy, step);
    let ax = axis(p.y);
    let ay = axis(p.x);
    let hit = t > 0.0 && t < 1.0;

    let view_dir = normalize(dir);
    let background = select(frame.bg.rgb, sky_color(view_dir), frame.sky_zenith.w > 0.5);
    let reach = max(4000.0, abs(frame.eye.z) * 60.0);
    let fade = (1.0 - smoothstep(0.25 * reach, reach, distance(p.xy, frame.eye.xy))) * smoothstep(0.0, 0.08, abs(view_dir.z));

    // From below, the ground is see-through: only faint lines over the background, so the model
    // above stays visible.
    let below = frame.eye.z < 0.0;
    let strength = select(1.0, 0.5, below);
    // Lines blend in display (sRGB) space, like the design tokens' alphas assume.
    let ground = shade(p, vec3<f32>(0.0, 0.0, 1.0), frame.ground_albedo.rgb, 0.0, 0.9);
    var d = to_srgb(select(ground, background, below));
    d = mix(d, to_srgb(frame.grid_minor.rgb), minor * frame.grid_minor.a * strength);
    d = mix(d, to_srgb(frame.grid_major.rgb), major * frame.grid_major.a * strength);
    d = mix(d, to_srgb(frame.axis_x.rgb), ax * strength);
    d = mix(d, to_srgb(frame.axis_y.rgb), ay * strength);
    let c = mix(background, to_linear(d), fade);

    let clip = frame.view_proj * vec4<f32>(p, 1.0);
    var out: GroundOut;
    out.color = vec4<f32>(select(background, c, hit), 1.0);
    // AO only where the ground is near enough to matter.
    out.normal = select(vec4<f32>(0.0), view_normal(vec3<f32>(0.0, 0.0, 1.0)), hit && fade > 0.5 && !below);
    out.depth = select(1.0, clamp(clip.z / clip.w, 0.0, 1.0), hit && !below);
    return out;
}

// ---- meshes ----
struct MeshIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
};

struct MeshOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
};

@vertex
fn vs_mesh(v: MeshIn) -> MeshOut {
    let world = frame.model * vec4<f32>(v.position, 1.0);
    var out: MeshOut;
    out.pos = frame.view_proj * world;
    out.world = world.xyz;
    out.normal = (frame.model * vec4<f32>(v.normal, 0.0)).xyz;
    out.uv = v.uv;
    out.color = v.color;
    return out;
}

@fragment
fn fs_mesh(in: MeshOut) -> LitOut {
    // Derivatives and implicit-LOD samples first: they need uniform control flow.
    let dp1 = dpdx(in.world);
    let dp2 = dpdy(in.world);
    let duv1 = dpdx(in.uv);
    let duv2 = dpdy(in.uv);
    let base_s = textureSample(base_tex, material_sampler, in.uv);
    let mr_s = textureSample(mr_tex, material_sampler, in.uv);
    let nrm_s = textureSample(normal_tex, material_sampler, in.uv).xyz * 2.0 - 1.0;
    let occ_s = textureSample(occlusion_tex, material_sampler, in.uv).r;
    let emi_s = textureSample(emissive_tex, material_sampler, in.uv).rgb;

    let textured = frame.display.x < 0.5;
    var base = part.color * in.color;
    if (textured) { base *= base_s; }
    if (part.pbr.w > 0.5 && part.pbr.w < 1.5 && base.a < part.pbr.z) { discard; }

    let to_eye = frame.eye.xyz - in.world;
    let flat_n = normalize(cross(dp1, dp2));
    var n = select(flat_n, normalize(in.normal), part.flags.x > 0.5);
    n = select(n, -n, dot(n, to_eye) < 0.0);
    if (textured && part.flags.z > 0.5) {
        // Tangent frame from screen derivatives (no tangents in the contract).
        let t = cross(dp2, n) * duv1.x + cross(n, dp1) * duv2.x;
        let b = cross(dp2, n) * duv1.y + cross(n, dp1) * duv2.y;
        let inv = inverseSqrt(max(max(dot(t, t), dot(b, b)), 1e-12));
        n = normalize(mat3x3<f32>(t * inv, -b * inv, n) * nrm_s);
    }
    var metallic = part.pbr.x;
    var rough = part.pbr.y;
    var occlusion = 1.0;
    var emissive = part.emissive.rgb;
    if (textured) {
        metallic *= mr_s.b;
        rough *= mr_s.g;
        occlusion = occ_s;
        emissive *= emi_s;
    }
    var out: LitOut;
    var lit = shade(in.world, n, base.rgb, metallic, rough) * occlusion + emissive;
    lit = select(lit, mix(lit, frame.selection.rgb, 0.45), part.flags.w > 0.5);
    // Ghosted: a quarter opaque, so what is behind stays readable.
    out.color = vec4<f32>(lit, select(base.a, 0.25, part.emissive.w > 0.5));
    out.normal = view_normal(n);
    return out;
}

@fragment
fn fs_wire(in: MeshOut) -> LitOut {
    var out: LitOut;
    out.color = frame.wire_color;
    out.normal = vec4<f32>(0.0);
    return out;
}
