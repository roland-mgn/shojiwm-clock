// Spreads light out, with the bell curve of a blur. It adds up light and not the numbers colours
// are stored as, so what is bright glows into the dark around it instead of going grey.

// The golden angle, as a cosine and a sine.
const TURN: vec2<f32> = vec2<f32>(-0.73736888, 0.67549029);
const TAPS: i32 = 24;

/// An input as light. Outside the corners of the window there is nothing, which is not black.
fn light(i: i32, at: vec2<f32>) -> vec4<f32> {
    var c = vec4<f32>(0.0);
    if (i == 0) { c = read0(at); } else if (i == 1) { c = read1(at); } else { c = read2(at); }
    let own = c.rgb / max(c.a, 0.004);
    return vec4<f32>(own * own * c.a, c.a);
}

/// An input, spread out by `sigma` logical pixels: read in a circle around the pixel, where each
/// reading stands for as much of the curve as the next one.
fn spread(i: i32, at: vec2<f32>, sigma: f32) -> vec4<f32> {
    var c = vec4<f32>(0.0);
    var way = vec2<f32>(sigma * aw_box.scale, 0.0);
    for (var n = 0; n < TAPS; n++) {
        c += light(i, at + way * sqrt(-2.0 * log(1.0 - (f32(n) + 0.5) / f32(TAPS))));
        way = vec2<f32>(way.x * TURN.x - way.y * TURN.y, way.x * TURN.y + way.y * TURN.x);
    }
    return c / f32(TAPS);
}

/// Back from light to a colour.
fn seen(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(sqrt(c.rgb / max(c.a, 0.004)) * c.a, c.a);
}
