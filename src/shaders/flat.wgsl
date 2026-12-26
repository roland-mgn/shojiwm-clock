// The liquid flat colour: the left edge of the main section and the part of the sidebar that is
// selected are one body. Where they come close they run together. Lengths are logical pixels.

fn blend(a: f32, b: f32, k: f32) -> f32 {
    if (k < 0.01) { return min(a, b); }
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn rounded(p: vec2<f32>, b: vec4<f32>, r: f32) -> f32 {
    let radius = min(r, min(b.z, b.w));
    let q = abs(p - b.xy) - b.zw + radius;
    let m = max(q, vec2<f32>(0.0));
    let n = mix(2.6, 2.0, smoothstep(0.5, 0.95, radius / max(min(b.z, b.w), 1.0)));
    var l = max(m.x, m.y);
    if (m.x > 0.0 && m.y > 0.0) { l = pow(pow(m.x, n) + pow(m.y, n), 1.0 / n); }
    return min(max(q.x, q.y), 0.0) + l - radius;
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale;
    var d = rounded(p, params.sheet, params.shape.x);
    if (params.head.z > 0.5) {
        var tab = rounded(p, params.head, params.shape.y);
        tab = blend(tab, rounded(p, params.tail, params.shape.y), params.shape.w);
        d = blend(d, tab, params.shape.z);
    }
    let feather = max(params.feather, 0.5 / aw_box.scale);
    return params.color * smoothstep(feather, -feather, d);
}
