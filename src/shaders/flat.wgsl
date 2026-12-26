// The liquid flat colour: the selected part of the sidebar. On its way to another section it and
// what it leaves behind are one body, and where it is selected it runs into the panel next to it.
// Lengths are logical pixels.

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

// Both, with a round way from one into the other.
fn join(a: f32, b: f32, r: f32) -> f32 {
    if (r < 0.01) { return min(a, b); }
    return max(r, min(a, b)) - length(max(vec2<f32>(r - a, r - b), vec2<f32>(0.0)));
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale;
    var d = blend(rounded(p, params.head, params.shape.x), rounded(p, params.tail, params.shape.x),
        params.shape.y);
    d = join(d, params.panel.x - p.x, params.panel.y);
    let feather = max(params.feather, 0.5 / aw_box.scale);
    return params.color * smoothstep(feather, -feather, d);
}
