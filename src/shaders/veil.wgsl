// The ground closing over what scrolls out at the top or the bottom.
fn paint(f: Frag) -> vec4<f32> {
    var y = f.px.y / f32(aw_box.size.y);
    if (params.up > 0.5) { y = 1.0 - y; }
    // Solid until `hold`, then gone at the end without a visible line.
    let t = clamp((y - params.hold) / (1.0 - params.hold), 0.0, 1.0);
    return params.color * params.strength * (1.0 - t * t * (3.0 - 2.0 * t));
}
