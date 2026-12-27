// The day as a ring of sky, the rows of the list, and the drops of water glass over them, which are the
// alarms. All that is behind the glass is known at every point, so it asks for the colour where the
// light comes from instead of reading what was drawn.
//
// The lens is that of water.wgsl, adapted from ShojiWM's island-refract.frag (MIT License,
// Copyright (c) 2026 bea4dev, https://github.com/bea4dev/ShojiWM), and the sky that of sky.wgsl. Lengths
// are logical pixels.

const TAU: f32 = 6.2831853;
/// Where the light comes from: above and a little from the left.
const LIGHT: vec2<f32> = vec2<f32>(-0.4512, -0.8924);
/// How far apart the stars are.
const CELL: f32 = 26.0;

fn hash(cell: vec2<i32>, n: u32) -> f32 {
    var h = (bitcast<u32>(cell.x) * 0x8da6b343u) ^ (bitcast<u32>(cell.y) * 0xd8163841u) ^ (n * 0xcb1ab31fu);
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return f32(h) / 4294967296.0;
}

fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn covers(d: f32) -> f32 {
    return clamp(0.5 - d * aw_box.scale, 0.0, 1.0);
}

fn piece(p: vec2<f32>, b: vec4<f32>, corner: f32) -> f32 {
    let s = min(b.z, b.w);
    let r = min(corner, s);
    let q = abs(p - b.xy) - b.zw + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn from_lab(c: vec3<f32>) -> vec3<f32> {
    let l = c.x + 0.3963377774 * c.y + 0.2158037573 * c.z;
    let m = c.x - 0.1055613458 * c.y - 0.0638541728 * c.z;
    let s = c.x - 0.0894841775 * c.y - 1.2914855480 * c.z;
    let k = vec3<f32>(l * l * l, m * m * m, s * s * s);
    let v = clamp(vec3<f32>(
        dot(k, vec3<f32>(4.0767416621, -3.3077115913, 0.2309699292)),
        dot(k, vec3<f32>(-1.2684380046, 2.6097574011, -0.3413193965)),
        dot(k, vec3<f32>(-0.0041960863, -0.7034186147, 1.7076147010)),
    ), vec3<f32>(0.0), vec3<f32>(1.0));
    return select(1.055 * pow(v, vec3<f32>(1.0 / 2.4)) - 0.055, v * 12.92, v <= vec3<f32>(0.0031308));
}

// The sky at a time of the day, from 0 to 1, this far down from its top.
fn air(when: f32, down: f32, stars: bool, p: vec2<f32>) -> vec3<f32> {
    let turn = params.sun.z + when * TAU;
    let height = degrees(asin(clamp(params.sun.x + params.sun.y * cos(turn), -1.0, 1.0)));
    let evening = clamp(0.5 + 0.8 * sin(turn), 0.0, 1.0);
    var n = 1;
    while (n < 8 && params.keys[n * 6].w < height) { n++; }
    let a = params.keys[(n - 1) * 6].w;
    let t = clamp((height - a) / (params.keys[n * 6].w - a), 0.0, 1.0);
    let y = clamp(down, 0.0, 1.0) * 5.0;
    let i = min(i32(y), 4);
    let u = y - f32(i);
    let low = (n - 1) * 6 + i;
    let morning = mix(mix(params.keys[low].xyz, params.keys[low + 1].xyz, u),
        mix(params.keys[low + 6].xyz, params.keys[low + 7].xyz, u), t);
    let late = mix(mix(params.keys[low + 54].xyz, params.keys[low + 55].xyz, u),
        mix(params.keys[low + 60].xyz, params.keys[low + 61].xyz, u), t);
    var c = from_lab(mix(morning, late, evening));
    // The bright stars come out first, as in sky.wgsl.
    let faintest = select(2.78 - 0.18 * height, -2.01 - 0.81 * height, height > -7.7);
    if (stars && faintest > 0.0) {
        let q = p / CELL;
        let cell = floor(q);
        let at = vec2<i32>(cell);
        if (hash(at, 4u) < 0.8) {
            let bright = clamp(-log(max(hash(at, 1u), 1e-4)) * 0.185, 0.0, 1.0);
            let middle = cell + 0.2 + 0.6 * vec2<f32>(hash(at, 2u), hash(at, 3u));
            let seen = clamp(faintest / 6.0 * 1.6 - (1.0 - bright) * 0.9, 0.0, 1.0);
            let much = covers(length(q - middle) * CELL - mix(0.5, 1.05, bright)) * seen * mix(0.45, 0.95, bright);
            c = mix(c, mix(vec3<f32>(0.80, 0.88, 1.0), vec3<f32>(1.0, 0.92, 0.82), hash(at, 5u)), much);
        }
    }
    return c;
}

// The window, the ring and the rows. Through the glass there are no stars: the lens would smear each
// one into a crumb.
fn drawn(p: vec2<f32>, stars: bool) -> vec4<f32> {
    // The ground is see-through.
    var c = vec4<f32>(0.0);
    let ring = params.ring;
    if (params.view.x < 1.0) {
        let v = p - ring.xy;
        let r = length(v);
        let d = abs(r - ring.z) - ring.w;
        if (d < 1.0) {
            let sky = air(fract(atan2(v.x, -v.y) / TAU + 0.5), (ring.z + ring.w - r) / (2.0 * ring.w), stars, p);
            c = mix(c, vec4<f32>(sky, 1.0), covers(d) * (1.0 - params.view.x));
        }
    }
    let rows = i32(params.view.w);
    for (var i = 0; i < rows; i++) {
        let b = params.rows[i];
        if (abs(p.y - b.y) > b.w + 1.0) { continue; }
        let s = params.states[i];
        // It comes in as it opens, and ends where the list is cut off. In the list there is a card only
        // for one that is open, picked or under the pointer.
        let seen = smoothstep(0.02, 0.2, s.z) * step(params.view.y, p.y);
        let card = max(max(s.y, s.w), 1.0 - smoothstep(0.75, 1.0, s.z));
        var k = mix(params.card, params.raised, s.y);
        k = mix(k, params.accent, 0.26 * s.w);
        // The groove that its drop slides in.
        let groove = piece(p, vec4<f32>(b.x + b.z - 50.0, b.y - b.w + 34.0, 30.0, 17.0), 17.0);
        c = mix(c, vec4<f32>(k, 1.0), covers(piece(p, b, params.shape.x)) * seen * card);
        k = mix(params.groove, params.accent, s.x);
        c = mix(c, vec4<f32>(k, 1.0), covers(groove) * smoothstep(0.75, 1.0, s.z) * seen);
    }
    return c;
}

fn behind(p: vec2<f32>, stars: bool) -> vec3<f32> {
    let c = drawn(p, stars);
    return c.rgb + params.ground * (1.0 - c.a);
}

fn shaded(c: vec4<f32>, much: f32) -> vec4<f32> {
    return vec4<f32>(c.rgb * (1.0 - much), 1.0 - (1.0 - c.a) * (1.0 - much));
}

fn field(p: vec2<f32>) -> f32 {
    var alone = 1e4;
    var d = 1e4;
    let count = i32(params.view.z);
    for (var i = 0; i < count; i++) {
        let b = params.drops[i];
        let e = length(p - b.xy) - b.z;
        let reach = params.inks[i].x;
        if (reach > 0.0) {
            d = select(blend(d, e, reach), e, d > 9e3);
        } else {
            alone = min(alone, e);
        }
    }
    return min(alone, d);
}

fn lens(t: f32, width: f32) -> f32 {
    let x = 1.0 - clamp(t / width, 0.0, 1.0);
    let e = clamp(params.lens.w / width, 0.0001, 0.5);
    let top = sqrt(1.0 + e);
    return (top - sqrt(max(1.0 - x * x, 0.0) + e)) / (top - sqrt(e));
}

fn paint(f: Frag) -> vec4<f32> {
    let px = 1.0 / aw_box.scale;
    let p = f.px / aw_box.scale + params.shape.yz;
    let theme = params.sun.w;
    let d = field(p);
    var c = drawn(p, true);
    let line = max(0.5, px);
    if (d < 40.0) {
        // A soft shadow keeps clear glass off what is behind it, and there is a dark line around it.
        c = shaded(c, mix(0.12, 0.20, theme) * pow(smoothstep(22.0, -8.0, field(p - vec2<f32>(0.0, 6.0))), 1.7));
        c = shaded(c, params.look.w * mix(0.10, 0.30, theme) * clamp((line - d) * aw_box.scale + 0.5, 0.0, 1.0));
    }
    let count = i32(params.view.z);
    if (d < px) {
        var thick = 0.0;
        var sum = 1e-6;
        for (var i = 0; i < count; i++) {
            let b = params.drops[i];
            let w = exp(-max(length(p - b.xy) - b.z, 0.0) / 6.0);
            thick += b.z * w;
            sum += w;
        }
        thick /= sum;
        let rim = params.lens.y;
        let t = max(-d, 0.0);
        let h = max(0.8, rim * 0.2);
        let g = vec2<f32>(field(p + vec2<f32>(h, 0.0)) - field(p - vec2<f32>(h, 0.0)),
            field(p + vec2<f32>(0.0, h)) - field(p - vec2<f32>(0.0, h))) / (2.0 * h);
        let size = length(g);
        let inward = -g / max(size, 1e-4);
        let width = clamp(thick, 1.0, rim);
        let thin = width / rim;
        let coherence = smoothstep(0.15, 0.85, size);
        let bend = lens(t, width);
        let reach = params.lens.x * min(170.0, thick * 2.3) * thin;
        let fringe = inward * coherence * lens(t, max(width * 0.5, 1.0)) * params.lens.z * thin;
        let s = p + inward * bend * coherence * reach;
        var v = vec3<f32>(behind(s - fringe, false).r, behind(s, false).g, behind(s + fringe, false).b);

        // As the glass of the buttons.
        let own = dot(v, vec3<f32>(0.2126, 0.7152, 0.0722));
        let need = 0.55 * mix(smoothstep(0.6, 0.1, own), smoothstep(0.4, 0.9, own), theme);
        let body = mix(vec3<f32>(0.985, 0.985, 0.99), vec3<f32>(0.055, 0.056, 0.064), theme);
        v = mix(v, body, 0.07 + need * 0.55);
        v += (vec3<f32>(1.0) - v) * mix(0.42, 0.12, theme) * (1.0 - need);
        v *= mix(vec3<f32>(1.0), mix(mix(params.pale, vec3<f32>(1.0), 0.12), mix(params.pale, params.deep, 0.4) * 0.9, theme), params.look.z);
        let light = dot(-inward, LIGHT);
        let glint = 0.12 + 0.88 * pow(max(light, 0.0), 1.5) + 0.5 * pow(max(-light, 0.0), 1.5);
        let shine = clamp(params.look.x * glint * coherence * (1.2 * exp(-t / 2.0) + 0.3 * bend), 0.0, 1.0);
        v = 1.0 - (1.0 - clamp(v, vec3<f32>(0.0), vec3<f32>(1.0))) * (1.0 - shine * vec3<f32>(0.94, 0.97, 1.0));
        let inside = clamp((line + d) * aw_box.scale + 0.5, 0.0, 1.0);
        v = mix(v, vec3<f32>(1.0), inside * (0.45 + 0.55 * abs(light)) * coherence * params.look.w * mix(0.60, 0.24, theme));
        c = mix(c, vec4<f32>(v, 1.0), covers(d));
    }
    // What is in the drops: the system colour where one rings within a day. In a row, where it lies on
    // that colour, the ground.
    if (d < 6.0) {
        for (var i = 0; i < count; i++) {
            let b = params.drops[i];
            let far = length(p - b.xy);
            let ink = params.inks[i];
            c = mix(c, vec4<f32>(mix(params.accent, params.on_accent, ink.y), 1.0), covers(far - b.w) * min(b.w, 1.0));
            // The line around one that is picked.
            c = mix(c, vec4<f32>(params.accent, 1.0), covers(abs(far - b.z - 3.5) - 1.25) * ink.z);
        }
    }
    // Without it the steps of the slow gradients show.
    c = vec4<f32>(c.rgb + (hash(f.ipx, 9u) - 0.5) / 255.0 * c.a, c.a);
    return select(c, c * melt(p.y, params.ends, params.much), p.y >= params.view.y);
}
