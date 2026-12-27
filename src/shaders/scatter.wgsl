// The edge that things scroll out at. Their light is spread out a little, further the closer they
// get to it, and it gets darker there, under a fine grain.
//
// It is spread sideways first and then up and down, and every pixel within reach is read. Fewer
// would do for a picture that stands still, but bright dots that move would slip between them and
// flicker. Light is added up as light, not as the numbers colours are stored as, so what is bright
// glows into the dark around it instead of going grey.
//
// Input: what is behind, and in the second pass what the first one made. Outside the corners of the
// window there is nothing, which is not black. Lengths are logical pixels.

/// How near the edge a line of pixels is: 1 at it, 0 where the effect ends, without a line to be
/// seen at either end.
fn nearness(y: f32) -> f32 {
    var t = 1.0 - y / f32(aw_box.size.y);
    if (params.up > 0.5) { t = 1.0 - t; }
    t = clamp(t, 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t) * params.much;
}

/// What is behind along one direction, spread out by the bell curve of a blur.
fn spread(at: vec2<f32>, way: vec2<f32>) -> vec4<f32> {
    let sigma = params.sigma * nearness(at.y) * aw_box.scale;
    if (sigma < 0.1) { return read0(at); }
    let far = i32(ceil(sigma * 3.0));
    var c = vec4<f32>(0.0);
    var all = 0.0;
    for (var i = -far; i <= far; i++) {
        let w = exp(-0.5 * f32(i * i) / (sigma * sigma));
        let v = read0(at + f32(i) * way);
        let own = v.rgb / max(v.a, 0.004);
        c += w * vec4<f32>(own * own * v.a, v.a);
        all += w;
    }
    c /= all;
    return vec4<f32>(sqrt(c.rgb / max(c.a, 0.004)) * c.a, c.a);
}

fn hash12(p: vec2<f32>) -> f32 {
    var p3 = fract(p.xyx * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn sideways(f: Frag) -> vec4<f32> {
    return spread(f.px, vec2<f32>(1.0, 0.0));
}

fn finish(f: Frag) -> vec4<f32> {
    var c = spread(f.px, vec2<f32>(0.0, 1.0));
    let much = nearness(f.px.y);
    c = mix(c, vec4<f32>(params.shade.rgb, 1.0), params.shade.a * much);
    // One grain is one pixel of the screen, and stands still. It goes toward white or black, as in
    // the frosted glass, so it never changes the hue.
    let cell = floor(f.px);
    let n = (hash12(cell) + hash12(cell + vec2<f32>(71.7, 13.3)) - 1.0) * 0.87;
    c = vec4<f32>(mix(c.rgb, vec3<f32>(step(0.0, n)) * c.a, abs(n) * params.grain * much), c.a);
    // The ground is see-through and there twice here, so this comes in little by little.
    return clamp(c, vec4<f32>(0.0), vec4<f32>(1.0)) * smoothstep(0.0, 0.15, much);
}
