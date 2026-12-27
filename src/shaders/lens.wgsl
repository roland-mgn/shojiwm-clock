// The drop of water that a toggle and a slider are held by, with the track it is on. Both are drawn
// here, so that the drop bends the track itself and shows it nowhere unbent, also on a panel that can
// be seen through. The lens curve is adapted from ShojiWM's island-refract.frag (MIT License,
// Copyright (c) 2026 bea4dev, https://github.com/bea4dev/ShojiWM). Lengths are logical pixels.
//
// shortcut: only the track is bent. A control on a picture would need `Image::backdrop()` as well.

fn capsule(p: vec2<f32>, c: vec2<f32>, h: vec2<f32>) -> f32 {
    let r = min(h.x, h.y);
    let q = abs(p - c) - h + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn track(p: vec2<f32>, px: f32) -> vec4<f32> {
    let bar = params.bar;
    let wide = 0.5 * (bar.y - bar.x);
    let d = capsule(p, vec2<f32>(bar.x + wide, bar.z), vec2<f32>(wide, bar.w));
    let lit = clamp((params.more.x - p.x) / px + 0.5, 0.0, 1.0);
    var c = mix(params.off, params.on, lit);
    let marks = params.more.y;
    if (marks > 1.5) {
        let inset = params.more.w;
        let gap = (bar.y - bar.x - 2.0 * inset) / (marks - 1.0);
        let n = clamp(round((p.x - bar.x - inset) / gap), 0.0, marks - 1.0);
        let at = vec2<f32>(bar.x + inset + n * gap, bar.z);
        let m = mix(params.dots, vec4<f32>(0.8), lit) * clamp(0.5 - (length(p - at) - bar.w * 0.5) / px, 0.0, 1.0);
        c = c * (1.0 - m.a) + m;
    }
    return c * clamp(0.5 - d / px, 0.0, 1.0);
}

fn curl(t: f32, width: f32) -> f32 {
    let x = 1.0 - clamp(t / width, 0.0, 1.0);
    let e = 0.16;
    let top = sqrt(1.0 + e);
    return (top - sqrt(max(1.0 - x * x, 0.0) + e)) / (top - sqrt(e));
}

// From the line that runs along the middle of the drop to p.
fn outward(p: vec2<f32>, r: f32) -> vec2<f32> {
    let from_middle = p - params.piece.xy;
    let h = params.piece.zw - r;
    return from_middle - clamp(from_middle, -h, h);
}

// Where the light that comes out at p was before the drop bent it.
fn through(p: vec2<f32>, r: f32) -> vec2<f32> {
    let look = params.look;
    let away = outward(p, r);
    let l = length(away);
    let q = params.piece.xy + (p - params.piece.xy) / mix(1.0, look.y, look.x);
    return q - away / max(l, 1e-4) * curl(r - l, look.w) * look.z * look.x;
}

fn paint(f: Frag) -> vec4<f32> {
    let px = f.pixel / aw_box.scale;
    let p = f.px / aw_box.scale + params.room.xy;
    let piece = params.piece;
    let r = min(piece.z, piece.w);
    let d = capsule(p, piece.xy, piece.zw);
    let clear = params.look.x;
    let dark = params.more.z;
    var c = track(p, px);
    let bare = 1.0 - min(c.a * 8.0, 1.0);

    // A soft shadow, and a thin dark line right around the held drop.
    let e = capsule(p - vec2<f32>(0.0, 2.0), piece.xy, piece.zw);
    var shade = mix(params.room.z, params.room.w, clear) * pow(smoothstep(7.0, -3.0, e), 1.6);
    shade = 1.0 - (1.0 - shade) * (1.0 - clear * mix(0.22, 0.44, dark) * clamp(1.1 - d / 0.7, 0.0, 1.0));
    c = vec4<f32>(c.rgb * (1.0 - shade), 1.0 - (1.0 - c.a) * (1.0 - shade));
    if (d >= px) { return c; }

    var l = vec4<f32>(0.0);
    if (clear > 0.0) {
        l += track(through(p + vec2<f32>(-0.375, -0.375) * px, r), px * 1.2);
        l += track(through(p + vec2<f32>(-0.125, 0.125) * px, r), px * 1.2);
        l += track(through(p + vec2<f32>(0.125, -0.125) * px, r), px * 1.2);
        l += track(through(p + vec2<f32>(0.375, 0.375) * px, r), px * 1.2);
        l *= 0.25;
    }
    let t = max(-d, 0.0);
    // What the rim bends in from the track beside it stays faint, or it looks like a border.
    l *= 1.0 - 0.7 * bare * (1.0 - smoothstep(0.0, 0.16 * r, t));

    // The rim shades the colours in the glass from the top left. Empty glass has none to shade.
    let n = outward(p, r) / r;
    let deep = t / (0.574 * r);
    let lee = (0.72 * max(-n.y, 0.0) + 0.30 * max(-n.x, 0.0)) / (length(n) + 0.15) * exp(-deep * deep);
    l = vec4<f32>(l.rgb * (1.0 - 0.305 * (1.0 - exp(-lee / 0.2))), l.a);

    // Light in the body of the glass, in the colour under it. There is none at the edge, and a
    // little more of it falls into the shade.
    let lamp = mix(params.on, params.off, smoothstep(-14.0, 14.0, p.x - params.more.x));
    let glow = lamp.a * smoothstep(0.04 * r, 0.5 * r, t)
        * (0.09 + 0.05 * clamp(n.x * 0.5 + n.y, 0.0, 1.0) + 0.10 * min(lee, 1.0));
    let hue = mix(lamp.rgb / max(lamp.a, 1e-3), vec3<f32>(1.0), 0.35);
    l = l * (1.0 - glow) + vec4<f32>(hue, 1.0) * glow;
    let white = 0.07 + 0.06 * exp(-t / 2.5);
    l = l * (1.0 - white) + white;

    // The line of light: at the top and the bottom, gone at the sides.
    let up = clamp((p.y - piece.y) / r, -1.0, 1.0);
    let line = clamp(select(0.42, 0.32, up < 0.0) * pow(abs(up), 3.0) * clamp(1.4 - t / 0.8, 0.0, 1.0)
        * mix(1.6, 1.0, dark), 0.0, 1.0);
    l = l * (1.0 - line) + line;
    l = mix(vec4<f32>(1.0), l, clear);
    return mix(c, l, clamp(0.5 - d / px, 0.0, 1.0));
}
