// A clear drop over one of several things in a bar: what is behind it comes through, with the bar a
// little thinner and bent where the drop ends to the left and the right. The lens curve is adapted from
// ShojiWM's island-refract.frag (MIT License, Copyright (c) 2026 bea4dev,
// https://github.com/bea4dev/ShojiWM). Lengths are logical pixels.

fn capsule(p: vec2<f32>, c: vec2<f32>, h: vec2<f32>) -> f32 {
    let r = min(h.x, h.y);
    let q = abs(p - c) - h + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn curl(t: f32, width: f32) -> f32 {
    let x = 1.0 - clamp(t / width, 0.0, 1.0);
    let e = 0.16;
    let top = sqrt(1.0 + e);
    return (top - sqrt(max(1.0 - x * x, 0.0) + e)) / (top - sqrt(e));
}

// The window's ground is see-through. How solid something is that is drawn on it.
fn solid(a: f32) -> f32 {
    return smoothstep(0.78, 0.98, a);
}

fn behind(p: vec2<f32>) -> vec4<f32> {
    let v = read0(p * aw_box.scale);
    return vec4<f32>(v.rgb + params.ground * (1.0 - v.a), v.a);
}

fn paint(f: Frag) -> vec4<f32> {
    let px = f.pixel / aw_box.scale;
    let p = f.px / aw_box.scale;
    let piece = params.piece;
    let r = min(piece.z, piece.w);
    let d = capsule(p, piece.xy, piece.zw);
    let clear = params.look.x;
    let dark = params.look.y;
    if (clear <= 0.0 || d > 9.0) { return vec4<f32>(0.0); }

    let e = capsule(p - vec2<f32>(0.0, 2.0), piece.xy, piece.zw);
    var shade = mix(0.12, 0.22, dark) * pow(smoothstep(7.0, -3.0, e), 1.6);
    shade = 1.0 - (1.0 - shade) * (1.0 - mix(0.12, 0.40, dark) * clamp(1.1 - d / 0.7, 0.0, 1.0));
    if (d >= px) { return vec4<f32>(0.0, 0.0, 0.0, shade * clear); }

    let t = max(-d, 0.0);
    let from_middle = p - piece.xy;
    let h = piece.zw - r;
    let away = from_middle - clamp(from_middle, -h, h);
    let n = away / max(length(away), 1e-4);
    // Words in the middle keep their size, and only what is above and below them gets closer.
    let y = abs(from_middle.y);
    let keep = params.bar.x;
    let gets = (params.bar.y - keep) / max(params.bar.y * params.bar.z - keep, 1.0);
    let far = keep + (y - keep) * gets;
    let seen = vec2<f32>(p.x, piece.y + sign(from_middle.y) * mix(y, select(y, far, y > keep), clear));
    let bend = vec2<f32>(n.x * abs(n.x) * curl(t, params.look.w) * params.look.z * clear, 0.0);
    let g = behind(seen - bend);
    var c = vec3<f32>(behind(seen - bend * 1.06).r, g.g, behind(seen - bend * 0.94).b);

    c += (vec3<f32>(1.0) - c) * mix(0.10, 0.02, dark) * solid(g.a);
    let up = clamp(from_middle.y / r, -1.0, 1.0);
    let line = clamp((0.10 + 0.22 * pow(abs(up), 2.0)) * clamp(1.4 - t / 0.8, 0.0, 1.0) * mix(2.2, 0.75, dark), 0.0, 1.0);

    // Where nothing but the see-through window is behind it, that stays as it is.
    let here = max(solid(g.a), solid(behind(p).a));
    let cover = clamp(0.5 - d / px, 0.0, 1.0);
    let inside = vec4<f32>(c * here, here);
    let lit = inside * (1.0 - line) + vec4<f32>(line);
    return (lit * cover + vec4<f32>(0.0, 0.0, 0.0, shade) * (1.0 - cover)) * clear;
}
