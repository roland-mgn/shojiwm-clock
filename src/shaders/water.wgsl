// The window's ground is see-through, and what is behind that only ShojiWM sees. Glass is solid, so the
// ground is filled in where it reads that.
fn filled(v: vec4<f32>) -> vec3<f32> {
    return v.rgb + params.ground * (1.0 - v.a);
}

// Water glass over what the window has already drawn. The lens is adapted from ShojiWM's
// island-refract.frag (MIT License, Copyright (c) 2026 bea4dev, https://github.com/bea4dev/ShojiWM):
// the shapes are known here, so their distance is computed, and the bend may be longer than the
// edge is wide. Lengths are logical pixels.
//
// `sharp` is what is behind, with a little blur, and `soft` the same with a lot of it. They are added in
// `controls.rs`, as is `paint`.

fn aw2_luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn blend(a: f32, b: f32, k: f32) -> f32 {
    if (k < 0.01) { return min(a, b); }
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

// Big pieces get continuous corners, pills stay round.
fn piece(p: vec2<f32>, i: i32) -> f32 {
    let b = params.pieces[i];
    let own = params.inks[i].z;
    let s = min(b.z, b.w);
    let r = min(select(params.shape.x, own, own > 0.0), s);
    let q = abs(p - b.xy) - b.zw + r;
    let m = max(q, vec2<f32>(0.0));
    let n = mix(2.6, 2.0, smoothstep(0.5, 0.95, r / max(s, 1.0)));
    var l = max(m.x, m.y);
    if (m.x > 0.0 && m.y > 0.0) { l = pow(pow(m.x, n) + pow(m.y, n), 1.0 / n); }
    return min(max(q.x, q.y), 0.0) + l - r;
}

// Pieces on their way out of another one reach for it, but together they are never thicker than the
// thickest of them: what would bulge is cut at the line they all share. So they stay one even band
// until they part, and only the neck between them gets thin. The first two pieces are on their own.
fn field(p: vec2<f32>) -> f32 {
    var alone = 1e4;
    var d = 1e4;
    var half = 0.0;
    var reach = 0.0;
    for (var i = 0; i < 6; i++) {
        if (params.pieces[i].w <= 0.5) { continue; }
        let e = piece(p, i);
        if (i < 2) {
            alone = min(alone, e);
        } else {
            let k = params.inks[i].y;
            d = blend(d, e, k);
            half = max(half, params.pieces[i].w);
            reach = max(reach, k);
        }
    }
    if (reach > 0.01) { d = max(d, abs(p.y - params.shape.y) - half); }
    return min(alone, d);
}

fn lens(t: f32, width: f32) -> f32 {
    let x = 1.0 - clamp(t / width, 0.0, 1.0);
    let e = clamp(params.lens.w / width, 0.0001, 0.5);
    let top = sqrt(1.0 + e);
    return (top - sqrt(max(1.0 - x * x, 0.0) + e)) / (top - sqrt(e));
}

fn smooth_lens(t: f32, width: f32, px: f32) -> f32 {
    return 0.25 * (lens(t - 0.375 * px, width) + lens(t - 0.125 * px, width)
        + lens(t + 0.125 * px, width) + lens(t + 0.375 * px, width));
}

fn behind(p: vec2<f32>) -> vec3<f32> {
    return sharp(p * aw_box.scale);
}

fn glass(f: Frag) -> vec4<f32> {
    let scale = aw_box.scale;
    let px = 1.0 / scale;
    let p = f.px / scale;
    let d = field(p);

    // How thick the glass is here, and whether what is written on it is light.
    var thick = 0.0;
    var theme = 0.0;
    var milk = 0.0;
    var tint = vec4<f32>(0.0);
    var sum = 1e-6;
    var wet = 1e-6;
    for (var i = 0; i < 6; i++) {
        if (params.pieces[i].w > 0.5) {
            let w = exp(-max(piece(p, i), 0.0) / 6.0);
            let own = params.inks[i].z;
            thick += min(min(params.pieces[i].z, params.pieces[i].w), select(1e4, own, own > 0.0)) * w;
            theme += params.inks[i].x * w;
            milk += params.inks[i].w * w;
            // Colours meet in a neck, but stay out of the next piece.
            let near = exp(-max(piece(p, i), 0.0) / 1.6);
            tint += params.tints[i] * near;
            wet += near;
            sum += w;
        }
    }
    thick /= sum;
    theme /= sum;
    milk /= sum;
    tint /= wet;

    // A soft shadow keeps clear glass off what is behind it. That of a sheet is wider.
    var shade = 0.0;
    let far = mix(22.0, 44.0, milk);
    if (d > -1.0 && d < far + 14.0) {
        let e = field(p - vec2<f32>(0.0, mix(6.0, 14.0, milk)));
        shade = mix(mix(0.08, 0.20, theme), mix(0.20, 0.40, theme), milk) * pow(smoothstep(far, -8.0, e), 1.7);
    }
    // The line around it: a dark one outside, and further down a light one inside. Half a pixel
    // wide, or one of the screen where that is more.
    let line = max(0.5, px);
    let outside = clamp((line - d) * scale + 0.5, 0.0, 1.0);
    shade = 1.0 - (1.0 - shade) * (1.0 - outside * params.look.w * mix(0.07, 0.30, theme));
    if (d > line + 0.5 * px) { return vec4<f32>(0.0, 0.0, 0.0, shade); }

    let rim = params.lens.y;
    let t = max(-d, 0.0);
    // The direction comes from a wide step, so the bend turns smoothly around tight corners.
    let h = max(0.8, rim * 0.2);
    let g = vec2<f32>(field(p + vec2<f32>(h, 0.0)) - field(p - vec2<f32>(h, 0.0)),
        field(p + vec2<f32>(0.0, h)) - field(p - vec2<f32>(0.0, h))) / (2.0 * h);
    let size = length(g);
    let inward = -g / max(size, 1e-4);
    let width = clamp(thick, 1.0, rim);
    let thin = width / rim;
    // Opposing sides cancel at a neck: ease off there instead of flipping over.
    let coherence = smoothstep(0.15, 0.85, size);
    let profile = smooth_lens(t, width, px);
    let reach = params.lens.x * min(170.0, thick * 2.3) * thin;
    let fringe = inward * coherence * smooth_lens(t, max(width * 0.5, 1.0), px) * params.lens.z * thin;
    var c = vec3<f32>(0.0);
    for (var i = 0; i < 2; i++) {
        let q = (f32(i) - 0.5) * 0.5 * px;
        let s = p + inward * (q + smooth_lens(t + q, width, px) * coherence * reach);
        c += 0.5 * vec3<f32>(behind(s - fringe).r, behind(s).g, behind(s + fringe).b);
    }

    // As clear as what is written on it allows, with a hint of the system colour.
    let around = aw2_luma(soft(f.px));
    let own = aw2_luma(c);
    let k = params.look.z;
    let frost = params.look.y;
    let away = mix(smoothstep(0.9, 0.35, around), smoothstep(0.16, 0.6, around), theme);
    let near = mix(smoothstep(0.6, 0.1, own), smoothstep(0.4, 0.9, own), theme);
    let need = max(away, 0.55 * near);
    c = mix(vec3<f32>(own), c, 1.0 + 0.3 * frost);
    let body = mix(vec3<f32>(0.985, 0.985, 0.99), vec3<f32>(0.055, 0.056, 0.064), theme);
    c = mix(c, body, (mix(0.06, 0.36, frost) + need * 0.55) * (1.0 - 0.55 * k * k));
    // Over the solid main section clear glass would not show, so it catches a little light.
    c += (vec3<f32>(1.0) - c) * mix(0.55, 0.12, theme) * (1.0 - need);
    c *= mix(vec3<f32>(1.0), mix(mix(params.pale, vec3<f32>(1.0), 0.12), mix(params.pale, params.deep, 0.4) * 0.9, theme), k);
    c = mix(c, mix(mix(params.pale, vec3<f32>(1.0), 0.45), params.deep * 0.74, theme), k * mix(0.42, 0.78 * k, theme));

    // Coloured glass. The colour comes with how much of it there is.
    c = c * (1.0 - tint.a) + tint.rgb;

    // Milky glass hides what is behind it, all but its colours.
    c = mix(c, mix(soft(f.px), params.sheet.rgb, params.sheet.w), milk);

    // Light from the upper left catches the rim that faces it, and the opposite one more weakly.
    let light = dot(-inward, normalize(vec2<f32>(-0.45, -0.89)));
    let glint = 0.12 + 0.88 * pow(max(light, 0.0), 1.5) + 0.5 * pow(max(-light, 0.0), 1.5);
    let shine = clamp(params.look.x * glint * coherence * (1.2 * exp(-t / 2.0) + 0.3 * profile), 0.0, 1.0);
    c = 1.0 - (1.0 - clamp(c, vec3<f32>(0.0), vec3<f32>(1.0))) * (1.0 - shine * vec3<f32>(0.94, 0.97, 1.0));

    // The light line is brightest where the light falls on it and where it comes out again.
    let inside = clamp((line + d) * scale + 0.5, 0.0, 1.0);
    let lit = 0.45 + 0.55 * abs(light);
    c = mix(c, vec3<f32>(1.0), inside * lit * coherence * params.look.w * mix(0.60, 0.24, theme));

    let cover = clamp(0.5 - d * scale, 0.0, 1.0);
    return vec4<f32>(c * cover, cover + (1.0 - cover) * shade);
}
