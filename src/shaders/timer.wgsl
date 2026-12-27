// The card of a timer: flat, with a soft dial in it. The dial is lit from the upper left: a groove that
// is sunk into the card and a knob that is raised out of it, both of the card's own colour. The time
// that is left fills the groove, and the mark on the knob is at its end. A timer that is over has the
// same card in its own colour, which spreads from the dial. Lengths are logical pixels.

const TAU: f32 = 6.2831853;

struct Tone { base: vec3<f32>, hi: vec3<f32>, lo: vec3<f32>, }

fn cover(d: f32) -> f32 {
    return clamp(0.5 - d * aw_box.scale, 0.0, 1.0);
}

// A shape with a blur of `b`, which is twice the deviation.
fn soft(d: f32, b: f32) -> f32 {
    return smoothstep(b, -b, d);
}

fn groove(p: vec2<f32>) -> f32 {
    let r = length(p);
    return max(r - params.rings.y, params.rings.x - r);
}

fn round_line(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let h = clamp(dot(p - a, b - a) / max(dot(b - a, b - a), 1e-4), 0.0, 1.0);
    return length(p - a - (b - a) * h);
}

fn card(p: vec2<f32>, t: Tone) -> vec3<f32> {
    let big = params.rings.w;
    var c = t.base;

    // The groove: its shadow falls in from the upper left, and the lower right catches light.
    let o = mix(1.5, 2.5, big);
    let b = mix(3.0, 5.0, big) * 0.8;
    var deep = mix(t.base, t.lo, 0.34);
    deep = mix(deep, t.lo, 1.0 - soft(groove(p - vec2<f32>(o)), b));
    deep = mix(deep, t.hi, 0.7 * (1.0 - soft(groove(p + vec2<f32>(o)), b)));
    c = mix(c, deep, cover(groove(p)));

    // The knob: a shadow to the lower right of it, light to the upper left, and a face that turns
    // from light to dark.
    let k = params.rings.z;
    let away = mix(2.5, 6.0, big);
    let blur = mix(6.0, 14.0, big) * 0.8;
    c = mix(c, t.lo, soft(length(p - vec2<f32>(away)) - k, blur));
    c = mix(c, t.hi, soft(length(p + vec2<f32>(away * 0.8)) - k, blur * 0.8));
    let along = clamp(0.5 + (p.x + p.y) / (2.8 * max(k, 1.0)), 0.0, 1.0);
    let face = mix(mix(t.base, t.hi, 0.6), mix(t.base, t.lo, 0.216), along);
    return mix(c, face, cover(length(p) - k));
}

// The mark on the knob.
fn mark(p: vec2<f32>) -> f32 {
    let way = vec2<f32>(sin(params.run.z), -cos(params.run.z));
    let k = params.rings.z;
    return round_line(p, way * (k - params.stroke.x), way * (k - params.stroke.y)) - params.stroke.z;
}

fn left(p: vec2<f32>) -> f32 {
    let r = 0.5 * (params.rings.x + params.rings.y);
    let half = 0.5 * (params.rings.y - params.rings.x) - params.stroke.w;
    let a = params.run.x;
    var at = atan2(p.x, -p.y);
    if (at < 0.0) { at += TAU; }
    if (at <= a) { return abs(length(p) - r) - half; }
    let end = vec2<f32>(sin(a), -cos(a)) * r;
    return min(length(p - end), length(p - vec2<f32>(0.0, -r))) - half;
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale - params.dial.xy;
    let hue = params.hue.rgb;
    var c = vec3<f32>(0.0);
    let far = length(p) - params.run.w;
    let full = select(0.0, cover(far), params.run.w > 0.0);
    if (full < 1.0) {
        c = card(p, Tone(params.base.rgb, params.hi.rgb, params.lo.rgb));
        let along = clamp(0.5 + (p.x + p.y) / (4.0 * params.rings.y), 0.0, 1.0);
        let wet = mix(mix(hue, vec3<f32>(1.0), 0.22), hue * 0.9, along);
        c = mix(c, wet, cover(left(p)) * params.run.y * smoothstep(0.002, 0.03, params.run.x));
        c = mix(c, hue, cover(mark(p)));
    }
    if (full > 0.0) {
        let own = Tone(hue, mix(hue, vec3<f32>(1.0), params.dial.z), hue * 0.66);
        c = mix(c, mix(card(p, own), params.words.rgb, cover(mark(p))), full);
    }
    return vec4<f32>(c, 1.0);
}
