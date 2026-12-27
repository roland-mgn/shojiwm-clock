// Draws the window's ground, its skies and all the water glass over them. The lens is that of the
// app's src/shaders/water.wgsl, adapted from ShojiWM's island-refract.frag (MIT License,
// Copyright (c) 2026 bea4dev, https://github.com/bea4dev/ShojiWM). Lengths are logical pixels.
const PIECES = 48, CARDS = 12;
const GLSL = `#version 300 es
precision highp float; precision highp int;
uniform float scale, now, cut;
uniform int count, cards, scene;
uniform sampler2D sky;
uniform vec4 P[${PIECES}];   // the middle and half the size
uniform vec4 Q[${PIECES}];   // corner, how far it reaches for others (0: it stays alone), its hour, how much of that sky is in it
uniform float core[${PIECES}];
uniform vec4 card[${CARDS}];
uniform vec2 when[${CARDS}]; // its hour, and how much of its sky is left
uniform vec4 band, ring;     // a strip, and a ring: middle, radius, half its width
out vec4 colour;
const float TAU = 6.2831853;
const vec3 GROUND = vec3(.1098, .1176, .1412), CARD = vec3(.1647, .1765, .2118), PALE = vec3(.816, .737, 1.), DEEP = vec3(.404, .314, .643);
const vec4 LENS = vec4(.2818, 12.32, 1.025, 2.);

uint mixed(uint h){ h = (h ^ (h >> 15)) * 0x2c1b3c6du; h = (h ^ (h >> 12)) * 0x297a2d39u; return h ^ (h >> 15); }
float hash(ivec2 c, uint n){ return float(mixed(uint(c.x) * 0x8da6b343u ^ uint(c.y) * 0xd8163841u ^ n * 0xcb1ab31fu)) / 4294967296.; }
float smin(float a, float b, float k){ float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }
float box(vec2 p, vec4 b, float r){
  r = min(r, min(b.z, b.w));
  vec2 q = abs(p - b.xy) - b.zw + r, m = max(q, 0.);
  float n = mix(2.6, 2., smoothstep(.5, .95, r / max(min(b.z, b.w), 1.)));
  float l = (m.x > 0. && m.y > 0.) ? pow(pow(m.x, n) + pow(m.y, n), 1. / n) : max(m.x, m.y);
  return min(max(q.x, q.y), 0.) + l - r;
}
vec3 air(float u, float v, vec2 p, float stars){
  vec4 c = texture(sky, vec2(u, (clamp(v, 0., 1.) * 31. + .5) / 32.));
  if (c.a > .02 && stars > 0.) {
    vec2 q = p / 26., cell = floor(q); ivec2 n = ivec2(cell);
    if (hash(n, 4u) < .8) {
      float bright = clamp(-log(max(hash(n, 1u), 1e-4)) * .185, 0., 1.);
      vec2 at = cell + .2 + .6 * vec2(hash(n, 2u), hash(n, 3u));
      float seen = clamp(c.a * 1.6 - (1. - bright) * .9, 0., 1.);
      float a = clamp(.5 + (mix(.5, 1.05, bright) - length(q - at) * 26.) * scale, 0., 1.);
      c.rgb = mix(c.rgb, mix(vec3(.8, .88, 1.), vec3(1., .92, .82), hash(n, 5u)), a * seen * stars * mix(.45, .95, bright));
    }
  }
  return c.rgb;
}
// Through the glass there are no stars: the lens would smear each one into a crumb.
vec3 behind(vec2 p, float stars){
  vec3 c = GROUND;
  if (scene == 1) {
    float d = box(p, band, 20.);
    if (d < 1.) {
      float x = (p.x - band.x + band.z - 20.) / (2. * band.z - 40.);
      c = mix(c, air(fract(now + x), (p.y - band.y + band.w) / (2. * band.w), p, stars), clamp(.5 - d * scale, 0., 1.));
    }
  } else if (scene == 2) {
    for (int i = 0; i < cards; i++) {
      float d = box(p, card[i], 20.);
      if (d < 1.) {
        float v = (p.y - card[i].y + card[i].w) / (2. * card[i].w);
        // A sky that is switched off runs out at the bottom.
        float left = smoothstep(-.12, .12, when[i].y * 1.24 - .12 - (1. - v));
        c = mix(c, mix(CARD, air(when[i].x, v, p, stars), left), clamp(.5 - d * scale, 0., 1.));
      }
    }
  } else if (scene == 3) {
    vec2 v = p - ring.xy; float r = length(v), d = abs(r - ring.z) - ring.w;
    if (d < 1.) c = mix(c, air(fract(atan(v.x, -v.y) / TAU + .5), (ring.z + ring.w - r) / (2. * ring.w), p, stars), clamp(.5 - d * scale, 0., 1.));
  }
  return c;
}
float field(vec2 p){
  float alone = 1e4, d = 1e4;
  for (int i = 0; i < count; i++) {
    float e = box(p, P[i], Q[i].x);
    if (Q[i].y > 0.) d = d > 9e3 ? e : smin(d, e, Q[i].y); else alone = min(alone, e);
  }
  // Where a drop hangs from the pipe, the pipe doesn't bulge on its other side.
  if (cut > 0. && p.y > 57.) d = mix(d, max(d, 70. - p.y), cut);
  return min(alone, d);
}
float bend(float t, float w){ float x = 1. - clamp(t / w, 0., 1.), e = clamp(LENS.w / w, .0001, .5), top = sqrt(1. + e); return (top - sqrt(max(1. - x * x, 0.) + e)) / (top - sqrt(e)); }

void main(){
  vec2 p = vec2(gl_FragCoord.x, 800. * scale - gl_FragCoord.y) / scale;
  float px = 1. / scale, d = field(p);
  vec3 c = behind(p, 1.);
  if (d < 40.) {
    c *= 1. - .2 * pow(smoothstep(22., -8., field(p - vec2(0., 6.))), 1.7);
    float line = max(.5, px);
    c *= 1. - .3 * clamp((line - d) * scale + .5, 0., 1.);
  }
  if (d < px) {
    float thick = 0., sum = 1e-6;
    int near = -1; float best = 1e4;
    for (int i = 0; i < count; i++) {
      float e = box(p, P[i], Q[i].x), w = exp(-max(e, 0.) / 6.);
      thick += min(P[i].z, P[i].w) * w; sum += w;
      if (Q[i].w > 0. && e < best) { best = e; near = i; }
      if (core[i] > 0. && near < 0) near = i;
    }
    thick /= sum;
    float t = max(-d, 0.), h = max(.8, LENS.y * .2);
    vec2 g = vec2(field(p + vec2(h, 0.)) - field(p - vec2(h, 0.)), field(p + vec2(0., h)) - field(p - vec2(0., h))) / (2. * h);
    float size = length(g), width = clamp(thick, 1., LENS.y), thin = width / LENS.y, coherence = smoothstep(.15, .85, size);
    vec2 inward = -g / max(size, 1e-4);
    float reach = LENS.x * min(170., thick * 2.3) * thin;
    vec2 fringe = inward * coherence * bend(t, max(width * .5, 1.)) * LENS.z * thin;
    vec2 s = p + inward * bend(t, width) * coherence * reach;
    vec3 v = vec3(behind(s - fringe, 0.).r, behind(s, 0.).g, behind(s + fringe, 0.).b);
    float own = dot(v, vec3(.2126, .7152, .0722)), need = .55 * smoothstep(.4, .9, own);
    v = mix(v, vec3(.055, .056, .064), (.07 + need * .55) * .99);
    v += (1. - v) * .085 * (1. - need);
    v *= mix(vec3(1.), mix(PALE, DEEP, .4) * .9, .122);

    // A drop is a strong lens: the sky of its hour is upside down in it, and it gathers the light on
    // the side away from where it comes from.
    if (near >= 0 && Q[near].w > 0.) {
      vec2 q = (p - P[near].xy) / P[near].z; float r2 = min(dot(q, q), 1.);
      float in_ = Q[near].w * smoothstep(1.32, .86, length(q));
      float up = .5 - .5 * q.y * mix(.62, 1., r2);
      vec3 drop = air(Q[near].z + q.x * .012, up, P[near].xy * .37 + q * 40., 1.);
      drop *= mix(1.06, .66, r2 * r2);
      drop += (1. - drop) * vec3(.94, .97, 1.) * .5 * pow(max(dot(q, vec2(.42, .9)), 0.), 4.) * smoothstep(1.04, .84, length(q));
      v = mix(v, drop, in_);
    }
    float light = dot(-inward, normalize(vec2(-.45, -.89)));
    float glint = .12 + .88 * pow(max(light, 0.), 1.5) + .5 * pow(max(-light, 0.), 1.5);
    v = 1. - (1. - clamp(v, 0., 1.)) * (1. - clamp(.07 * glint * coherence * (1.2 * exp(-t / 2.) + .3 * bend(t, width)), 0., 1.) * vec3(.94, .97, 1.));
    v = mix(v, vec3(1.), clamp((max(.5, px) + d) * scale + .5, 0., 1.) * (.45 + .55 * abs(light)) * coherence * .24);
    c = mix(c, v, clamp(.5 - d * scale, 0., 1.));
    for (int i = 0; i < count; i++) if (core[i] > 0.) c = mix(c, PALE, clamp(.5 - (length(p - P[i].xy) - core[i]) * scale, 0., 1.));
  }
  colour = vec4(c + (hash(ivec2(gl_FragCoord.xy), 9u) - .5) / 255., 1.);
}`;

function Glass(el) {
  const gl = el.getContext('webgl2', { alpha: false, antialias: false });
  if (!gl) return null;
  const program = gl.createProgram();
  for (const [type, src] of [[gl.VERTEX_SHADER, '#version 300 es\nvoid main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }'], [gl.FRAGMENT_SHADER, GLSL]]) {
    const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(s));
    gl.attachShader(program, s);
  }
  gl.linkProgram(program); gl.useProgram(program); gl.bindVertexArray(gl.createVertexArray());
  gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, SKY.w, SKY.h, 0, gl.RGBA, gl.UNSIGNED_BYTE, SKY.data);
  for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
  const at = {}, u = n => at[n] ??= gl.getUniformLocation(program, n);
  const flat = (list, size, n) => { const a = new Float32Array(size * n); list.slice(0, n).forEach((v, i) => a.set(size === 1 ? [v] : v, i * size)); return a; };
  return f => {
    const scale = Math.min(2, devicePixelRatio || 1);
    if (el.width !== 1120 * scale) { el.width = 1120 * scale; el.height = 800 * scale; }
    gl.viewport(0, 0, el.width, el.height);
    gl.uniform1f(u('scale'), scale); gl.uniform1f(u('now'), f.now); gl.uniform1f(u('cut'), f.cut); gl.uniform1i(u('scene'), f.scene);
    gl.uniform1i(u('count'), Math.min(PIECES, f.pieces.length)); gl.uniform1i(u('cards'), Math.min(CARDS, f.cards.length));
    gl.uniform4fv(u('P'), flat(f.pieces.map(p => p.box), 4, PIECES));
    gl.uniform4fv(u('Q'), flat(f.pieces.map(p => [p.corner, p.reach ?? 0, p.hour ?? 0, p.sky ?? 0]), 4, PIECES));
    gl.uniform1fv(u('core'), flat(f.pieces.map(p => p.core ?? 0), 1, PIECES));
    gl.uniform4fv(u('card'), flat(f.cards.map(c => c.box), 4, CARDS));
    gl.uniform2fv(u('when'), flat(f.cards.map(c => [c.hour, c.left]), 2, CARDS));
    gl.uniform4f(u('band'), 586, 184, 514, 120); gl.uniform4f(u('ring'), 586, 428, 258, 36);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
}
