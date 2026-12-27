// The colours of a timer on their way out of its dot: flat drops, each of which holds on to the one it
// came out of until it is nearly in its place. Where two are one body their colours run into each
// other. Lengths are logical pixels.

fn blend(a: f32, b: f32, k: f32) -> f32 {
    if (k < 0.01) { return min(a, b); }
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale;
    var d = 1e4;
    var before = 1e4;
    var ink = vec3<f32>(0.0);
    var sum = 1e-9;
    for (var i = 0; i < 9; i++) {
        let b = params.drops[i];
        if (b.z < 0.1) { before = 1e4; continue; }
        let e = length(p - b.xy) - b.z;
        // Only for its own neighbour: the others are apart.
        d = min(d, blend(before, e, b.w));
        let w = exp(-max(e + 1.0, 0.0) * 2.0);
        ink += params.inks[i].rgb * w;
        sum += w;
        before = e;
    }
    let c = clamp(0.5 - d * aw_box.scale, 0.0, 1.0);
    return vec4<f32>(ink / sum * c, c);
}
