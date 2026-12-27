// The card of a timer: flat, with a flat ring in it. The part of the ring that is left has the colour of
// the timer. One that is over has the same card in its own colour, which spreads from the ring. Lengths
// are logical pixels.

const TAU: f32 = 6.2831853;

fn cover(d: f32) -> f32 {
    return clamp(0.5 - d * aw_box.scale, 0.0, 1.0);
}

fn left(p: vec2<f32>, r: f32, half: f32) -> f32 {
    let a = params.run.x;
    var at = atan2(p.x, -p.y);
    if (at < 0.0) { at += TAU; }
    if (at <= a) { return abs(length(p) - r) - half; }
    let end = vec2<f32>(sin(a), -cos(a)) * r;
    return min(length(p - end), length(p - vec2<f32>(0.0, -r))) - half;
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale - params.dial.xy;
    let r = 0.5 * (params.dial.z + params.dial.w);
    let half = 0.5 * (params.dial.w - params.dial.z);
    let hue = params.hue.rgb;
    let ring = cover(abs(length(p) - r) - half);
    var c = mix(params.base.rgb, params.track.rgb, ring);
    c = mix(c, hue, cover(left(p, r, half)) * params.run.y * smoothstep(0.002, 0.03, params.run.x));
    let full = select(0.0, cover(length(p) - params.run.z), params.run.z > 0.0);
    return vec4<f32>(mix(c, mix(hue, hue * 0.78, ring), full), 1.0);
}
