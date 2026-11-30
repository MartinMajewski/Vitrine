// Screen-space ambient occlusion and the final composite into egui's target.
@group(1) @binding(0) var depth_tex: texture_depth_2d;
@group(1) @binding(1) var normal_tex: texture_2d<f32>;
@group(1) @binding(2) var color_tex: texture_2d<f32>;
@group(1) @binding(3) var ao_tex: texture_2d<f32>;
@group(1) @binding(4) var linear_sampler: sampler;

fn view_pos(px: vec2<i32>, size: vec2<f32>) -> vec3<f32> {
    let d = textureLoad(depth_tex, px, 0);
    let uv = (vec2<f32>(px) + 0.5) / size;
    let h = frame.inv_proj * vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
    return h.xyz / h.w;
}

@fragment
fn fs_ssao(in: FullOut) -> @location(0) vec4<f32> {
    let size = frame.post.zw;
    let px = vec2<i32>(in.pos.xy);
    let nrm = textureLoad(normal_tex, px, 0);
    if (frame.ao.x < 0.5 || nrm.w < 0.5 || textureLoad(depth_tex, px, 0) >= 1.0) {
        return vec4<f32>(1.0);
    }
    let p = view_pos(px, size);
    let n = normalize(nrm.xyz);
    // Per-pixel rotation (interleaved gradient noise) hides banding; the composite blurs it.
    let noise = fract(52.9829189 * fract(dot(in.pos.xy, vec2<f32>(0.06711056, 0.00583715))));
    let t0 = normalize(select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), abs(n.x) > 0.9) - n * dot(n, select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), abs(n.x) > 0.9)));
    let b0 = cross(n, t0);
    let radius = frame.ao.y;
    var occlusion = 0.0;
    for (var i = 0; i < 16; i++) {
        let fi = f32(i);
        let phi = fi * 2.39996 + noise * 6.2831853;
        let cos_t = 1.0 - (fi + 0.5) / 16.0;
        let sin_t = sqrt(1.0 - cos_t * cos_t);
        let scale = mix(0.15, 1.0, (fi / 16.0) * (fi / 16.0));
        let s = p + (t0 * cos(phi) * sin_t + b0 * sin(phi) * sin_t + n * cos_t) * radius * scale;
        let clip = frame.proj * vec4<f32>(s, 1.0);
        let uv = vec2<f32>(clip.x / clip.w * 0.5 + 0.5, 0.5 - clip.y / clip.w * 0.5);
        if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) { continue; }
        let q = view_pos(vec2<i32>(uv * size), size);
        let range = smoothstep(0.0, 1.0, radius / max(abs(p.z - q.z), 1e-4));
        occlusion += select(0.0, 1.0, q.z >= s.z + radius * 0.02) * range;
    }
    return vec4<f32>(clamp(1.0 - occlusion / 16.0 * frame.ao.z, 0.0, 1.0));
}

// Khronos PBR Neutral: leaves colours below ~0.76 untouched, so brand colours stay true.
fn neutral(color: vec3<f32>) -> vec3<f32> {
    let start = 0.76;
    let desaturation = 0.15;
    let x = min(color.r, min(color.g, color.b));
    var c = color - select(0.04, x - 6.25 * x * x, x < 0.08);
    let peak = max(c.r, max(c.g, c.b));
    if (peak < start) { return c; }
    let d = 1.0 - start;
    let new_peak = 1.0 - d * d / (peak + d - start);
    c *= new_peak / peak;
    let g = 1.0 - 1.0 / (desaturation * (peak - new_peak) + 1.0);
    return mix(c, vec3<f32>(new_peak), g);
}

@fragment
fn fs_composite(in: FullOut) -> @location(0) vec4<f32> {
    let uv = vec2<f32>(in.ndc.x * 0.5 + 0.5, 0.5 - in.ndc.y * 0.5);
    let texel = 1.0 / frame.post.zw;
    var ao = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            ao += textureSampleLevel(ao_tex, linear_sampler, uv + vec2<f32>(f32(x), f32(y)) * texel * 1.5, 0.0).r;
        }
    }
    let c = textureSampleLevel(color_tex, linear_sampler, uv, 0.0).rgb * (ao / 9.0) * frame.post.x;
    let mapped = clamp(neutral(c), vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(select(mapped, to_srgb(mapped), frame.post.y > 0.5), 1.0);
}
