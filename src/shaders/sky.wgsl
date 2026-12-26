// The sky behind a clock, and the clock's disc as water glass over it. The sky is known at every
// point, so the glass asks for its colour where the light comes from instead of reading what was
// drawn, and nothing has to be drawn twice.
//
// The lens is that of water.wgsl, adapted from ShojiWM's island-refract.frag (MIT License,
// Copyright (c) 2026 bea4dev, https://github.com/bea4dev/ShojiWM). Lengths are logical pixels.

/// How far apart the stars are, how far the light around one goes, and how faint the faintest is.
const CELL: f32 = 30.0;
const HALO: f32 = 6.0;
const DIMMEST: f32 = 5.0;

fn hash(cell: vec2<i32>, n: u32) -> f32 {
    var h = (bitcast<u32>(cell.x) * 0x8da6b343u) ^ (bitcast<u32>(cell.y) * 0xd8163841u) ^ (n * 0xcb1ab31fu);
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return f32(h) / 4294967296.0;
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

fn air(y: f32) -> vec3<f32> {
    let t = clamp((y + params.air.x) / params.air.y, 0.0, 1.0) * 5.0;
    let i = min(i32(t), 4);
    return from_lab(mix(params.colours[i].xyz, params.colours[i + 1].xyz, t - f32(i)));
}

// Stars are scattered over a grid that turns around the clock: at most one in each cell, and never
// so close to its edge that it reaches into the next one.
fn stars(p: vec2<f32>) -> vec4<f32> {
    let grain = params.clock.w;
    let v = p - params.clock.xy;
    let q = vec2<f32>(v.x * params.turn.x + v.y * params.turn.y, v.y * params.turn.x - v.x * params.turn.y)
        / (CELL * grain);
    let cell = floor(q);
    let n = vec2<i32>(cell);
    if (hash(n, 4u) > 0.8) { return vec4<f32>(0.0); }
    // Few are bright and many faint.
    let magnitude = DIMMEST + log2(max(hash(n, 1u), 1e-4)) * 0.30103 * 1.7;
    let seen = clamp((params.air.z - magnitude) / 1.2, 0.0, 1.0);
    if (seen <= 0.0) { return vec4<f32>(0.0); }
    let at = cell + 0.2 + 0.6 * vec2<f32>(hash(n, 2u), hash(n, 3u));
    let bright = clamp((DIMMEST - magnitude) / 4.0, 0.0, 1.0);
    let far = length(q - at) * CELL * grain;
    let cover = clamp(0.5 + (mix(0.55, 1.05, bright) * grain - far) * aw_box.scale, 0.0, 1.0);
    let glow = 0.12 * bright * pow(max(1.0 - far / (HALO * grain), 0.0), 1.5);
    let tint = mix(vec3<f32>(0.80, 0.88, 1.0), vec3<f32>(1.0, 0.92, 0.82), hash(n, 5u));
    return vec4<f32>(tint, seen * max(cover * mix(0.4, 0.95, bright), glow));
}

fn sky(p: vec2<f32>, strength: f32) -> vec3<f32> {
    let c = air(p.y);
    if (params.air.z <= 0.0) { return c; }
    let s = stars(p);
    return mix(c, s.rgb, s.a * strength);
}

fn lens(t: f32, width: f32) -> f32 {
    let x = 1.0 - clamp(t / width, 0.0, 1.0);
    let e = clamp(params.lens.w / width, 0.0001, 0.5);
    let top = sqrt(1.0 + e);
    return (top - sqrt(max(1.0 - x * x, 0.0) + e)) / (top - sqrt(e));
}

/// Where the light comes from: above and a little from the left.
const LIGHT: vec2<f32> = vec2<f32>(-0.4512, -0.8924);

fn paint(f: Frag) -> vec4<f32> {
    let scale = aw_box.scale;
    let px = 1.0 / scale;
    let p = f.px / scale;
    let radius = params.clock.z;
    let v = p - params.clock.xy;
    let d = length(v) - radius;
    let outward = v / max(length(v), 1e-4);
    let light = dot(outward, LIGHT);
    let pale = params.look.w;
    var c = vec3<f32>(0.0);

    if (d > -px) {
        c = sky(p, 1.0);
    }
    if (d > -px && radius > 0.0) {
        // A soft shadow under the glass, and the dark half of the line around it.
        let under = length(v - vec2<f32>(0.0, 6.0)) - radius;
        c *= 1.0 - mix(0.2, 0.12, pale) * pow(smoothstep(22.0, -8.0, under), 1.7);
        c *= 1.0 - mix(0.55, 0.2, abs(light)) * mix(1.0, 0.5, pale) * params.look.z * clamp((max(0.5, px) - d) * scale + 0.5, 0.0, 1.0);
    }
    if (d < px && radius > 0.0) {
        let t = max(-d, 0.0);
        let width = params.lens.y;
        var g = vec3<f32>(0.0);
        if (t < width) {
            // Two samples across a pixel, as the bend is steep right at the edge.
            let fringe = outward * lens(t, width * 0.5) * params.lens.z;
            for (var i = 0; i < 2; i++) {
                let q = (f32(i) - 0.5) * 0.5 * px;
                let s = p - outward * (q + lens(t + q, width) * params.lens.x);
                g += 0.5 * vec3<f32>(sky(s + fringe, 0.6).r, sky(s, 0.6).g, sky(s - fringe, 0.6).b);
            }
        } else {
            g = sky(p, 0.6);
        }
        // As the glass of the buttons where what is behind it is dark: it catches a little light,
        // and takes a hint of the system colour.
        g = mix(g, vec3<f32>(0.055, 0.056, 0.064), 0.04 * (1.0 - pale));
        g += (vec3<f32>(1.0) - g) * mix(0.125, 0.36, pale);
        g *= mix(vec3<f32>(1.0), mix(params.pale, params.deep, 0.4) * mix(0.9, 1.1, pale), 0.5 * params.look.y);

        let glint = 0.12 + 0.88 * pow(max(light, 0.0), 1.5) + 0.5 * pow(max(-light, 0.0), 1.5);
        let shine = clamp(params.look.x * glint * (1.2 * exp(-t / 2.0) + 0.3 * lens(t, width)), 0.0, 1.0);
        g = 1.0 - (1.0 - clamp(g, vec3<f32>(0.0), vec3<f32>(1.0))) * (1.0 - shine * vec3<f32>(0.94, 0.97, 1.0));
        let inside = clamp((max(0.5, px) + d) * scale + 0.5, 0.0, 1.0);
        g = mix(g, vec3<f32>(1.0), inside * mix(0.12, 0.6, light * light) * params.look.z);
        c = mix(c, g, clamp(0.5 - d * scale, 0.0, 1.0));
    }

    c = mix(c, vec3<f32>(1.0 - pale), params.air.w);
    // Too fine to see, but without it the steps of a slow gradient show.
    c += (hash(f.ipx, 9u) - 0.5) / 255.0;
    return vec4<f32>(c, 1.0);
}
