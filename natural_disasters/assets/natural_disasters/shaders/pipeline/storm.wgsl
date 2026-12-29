// The whole part of u tells what is drawn: 0 a funnel's wall, 2 the dust at its foot, 4 a fireball,
// 6 its tail, 8 the ring of a blast, 10 a volcano's plume, 12 the blood moon, 14 a wall cloud.
fn hash(p: vec3<f32>) -> f32 {
    let q = fract(p * vec3(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yxz + 33.33);
    return fract((r.x + r.y) * r.z);
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let e = vec2(0.0, 1.0);
    let low = mix(mix(hash(i), hash(i + e.yxx), s.x), mix(hash(i + e.xyx), hash(i + e.yyx), s.x), s.y);
    let high = mix(mix(hash(i + e.xxy), hash(i + e.yxy), s.x), mix(hash(i + e.xyy), hash(i + e.yyy), s.x), s.y);
    return mix(low, high, s.z);
}

fn cloud(p: vec3<f32>) -> f32 {
    return noise(p) * 0.55 + noise(p * 2.1 + 7.0) * 0.3 + noise(p * 4.3 + 19.0) * 0.15;
}

// A place on a turning wall, without a seam: u goes once around.
fn around(u: f32, v: f32, turn: f32, wide: f32, high: f32) -> vec3<f32> {
    let angle = u * 6.2831853 - turn;
    return vec3(cos(angle) * wide, v * high, sin(angle) * wide);
}

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let part = i32(floor(input.uv.x * 0.5) * 2.0);
    let u = input.uv.x - f32(part);
    let v = input.uv.y;
    let rgb = input.color.rgb;
    let solid = input.color.a;
    let time = frame.time;
    if part == 0 {
        // Strands that climb as they turn, faster near the ground.
        let spin = time * (5.0 - 2.4 * v) - v * 9.0;
        let body = cloud(around(u, v, spin, 2.6, 9.0) + vec3(0.0, -time * 1.4, 0.0));
        let strand = cloud(around(u, v * 0.4, spin * 1.25, 5.5, 5.0));
        let alpha = smoothstep(0.22, 0.62, body * 0.65 + strand * 0.45);
        let shade = 0.55 + 0.75 * strand;
        let foot = smoothstep(0.0, 0.05, v);
        return vec4(rgb * shade, alpha * solid * (0.55 + 0.45 * foot));
    }
    if part == 2 {
        let puff = cloud(around(u, v, time * 3.2, 4.0, 3.0) + vec3(0.0, -time * 1.1, 0.0));
        return vec4(rgb * (0.7 + 0.5 * puff), smoothstep(0.3, 0.7, puff) * (1.0 - v) * solid * 0.85);
    }
    if part == 14 {
        let body = cloud(around(u, v, time * 0.7, 3.4, 2.0));
        let edge = smoothstep(1.0, 0.35, v);
        return vec4(rgb * (0.55 + 0.7 * body), smoothstep(0.2, 0.6, body) * edge * solid);
    }
    if part == 10 {
        let puff = cloud(around(u, v, time * 0.12, 2.2, 7.0) + vec3(0.0, -time * 0.55, 0.0));
        let glow = smoothstep(0.22, 0.0, v);
        let lit = mix(rgb * (0.5 + 0.9 * puff), vec3(1.0, 0.38, 0.1), glow * 0.75);
        return vec4(lit, smoothstep(0.25, 0.62, puff) * smoothstep(1.0, 0.45, v) * solid);
    }
    let at = vec2(u, v) * 2.0 - 1.0;
    let far = length(at);
    if part == 4 {
        let flicker = noise(vec3(at * 3.0, time * 9.0));
        let core = smoothstep(0.42, 0.18, far);
        let halo = pow(max(1.0 - far, 0.0), 2.2) * (0.8 + 0.4 * flicker);
        return vec4(mix(rgb, vec3(1.0, 0.97, 0.85), core), min(core + halo, 1.0) * solid);
    }
    if part == 6 {
        let side = abs(at.x);
        let burn = noise(vec3(u * 5.0, v * 9.0 + time * 12.0, time * 2.0));
        let wide = 1.0 - v * 0.75;
        let body = smoothstep(wide, wide * 0.15, side) * pow(1.0 - v, 1.3);
        let hot = mix(rgb, vec3(1.0, 0.9, 0.6), body * (1.0 - v));
        return vec4(mix(hot, vec3(0.25, 0.2, 0.19), v * 0.8), body * (0.55 + 0.6 * burn) * solid);
    }
    if part == 8 {
        let ring = smoothstep(0.16, 0.0, abs(far - 0.82));
        let inner = max(0.82 - far, 0.0) * 0.35;
        return vec4(rgb, min(ring + inner, 1.0) * solid);
    }
    // The moon and its halo.
    let disc = smoothstep(0.245, 0.23, far);
    let seas = 0.72 + 0.38 * cloud(vec3(at * 9.0, 4.0));
    let halo = pow(max(1.0 - far, 0.0), 3.2) * 0.75;
    let edge = 1.0 - 0.35 * smoothstep(0.1, 0.24, far);
    return vec4(mix(rgb, rgb * seas * edge * 1.25, disc), max(disc * 0.96, halo) * solid);
}
