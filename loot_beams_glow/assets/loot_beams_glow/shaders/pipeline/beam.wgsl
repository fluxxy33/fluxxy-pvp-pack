// u from 0 to 1 is a beam standing up, v from 1 at its foot to 0 at its top. u from 2 to 3 is the
// glow on the ground under it.
fn spark(at: vec2<f32>) -> f32 {
    return fract(sin(dot(at, vec2(127.1, 311.7))) * 43758.5453);
}

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let rgb = input.color.rgb;
    if input.uv.x > 1.5 {
        let at = (input.uv - vec2(2.5, 0.5)) * 2.0;
        let far = length(at);
        let disc = pow(max(1.0 - far, 0.0), 2.0) * 0.75;
        let pulse = fract(frame.time * 0.45);
        let ring = smoothstep(0.09, 0.0, abs(far - pulse * 0.95)) * (1.0 - pulse) * 0.55;
        return vec4(mix(rgb, vec3(1.0), disc * 0.35), min(disc + ring, 1.0) * input.color.a);
    }
    let side = abs(input.uv.x - 0.5) * 2.0;
    let up = 1.0 - input.uv.y;
    let core = smoothstep(0.17, 0.04, side);
    let halo = pow(max(1.0 - side, 0.0), 2.0) * 0.62;
    let fade = pow(input.uv.y, 1.1) * smoothstep(0.0, 0.03, up);
    let wave = 0.9 + 0.1 * sin(up * 18.0 - frame.time * 3.0);
    // Sparks that climb, one to a cell at most.
    let grid = vec2(input.uv.x * 7.0, up * 26.0 - frame.time * 1.6);
    let cell = floor(grid);
    let on = step(0.86, spark(cell));
    let dot = smoothstep(0.42, 0.1, length(fract(grid) - 0.5)) * on * (1.0 - side);
    let alpha = clamp((core * 0.85 + halo) * wave + dot * 0.7, 0.0, 1.0) * fade;
    return vec4(mix(rgb, vec3(1.0), core * 0.55 + dot * 0.4), alpha * input.color.a);
}
