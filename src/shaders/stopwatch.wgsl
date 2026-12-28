// The stopwatch in three layers: the window with a lamp behind the glass, over the laps the dial of water
// glass, and over that the drop that glides round its rim, with those that come off it and go back into
// it. Only the last one is drawn with every frame, and it is small most of the time. The first layer is known at every point, so the glass asks for the colour
// where the light comes from. Only what laps are under it, `seen` has to read from the window; that is
// added in `stopwatch.rs`, as is `paint`.
//
// The lens is that of water.wgsl, adapted from ShojiWM's island-refract.frag (MIT License,
// Copyright (c) 2026 bea4dev, https://github.com/bea4dev/ShojiWM). Lengths are logical pixels.

const TAU: f32 = 6.2831853;
/// Where the light comes from: above and a little from the left.
const LIGHT: vec2<f32> = vec2<f32>(-0.4512, -0.8924);
/// How far out the marks and the drop are, in parts of the radius.
const RIM: f32 = 0.89;

fn hash(cell: vec2<i32>) -> f32 {
    var h = (bitcast<u32>(cell.x) * 0x8da6b343u) ^ (bitcast<u32>(cell.y) * 0xd8163841u);
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return f32(h) / 4294967296.0;
}

fn along(a: f32) -> vec2<f32> {
    return vec2<f32>(sin(a), -cos(a));
}

fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn lens(t: f32, width: f32) -> f32 {
    let x = 1.0 - clamp(t / width, 0.0, 1.0);
    let e = clamp(params.lens.w / width, 0.0001, 0.5);
    let top = sqrt(1.0 + e);
    return (top - sqrt(max(1.0 - x * x, 0.0) + e)) / (top - sqrt(e));
}

// The light of the lamp on the side of the running drop, and how much of it there is.
fn lamp(p: vec2<f32>) -> vec4<f32> {
    let r = params.dial.z;
    let d = length(p - params.dial.xy - along(params.dial.w) * r * 0.8) / r;
    let near = exp(-d * d * 3.6);
    let much = params.run.z * (near * 0.62 + exp(-d * 1.75) * 0.30);
    let dark = vec4<f32>(mix(params.deep, params.pale, mix(0.18, 0.5, near)), much * 0.82);
    return mix(dark, vec4<f32>(mix(params.pale, vec3<f32>(1.0), 0.12), much * 0.95), params.look.w);
}

// The window with that.
fn room(p: vec2<f32>) -> vec3<f32> {
    let light = lamp(p);
    return mix(params.ground, light.rgb, light.a);
}

// A drop with a thinner end. Where the ends are too close for that, the big one covers the small one.
fn drop(p: vec2<f32>, from_to: vec4<f32>, ra: f32, rb: f32) -> f32 {
    let v = from_to.zw - from_to.xy;
    let q = p - from_to.xy;
    let l = length(v);
    if (l <= ra - rb + 0.01) { return length(q) - ra; }
    let n = v / l;
    let b = (ra - rb) / l;
    let a = sqrt(max(1.0 - b * b, 0.0));
    let s = vec2<f32>(abs(q.x * n.y - q.y * n.x), dot(q, n));
    let k = dot(s, vec2<f32>(-b, a));
    if (k < 0.0) { return length(s) - ra; }
    if (k > a * l) { return length(s - vec2<f32>(0.0, l)) - rb; }
    return dot(s, vec2<f32>(a, b)) - ra;
}

fn over(under: vec4<f32>, c: vec3<f32>, a: f32) -> vec4<f32> {
    return under * (1.0 - a) + vec4<f32>(c, 1.0) * a;
}

// Without it the steps of the slow glow show.
fn grain(f: Frag) -> f32 {
    return (hash(f.ipx) - 0.5) / 200.0;
}

fn floor_of(f: Frag) -> vec4<f32> {
    // Only the light: the ground is see-through.
    let light = lamp(f.px / aw_box.scale + params.origin);
    let a = clamp(light.a + grain(f), 0.0, 1.0);
    return vec4<f32>(light.rgb * a, a);
}

// How much there is of the marks for the sixty seconds, bigger at each five, this far from the middle.
fn marks(v: vec2<f32>) -> f32 {
    let r = params.dial.z;
    let n = round(atan2(v.x, -v.y) / TAU * 60.0);
    let five = abs(n - 5.0 * round(n / 5.0)) < 0.5;
    let d = length(v - along(n / 60.0 * TAU) * r * RIM) - max(r * select(0.0052, 0.0135, five), 0.6);
    return clamp(0.5 - d * aw_box.scale, 0.0, 1.0) * select(0.42, 0.92, five);
}

fn marks_of(f: Frag) -> vec4<f32> {
    let a = marks(f.px / aw_box.scale + params.origin - params.dial.xy);
    return vec4<f32>(params.ink, 1.0) * a;
}

fn dial_of(f: Frag) -> vec4<f32> {
    let scale = aw_box.scale;
    let px = 1.0 / scale;
    let p = f.px / scale + params.origin;
    let r = params.dial.z;
    let pale = params.look.w;
    let v = p - params.dial.xy;
    let len = max(length(v), 1e-4);
    let d = len - r;
    let outward = v / len;
    let light = dot(outward, LIGHT);
    var c = vec4<f32>(0.0);

    if (d > -px && d < 50.0) {
        // A soft shadow under the glass, and the dark half of the line around it.
        let under = length(v - vec2<f32>(0.0, 10.0)) - r;
        var left = 1.0 - mix(0.30, 0.10, pale) * pow(smoothstep(34.0, -10.0, under), 1.7);
        left *= 1.0 - mix(0.5, 0.2, abs(light)) * mix(1.0, 0.35, pale) * params.look.z * clamp((max(0.5, px) - d) * scale + 0.5, 0.0, 1.0);
        c.a = 1.0 - left;
    }
    if (d < px) {
        let t = max(-d, 0.0);
        let width = params.lens.y;
        // The glass is clear at its edge and milky in the middle, for the numbers.
        let milk = smoothstep(width * 0.5, width * 1.5, t);
        var g: vec3<f32>;
        if (t < width) {
            let fringe = outward * lens(t, width * 0.5) * params.lens.z;
            let s = p - outward * lens(t, width) * params.lens.x;
            g = vec3<f32>(seen(s + fringe, milk).r, seen(s, milk).g, seen(s - fringe, milk).b);
        } else {
            g = seen(p, milk);
        }
        g += (vec3<f32>(1.0) - g) * mix(0.11, 0.42, pale);
        let glint = 0.12 + 0.88 * pow(max(light, 0.0), 1.5) + 0.5 * pow(max(-light, 0.0), 1.5);
        let shine = clamp(params.look.x * glint * (1.2 * exp(-t / 2.0) + 0.3 * lens(t, width)), 0.0, 1.0);
        g = 1.0 - (1.0 - clamp(g, vec3<f32>(0.0), vec3<f32>(1.0))) * (1.0 - shine * vec3<f32>(0.94, 0.97, 1.0));
        let inside = clamp((max(0.5, px) + d) * scale + 0.5, 0.0, 1.0);
        g = mix(g, vec3<f32>(1.0), inside * mix(0.12, 0.6, light * light) * mix(0.75, 0.9, pale) * params.look.z);

        g = mix(g, params.ink, marks(v));
        c = over(c, g + grain(f), clamp(0.5 - d * scale, 0.0, 1.0));
    }

    return c;
}

// The running drop and those that come off it and go back into it.
fn drops_of(f: Frag) -> vec4<f32> {
    let scale = aw_box.scale;
    let p = f.px / scale + params.origin;
    let r = params.dial.z;
    let pale = params.look.w;
    let v = p - params.dial.xy;
    let len = length(v);
    // The running drop. Its tail is a row of cones along the rim, so a point grows out of the round
    // drop as it gets longer.
    let own = r * params.run.w;
    let rim = r * RIM;
    let turn = params.run.x;
    var wet = length(v - along(turn) * rim) - own;
    if (abs(params.run.y) > 0.001 && abs(len - rim) < own * 2.0) {
        var start = along(turn) * rim;
        var thick = own;
        for (var i = 1; i <= 6; i++) {
            let u = f32(i) / 6.0;
            let to = along(turn - params.run.y * u) * rim;
            let thin = own * mix(0.08, 1.0, pow(1.0 - u, 1.35));
            wet = min(wet, drop(v, vec4<f32>(start, to), thick, thin));
            start = to;
            thick = thin;
        }
    }
    for (var i = 0; i < 16; i++) {
        let size = params.sizes[i];
        if (size.x <= 0.0) { break; }
        wet = blend(wet, drop(p, params.drops[i], size.x, size.y), r * 0.1);
    }
    let up = clamp(-wet / max(own, 1.0), 0.0, 1.0);
    let water = mix(params.wet, vec3<f32>(1.0), mix(0.30, 0.10, pale) * up);
    return vec4<f32>(water, 1.0) * clamp(0.5 - wet * scale, 0.0, 1.0);
}
