// Two flat buttons, the second of which holds on to the first while it drops out of it. Where they are
// one body their colours run into each other. Lengths are logical pixels.

fn blend(a: f32, b: f32, k: f32) -> f32 {
    if (k < 0.01) { return min(a, b); }
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn capsule(p: vec2<f32>, b: vec4<f32>) -> f32 {
    if (b.w < 0.1) { return 1e4; }
    let r = min(b.z, b.w);
    let q = abs(p - b.xy) - b.zw + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale;
    let a = capsule(p, params.first);
    let b = capsule(p, params.second);
    // Together they are never thicker than the first one.
    let d = max(blend(a, b, params.reach), abs(p.y - params.first.y) - params.first.w);
    let c = mix(params.own, params.other, smoothstep(2.0, -2.0, b - a));
    return vec4<f32>(c.rgb * c.a, c.a) * clamp(0.5 - d * aw_box.scale, 0.0, 1.0);
}
