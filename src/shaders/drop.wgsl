// The shape of the world view while it opens and closes: a drop that comes out of the globe button,
// hangs on to it for a while, and wets the sides of the main section as soon as it is close to them.
// The corners fill last. Lengths are logical pixels.

struct Drop {
    body: vec4<f32>,      // the middle and half the size
    button: vec4<f32>,    // the middle, the radius, and how far the two reach for each other
    room: vec4<f32>,      // the size of the main section, how far its sides reach, and the corner
}

fn drop_blend(a: f32, b: f32, k: f32) -> f32 {
    if (k < 0.01) { return min(a, b); }
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn drop_field(p: vec2<f32>, s: Drop) -> f32 {
    let q = abs(p - s.body.xy) - s.body.zw + s.room.w;
    var d = min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - s.room.w;
    d = drop_blend(d, length(p - s.button.xy) - s.button.z, s.button.w);
    // Further away from the drop the sides are no part of it, and cast no shadow.
    let side = min(min(p.x, p.y), min(s.room.x - p.x, s.room.y - p.y));
    let far = max(d - 0.4 * s.room.z, 0.0);
    return drop_blend(d, side + far * far / max(s.room.z, 1.0), s.room.z);
}

// The way out of the drop, and how fast the field grows that way: less than 1 at a neck.
fn drop_out(p: vec2<f32>, s: Drop) -> vec3<f32> {
    let h = 1.5;
    let g = vec2<f32>(
        drop_field(p + vec2<f32>(h, 0.0), s) - drop_field(p - vec2<f32>(h, 0.0), s),
        drop_field(p + vec2<f32>(0.0, h), s) - drop_field(p - vec2<f32>(0.0, h), s));
    let much = length(g) / (2.0 * h);
    return vec3<f32>(g / max(length(g), 1e-4), much);
}
