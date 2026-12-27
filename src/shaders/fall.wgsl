// The drop that falls out of the bar when something rings, with the thread that it hangs from and the two
// buttons that are pushed out of it. Lengths are logical pixels, and the lower edge of the bar is at the
// top.

fn blend(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

fn pill(p: vec2<f32>, b: vec4<f32>) -> f32 {
    let r = min(b.z, b.w);
    let q = abs(p - b.xy) - b.zw + r;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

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

fn thread(p: vec2<f32>) -> f32 {
    let long = max((params.drop.y + 10.0) * 0.5, params.thread);
    return pill(p, vec4<f32>(params.drop.x, params.drop.y - long, params.thread, long));
}

// All that hangs in one piece, from the thread down, or with the edge of the bar in place of that.
fn hangs(p: vec2<f32>, start: f32) -> f32 {
    let drop = params.drop;
    var d = start;
    d = blend(d, length(p - drop.xy) - drop.z, 46.0);
    if (params.one.z > 1.0) { d = blend(d, pill(p, params.one), 7.0); }
    if (params.two.z > 1.0) { d = blend(d, pill(p, params.two), 7.0); }
    return d;
}

fn field(p: vec2<f32>) -> f32 {
    return hangs(p, blend(p.y + 1.0, thread(p), 34.0));
}

fn paint(f: Frag) -> vec4<f32> {
    let p = f.px / aw_box.scale;
    let d = field(p);
    let drop = params.drop;
    // A shadow under what has left the bar.
    let below = p - vec2<f32>(0.0, 7.0);
    let away = max(hangs(below, thread(below)), 0.0);
    let shade = 0.42 * exp(-away / 13.0) * smoothstep(0.0, 22.0, p.y) * smoothstep(8.0, 40.0, drop.z);
    let cover = clamp(0.5 - d * aw_box.scale, 0.0, 1.0);
    if (cover <= 0.0) { return vec4<f32>(0.0, 0.0, 0.0, shade); }
    let e = 0.8;
    let g = vec2<f32>(
        field(p + vec2<f32>(e, 0.0)) - field(p - vec2<f32>(e, 0.0)),
        field(p + vec2<f32>(0.0, e)) - field(p - vec2<f32>(0.0, e)),
    ) / (2.0 * e);
    let q = (p - drop.xy) / max(drop.z, 1.0);
    let l = length(q);
    let r2 = min(l * l, 1.0);
    // The drop shows its sky wide in the middle and narrow at the rim, and the right way up.
    let y = clamp(0.5 + 0.5 * q.y * mix(0.62, 1.0, r2), 0.0, 1.0) * 5.0;
    let i = min(i32(y), 4);
    var c = from_lab(mix(params.sky[i].xyz, params.sky[i + 1].xyz, y - f32(i)));
    let cell = vec2<i32>(floor(p / 15.0));
    let star = vec2<f32>(cell) + 0.2 + 0.6 * vec2<f32>(hash(cell, 1u), hash(cell, 2u));
    let there = step(0.45, hash(cell, 3u)) * clamp(drop.w / 3.0, 0.0, 1.0);
    c += vec3<f32>(clamp(1.1 - length(p / 15.0 - star) * 15.0, 0.0, 1.0) * there * 0.75);
    c *= mix(1.04, 0.68, r2 * r2);
    c += (1.0 - c) * 0.42 * pow(max(dot(q, vec2<f32>(0.42, 0.9)), 0.0), 4.0) * smoothstep(1.04, 0.84, l);
    c = mix(params.bar, c, smoothstep(1.42, 0.9, l));
    let a = pill(p, params.one);
    let b = pill(p, params.two);
    let out = l * drop.z - drop.z;
    if (params.one.z > 1.0) {
        let both = params.two.z > 1.0;
        let near = select(a, min(a, b), both);
        let glass = mix(params.pale, params.dark, select(0.0, smoothstep(-1.5, 1.5, a - b), both));
        c = mix(c, glass, smoothstep(3.0, -3.0, near - max(out, 0.0)) * smoothstep(-4.0, 6.0, out));
    }
    let light = dot(normalize(g + vec2<f32>(1e-5)), vec2<f32>(-0.4512, -0.8924));
    let t = max(-d, 0.0);
    let rim = 0.13 * exp(-t / 2.4) + 0.3 * clamp(1.0 - t * aw_box.scale / 1.4, 0.0, 1.0);
    c += (1.0 - c) * rim * (0.35 + 0.65 * abs(light)) * smoothstep(2.0, 22.0, p.y);
    return vec4<f32>(c * cover, cover + shade * (1.0 - cover));
}
