// The hands and the hours of a clock, over its glass. The hours are drops on the rim, and the seconds
// are one more drop, which has a small box of its own and hops from one second to the next and runs into the hours it meets. Lengths
// are parts of the radius.

const TAU: f32 = 6.2831853;

fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn along(turn: f32) -> vec2<f32> {
    let a = turn * TAU;
    return vec2<f32>(sin(a), -cos(a));
}

fn capsule(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> f32 {
    let v = b - a;
    let h = clamp(dot(p - a, v) / max(dot(v, v), 1e-6), 0.0, 1.0);
    return length(p - a - v * h) - mix(ra, rb, h);
}

// Where a pixel of the box is, how big it is there, and how far into the disc.
fn at(f: Frag) -> vec4<f32> {
    let size = vec2<f32>(aw_box.size);
    let p = params.area.xy + f.px / size * params.area.zw;
    let e = f.pixel * params.area.z / size.x;
    return vec4<f32>(p, e, clamp(0.5 - (length(p) - 1.0 + e * 0.5) / e, 0.0, 1.0));
}

// The nearest hour, bigger for 12, 3, 6 and 9.
fn hours_at(p: vec2<f32>) -> f32 {
    let hour = round(atan2(p.x, -p.y) / TAU * 12.0);
    let quarter = abs(hour - 3.0 * round(hour / 3.0)) < 0.5;
    return length(p - along(hour / 12.0) * 0.83) - select(0.021, 0.036, quarter);
}

fn hands_of(f: Frag) -> vec4<f32> {
    let here = at(f);
    let p = here.xy;
    if (here.w <= 0.0) { return vec4<f32>(0.0); }
    var hands = capsule(p, along(params.hour) * -0.02, along(params.hour) * 0.45, 0.058, 0.044);
    hands = blend(hands, capsule(p, along(params.minute) * -0.02, along(params.minute) * 0.69, 0.044, 0.032), 0.07);
    return vec4<f32>(params.ink.rgb, 1.0) * clamp(0.5 - min(hours_at(p), hands) / here.z, 0.0, 1.0) * here.w;
}

fn second_of(f: Frag) -> vec4<f32> {
    let here = at(f);
    let p = here.xy;
    let e = here.z;
    let head = along(params.second) * 0.83;
    let tail = along(params.second_tail) * 0.83;
    // On its way it stretches and its end thins, but it stays as big as it is at rest: a change
    // of size at every second shows as flicker.
    let stretched = smoothstep(0.0, 0.07, length(head - tail));
    let own = capsule(p, tail, head, 0.034 - 0.01 * stretched, 0.034);
    // Hours it touches join it, and take its colour as they do.
    let drop = blend(own, hours_at(p), 0.075);
    let share = smoothstep(0.075, -0.02, own);
    let wet = clamp(0.5 - drop / e, 0.0, 1.0);
    return vec4<f32>(params.accent.rgb, 1.0) * wet * max(share, clamp(0.5 - own / e, 0.0, 1.0)) * here.w;
}
