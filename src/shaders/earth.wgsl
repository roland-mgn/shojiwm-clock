// The Earth as a ball, as a flat map, and everything between: `k` is how much it is curled up.
// Every pixel is traced back to where it is on the ground (the same way round as `View` in
// `world.rs`, which places the cities). `Drop` is from `drop.wgsl`, which goes above this.

struct Earth {
    centre: vec2<f32>,    // physical pixels
    scale: f32,           // physical pixels per radian in the middle
    k: f32,
    // The rotation: the longitude and latitude in the middle.
    lon: f32,
    tilt: f32,
    spill: f32,           // physical pixels the flat map goes on past its outline
    opacity: f32,
    sun: vec4<f32>,       // towards the sun
    day_sea: vec4<f32>,
    day_land: vec4<f32>,
    night_sea: vec4<f32>,
    night_land: vec4<f32>,
    // The shape of the world view: only while it opens and closes, when `wet` isn't 0.
    drop: Drop,
    wet: f32,
    px: f32,              // physical pixels per logical one
    glint: f32,           // how light the edge of the drop is
    rest: f32,
}
@group(0) @binding(0) var<uniform> u: Earth;
@group(0) @binding(1) var land: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;

const PI: f32 = 3.14159265;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    // The edge of the drop bends what is in it, as the edge of a lens does.
    var place = at.xy;
    var shape = 1.0;
    var glint = 0.0;
    if (u.wet > 0.0) {
        let q = at.xy / u.px;
        let d = drop_field(q, u.drop);
        if (d > 1.0) { return vec4<f32>(0.0); }
        let out = drop_out(q, u.drop);
        let wide = min(46.0, 0.45 * min(u.drop.body.z, u.drop.body.w));
        let rim = clamp(1.0 + d / wide, 0.0, 1.0);
        place -= out.xy * rim * rim * rim * wide * 0.5 * u.wet * u.px;
        shape = clamp(0.5 - d * u.px, 0.0, 1.0);
        glint = u.glint * u.wet * smoothstep(-2.2, -0.4, d / clamp(out.z, 0.1, 1.0)) * (0.45 + 0.55 * abs(out.y));
    }
    let k = u.k;
    let p = vec2<f32>(place.x - u.centre.x, u.centre.y - place.y) / u.scale;

    // How far inside the outline, in pixels.
    let top = sin(k * PI * 0.5) / k;
    let row = clamp(p.y * k, -1.0, 1.0);
    let side = sqrt(max(1.0 - row * row, 0.0)) * sin(min(k * PI, PI * 0.5)) / k;
    let ball = 1.0 / k - length(p);
    let ey = (top - abs(p.y)) * u.scale;
    let ex = (side - abs(p.x)) * u.scale;
    var inside = min(ex, ey) + u.spill;
    if (k >= 0.5) { inside = min(ball * u.scale, ey); }
    let cover = clamp(inside + 0.5, 0.0, 1.0);

    // Back to the ground.
    // Past the poles the flat map goes on as it is there: sea in the north, ice in the south.
    let phi = clamp(asin(row) / k, -PI * 0.5, PI * 0.5);
    let lam = asin(clamp(p.x * k / max(cos(phi * k), 1e-4), -1.0, 1.0)) / k;
    let v = vec3<f32>(cos(phi) * sin(lam), sin(phi), cos(phi) * cos(lam));
    let c = cos(u.tilt);
    let s = sin(u.tilt);
    let g = vec3<f32>(v.x, v.y * c + v.z * s, v.z * c - v.y * s);
    let lat = asin(clamp(g.y, -1.0, 1.0));
    let lon = u.lon + atan2(g.x, g.z);

    let uv = vec2<f32>(fract(lon / (2.0 * PI) + 0.5), 0.5 - lat / PI);
    // Texels to the coast, more on land.
    let coast = (textureSampleLevel(land, smp, uv, 0.0).r * 255.0 - 128.0) / 8.0;
    // Texels a pixel covers here: more towards the rim of the ball.
    let facing = max(cos(phi * k) * cos(lam * k), 0.05);
    let texels = f32(textureDimensions(land).x) / (2.0 * PI * u.scale) / mix(1.0, facing, k);
    let ground = clamp(coast / max(texels, 0.35) + 0.5, 0.0, 1.0);

    // The sun there. Dusk is as wide as it is: from sunset until it is 6 degrees down.
    let there = vec3<f32>(cos(lat) * sin(lon), sin(lat), cos(lat) * cos(lon));
    let height = dot(there, u.sun.xyz);
    let day = smoothstep(-0.1045, -0.0145, height);

    let night = mix(u.night_sea, u.night_land, ground);
    let light = mix(u.day_sea, u.day_land, ground);
    let earth = mix(night, light, day) * cover * u.opacity;
    return (earth * (1.0 - glint) + vec4<f32>(glint)) * shape;
}
