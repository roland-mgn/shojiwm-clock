// The liquid flat colour: the selected part of a bar of sections. On its way to another section it
// and what it leaves behind are one body. Lengths are logical pixels.

fn blend(a: f32, b: f32, k: f32) -> f32 {
    if (k < 0.01) { return min(a, b); }
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn rounded(p: vec2<f32>, b: vec4<f32>, r: f32) -> f32 {
    let radius = min(r, min(b.z, b.w));
    let q = abs(p - b.xy) - b.zw + radius;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - radius;
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale;
    var d = blend(rounded(p, params.head, params.shape.x), rounded(p, params.tail, params.shape.x),
        params.shape.y);
    let feather = max(params.feather, 0.5 / aw_box.scale);
    return params.color * smoothstep(feather, -feather, d);
}
