// Frosted glass over what the window has already drawn: the bar at the bottom of a narrow window.
// The sidebar has the same glass from ShojiWM (`clock-glass.frag` in roland-mgn/Linux), as only that
// sees what is behind the window. The lens is adapted from ShojiWM's island-refract.frag (MIT
// License, Copyright (c) 2026 bea4dev, https://github.com/bea4dev/ShojiWM).
// Lengths are logical pixels.
//
// Inputs: what is behind with the blur of the glass, and with so much that only its light is left.

fn aw2_luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn hash12(p: vec2<f32>) -> f32 {
    var p3 = fract(p.xyx * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

/// The distance to a capsule.
fn field(p: vec2<f32>) -> f32 {
    let b = params.place;
    let r = min(b.z, b.w);
    let q = abs(p - b.xy) - b.zw + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn lens(t: f32, width: f32) -> f32 {
    let x = 1.0 - clamp(t / width, 0.0, 1.0);
    let e = clamp(params.lens.w / width, 0.0001, 0.5);
    let top = sqrt(1.0 + e);
    return (top - sqrt(max(1.0 - x * x, 0.0) + e)) / (top - sqrt(e));
}

fn behind(p: vec2<f32>) -> vec3<f32> {
    return read0(p * aw_box.scale).rgb;
}

fn paint(f: Frag) -> vec4<f32> {
    let scale = aw_box.scale;
    let px = 1.0 / scale;
    let p = f.px / scale;
    let d = field(p);
    let theme = params.dark;

    // The shadow and the lines along the edge are those of the water glass.
    var shade = 0.0;
    if (d > -1.0 && d < 28.0) {
        let e = field(p - vec2<f32>(0.0, 6.0));
        shade = mix(0.08, 0.20, theme) * pow(smoothstep(22.0, -8.0, e), 1.7);
    }
    let line = max(0.5, px);
    let outside = clamp((line - d) * scale + 0.5, 0.0, 1.0);
    shade = 1.0 - (1.0 - shade) * (1.0 - outside * params.look.w * mix(0.07, 0.30, theme));
    if (d > line + 0.5 * px) { return vec4<f32>(0.0, 0.0, 0.0, shade); }

    let thick = min(params.place.z, params.place.w);
    let width = clamp(thick, 1.0, params.lens.y);
    let t = max(-d, 0.0);
    let h = max(0.8, width * 0.2);
    let g = vec2<f32>(field(p + vec2<f32>(h, 0.0)) - field(p - vec2<f32>(h, 0.0)),
        field(p + vec2<f32>(0.0, h)) - field(p - vec2<f32>(0.0, h))) / (2.0 * h);
    let steep = length(g);
    let inward = -g / max(steep, 1e-4);
    let coherence = smoothstep(0.15, 0.85, steep);
    let profile = lens(t, width);
    let reach = params.lens.x * min(170.0, thick * 2.3) * width / params.lens.y;
    let at = p + inward * profile * coherence * reach;
    let fringe = inward * coherence * lens(t, max(width * 0.5, 1.0)) * params.lens.z;
    var c = vec3<f32>(behind(at - fringe).r, behind(at).g, behind(at + fringe).b);

    // The frost: it follows the theme, takes the most of the system colour, and is as thick as the
    // words on it need over what is behind.
    let tint = params.look.z;
    let around = aw2_luma(read1(f.px).rgb);
    let need = mix(smoothstep(0.95, 0.35, around), smoothstep(0.04, 0.5, around), theme);
    let white = vec3<f32>(1.0);
    let plain = mix(vec3<f32>(0.965, 0.965, 0.97), vec3<f32>(0.085, 0.086, 0.094), theme);
    let own = mix(mix(params.pale, white, 0.22), params.deep * 0.5, theme);
    let body = mix(plain, own, min(1.0, tint * 1.9));
    c = mix(vec3<f32>(aw2_luma(c)), c, 1.15);
    c *= mix(white, mix(mix(params.pale, white, 0.25), mix(params.pale, white, 0.1), theme), tint);
    c = mix(c, body, min(0.96, 0.18 + need * 0.42 + tint * 0.26));

    // One grain is one screen pixel. It goes toward white or black, so it never changes the hue.
    let cell = floor(f.px);
    let n = (hash12(cell) + hash12(cell + vec2<f32>(71.7, 13.3)) - 1.0) * 0.87;
    c = mix(clamp(c, vec3<f32>(0.0), white), vec3<f32>(step(0.0, n)),
        abs(n) * params.look.y * mix(0.3, 0.24, theme));

    // Light from the upper left catches the edge that faces it, and the opposite one more weakly.
    let light = dot(-inward, normalize(vec2<f32>(-0.45, -0.89)));
    let glint = 0.12 + 0.88 * pow(max(light, 0.0), 1.5) + 0.5 * pow(max(-light, 0.0), 1.5);
    let shine = clamp(params.look.x * glint * coherence * (1.2 * exp(-t / 2.0) + 0.3 * profile), 0.0, 1.0);
    c = 1.0 - (1.0 - clamp(c, vec3<f32>(0.0), white)) * (1.0 - shine * vec3<f32>(0.94, 0.97, 1.0));
    let inside = clamp((line + d) * scale + 0.5, 0.0, 1.0);
    let lit = 0.45 + 0.55 * abs(light);
    c = mix(c, white, inside * lit * coherence * params.look.w * mix(0.60, 0.24, theme));

    let cover = clamp(0.5 - d * scale, 0.0, 1.0);
    return vec4<f32>(c * cover, cover + (1.0 - cover) * shade);
}
