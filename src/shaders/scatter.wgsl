// The edge that things scroll out at. Their own light is spread out, further the closer they get to
// it, until only their colours are left. Nothing solid lies over them.
//
// A blur has one radius for all of a picture, and here every line needs its own. So it is what is
// behind, or one of two that are spread out already, spread out by what is still missing.
//
// Inputs: what is behind, and the same spread out by `params.steps`. Lengths are logical pixels.

fn scattered(at: vec2<f32>, sigma: f32) -> vec3<f32> {
    let steps = params.steps;
    var i = 0;
    var has = 0.0;
    var next = steps.x;
    if (sigma >= steps.x) { i = 1; has = steps.x; next = steps.y; }
    if (sigma >= steps.y) { i = 2; has = steps.y; }
    let more = max(sigma * sigma - has * has, 0.0);
    var c = spread(i, at, sqrt(more));
    if (i < 2) {
        // Over to the next one little by little, so that there is no line where it takes over.
        c = mix(c, light(i + 1, at), smoothstep(0.5, 1.0, more / (next * next - has * has)));
    }
    return seen(c).rgb / max(c.a, 0.004);
}

fn noise(p: vec2<f32>) -> f32 {
    var p3 = fract(p.xyx * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn paint(f: Frag) -> vec4<f32> {
    let tall = f32(aw_box.size.y);
    // 1 at the edge, 0 where the blur ends.
    var near = 1.0 - f.px.y / tall;
    if (params.up > 0.5) { near = 1.0 - near; }
    near = clamp(near / (1.0 - params.hold), 0.0, 1.0);
    // It starts and ends without a line to be seen.
    let much = near * near * (3.0 - 2.0 * near) * params.much;
    var c = scattered(f.px, params.sigma * much);
    // At the very edge a little of the ground, so that the controls stay clear of it.
    c = mix(c, params.ground, params.dim * much * near);
    // Less than a step of the screen's colours: without it soft light has stripes.
    let n = noise(floor(f.px)) + noise(floor(f.px) + vec2<f32>(71.7, 13.3)) - 1.0;
    c += n * smoothstep(0.0, 0.1, much) / 255.0;
    return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
