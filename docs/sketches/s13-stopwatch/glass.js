// Draws the stopwatch's window: the glow, the dial of water glass, the running drop and the glass of
// the buttons. The lens is that of the app's water glass, adapted from ShojiWM's island-refract.frag
// (MIT License, Copyright (c) 2026 bea4dev, https://github.com/bea4dev/ShojiWM).
const GLSL = `#version 300 es
precision highp float; precision highp int;
uniform vec2 size; uniform float scale, light;
uniform vec4 dial;           // middle, radius, and the angle of the lamp
uniform vec4 run;            // angle of the drop, length of its tail (below 0 on its other side), glow, size of the drop
uniform vec4 fly[16];        // drops on their way: two ends of a short capsule
uniform vec2 flyr[16];       // their radii at the two ends
uniform int flies;
uniform vec4 btn[2];         // the buttons: middle and half the size
uniform vec4 tint[2];        // the colour of each, and how much of it
uniform vec3 btnk;           // how far they reach for each other, and how pressed each is
uniform vec3 deep, pale, ground;
out vec4 colour;
const float TAU = 6.2831853;
const vec2 LIGHT = vec2(-.4512, -.8924);
uint mixed(uint h){ h = (h ^ (h >> 15)) * 0x2c1b3c6du; h = (h ^ (h >> 12)) * 0x297a2d39u; return h ^ (h >> 15); }
float hash(ivec2 c){ return float(mixed(uint(c.x) * 0x8da6b343u ^ uint(c.y) * 0xd8163841u)) / 4294967296.; }
vec2 along(float a){ return vec2(sin(a), -cos(a)); }
float blend(float a, float b, float k){ if (k < .01) return min(a, b); float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }
float bend(float t, float w, float soft){ float x = 1. - clamp(t / w, 0., 1.), e = clamp(soft / w, .0001, .5), top = sqrt(1. + e); return (top - sqrt(max(1. - x * x, 0.) + e)) / (top - sqrt(e)); }
// The window with the lamp behind the glass, on the side of the running drop.
vec3 room(vec2 p){
  float R = dial.z;
  vec2 lamp = dial.xy + along(dial.w) * R * .80;
  float d = length(p - lamp) / R;
  float near = exp(-d * d * 3.6), far = exp(-d * 1.75);
  vec3 c = ground;
  vec3 tint = mix(deep, pale, mix(.18, .5, near));
  float a = run.z * (near * .62 + far * .30);
  return light > .5 ? mix(c, mix(pale, vec3(1.), .12), a * .95) : c + (tint - c * .4) * a * .82;
}
float box(vec2 p, vec4 b){ float r = min(b.z, b.w); vec2 q = abs(p - b.xy) - b.zw + r; return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - r; }
float buttons(vec2 p){
  float a = box(p, btn[0]);
  if (btn[1].w < 1.) return a;
  float d = blend(a, box(p, btn[1]), btnk.x);
  return btnk.x > .01 ? max(d, abs(p.y - btn[0].y) - btn[0].w) : d;
}
// A drop with a thinner end. Where the ends are too close for that, the big one covers the small one.
float cap(vec2 p, vec4 s, vec2 r){
  vec2 v = s.zw - s.xy, q = p - s.xy; float l = length(v), fall = r.x - r.y;
  if (l <= fall + .01) return length(q) - r.x;
  v /= l; float b = fall / l, a = sqrt(1. - b * b); q = vec2(abs(q.x * v.y - q.y * v.x), dot(q, v));
  float k = dot(q, vec2(-b, a));
  return k < 0. ? length(q) - r.x : k > a * l ? length(q - vec2(0., l)) - r.y : dot(q, vec2(a, b)) - r.x;
}
vec3 glint(vec3 g, vec2 out_, float t, float w, float much, float line){
  float l = dot(out_, LIGHT);
  float s = clamp(much * (.12 + .88 * pow(max(l, 0.), 1.5) + .5 * pow(max(-l, 0.), 1.5)) * (1.2 * exp(-t / 2.) + .3 * bend(t, w, 2.)), 0., 1.);
  g = 1. - (1. - clamp(g, 0., 1.)) * (1. - s * vec3(.94, .97, 1.));
  return mix(g, vec3(1.), clamp((1. / scale - t) * scale + .5, 0., 1.) * mix(.12, .6, l * l) * line);
}
void main(){
  vec2 p = vec2(gl_FragCoord.x, size.y * scale - gl_FragCoord.y) / scale;
  float R = dial.z, px = 1. / scale;
  vec2 v = p - dial.xy; float len = max(length(v), 1e-4), d = len - R; vec2 o = v / len;
  vec3 c = room(p);
  // The dial.
  if (d < 40.) {
    float under = length(v - vec2(0., 10.)) - R;
    c *= 1. - (light > .5 ? .10 : .30) * pow(smoothstep(34., -10., under), 1.7);
    c *= 1. - mix(.5, .2, abs(dot(o, LIGHT))) * (light > .5 ? .35 : 1.) * clamp((max(.5, px) - d) * scale + .5, 0., 1.);
  }
  if (d < px) {
    float t = max(-d, 0.), w = R * .30;
    vec3 g;
    if (t < w) {
      vec2 fr = o * bend(t, w * .5, 2.) * 2.2;
      vec2 s = p + o * bend(t, w, 2.) * R * -.62;
      g = vec3(room(s + fr).r, room(s).g, room(s - fr).b);
    } else g = room(p);
    g += (1. - g) * (light > .5 ? .42 : .055);
    g = glint(g, o, t, w, .24, light > .5 ? .9 : .75);
    // Sixty seconds as drops on the rim, bigger at each five.
    float at = atan(v.x, -v.y), n = round(at / TAU * 60.);
    bool five = abs(n - 5. * round(n / 5.)) < .5;
    float marks = length(v - along(n / 60. * TAU) * R * .89) - R * (five ? .0135 : .0052);
    vec3 ink = light > .5 ? vec3(.082, .086, .102) : vec3(1.);
    g = mix(g, ink, clamp(.5 - marks * scale, 0., 1.) * (five ? .92 : .42));
    c = mix(c, g, clamp(.5 - d * scale, 0., 1.));
  }
  // The buttons.
  float b = buttons(p);
  if (b < 26.) {
    float under = buttons(p - vec2(0., 6.));
    c *= 1. - (light > .5 ? .09 : .24) * pow(smoothstep(22., -8., under), 1.7);
    if (b < px) {
      vec2 e = vec2(.75, 0.);
      vec2 n = normalize(vec2(buttons(p + e.xy) - buttons(p - e.xy), buttons(p + e.yx) - buttons(p - e.yx)) + 1e-5);
      float t = max(-b, 0.), w = 13.;
      vec2 s = p - n * bend(t, w, 2.) * 34., fr = n * bend(t, 6., 2.);
      vec3 g = vec3(room(s + fr).r, room(s).g, room(s - fr).b);
      float who = smoothstep(-6., 6., box(p, btn[1]) - box(p, btn[0])), press = mix(btnk.z, btnk.y, btn[1].w < 1. || btnk.x > .01 ? 1. : who);
      g += (1. - g) * (light > .5 ? .6 : .095 + .07 * press);
      if (light > .5) g -= .05 * press;
      vec4 dye = mix(tint[1], tint[0], btn[1].w < 1. ? 1. : who); g = mix(g, dye.rgb, dye.a);
      g = glint(g, n, t, w, .16, .7);
      c = mix(c, g, clamp(.5 - b * scale, 0., 1.));
    }
  }
  // The running drop, its tail, and the drops that come off it or go back.
  float rr = R * .89, r0 = R * run.w;
  // The tail is a row of cones along the rim, so a point grows out of the round drop as it gets longer.
  float drop = length(v - along(run.x) * rr) - r0;
  if (abs(run.y) > .001 && abs(len - rr) < r0 * 2.) {
    vec3 a = vec3(along(run.x) * rr, r0);
    for (int i = 1; i <= 6; i++) {
      float u = float(i) / 6.;
      vec3 b = vec3(along(run.x - run.y * u) * rr, r0 * mix(.08, 1., pow(1. - u, 1.35)));
      drop = min(drop, cap(v, vec4(a.xy, b.xy), vec2(a.z, b.z)));
      a = b;
    }
  }
  for (int i = 0; i < flies; i++) drop = blend(drop, cap(p, fly[i], flyr[i]), R * .10);
  vec3 wet = light > .5 ? deep : mix(pale, vec3(1.), .35);
  float up = clamp(-drop / max(r0, 1.), 0., 1.);
  wet = mix(wet, vec3(1.), (light > .5 ? .10 : .30) * up);
  c = mix(c, wet, clamp(.5 - drop * scale, 0., 1.));
  colour = vec4(c + (hash(ivec2(gl_FragCoord.xy)) - .5) / 200., 1.);
}`;
function painter(el) {
  const gl = el.getContext('webgl2', { alpha: false, antialias: false, preserveDrawingBuffer: true });
  if (!gl) return null;
  const p = gl.createProgram();
  for (const [type, src] of [[gl.VERTEX_SHADER, '#version 300 es\nvoid main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }'], [gl.FRAGMENT_SHADER, GLSL]]) {
    const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(s));
    gl.attachShader(p, s);
  }
  gl.linkProgram(p); gl.useProgram(p); gl.bindVertexArray(gl.createVertexArray());
  const at = {}, u = n => at[n] ??= gl.getUniformLocation(p, n);
  return o => {
    gl.viewport(0, 0, el.width, el.height);
    gl.uniform2f(u('size'), el.width / o.scale, el.height / o.scale);
    gl.uniform1f(u('scale'), o.scale); gl.uniform1f(u('light'), o.light ? 1 : 0);
    gl.uniform4f(u('dial'), ...o.dial); gl.uniform4f(u('run'), ...o.run);
    const f = new Float32Array(64), r = new Float32Array(32);
    o.fly.slice(0, 16).forEach((d, i) => { f.set(d.slice(0, 4), i * 4); r.set(d.slice(4), i * 2); });
    gl.uniform4fv(u('fly'), f); gl.uniform2fv(u('flyr'), r); gl.uniform1i(u('flies'), Math.min(o.fly.length, 16));
    gl.uniform4fv(u('tint'), new Float32Array(o.tint.flat()));
    gl.uniform4fv(u('btn'), new Float32Array(o.btn.flat())); gl.uniform3f(u('btnk'), ...o.btnk);
    for (const k of ['deep', 'pale', 'ground']) gl.uniform3f(u(k), ...o[k]);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  };
}
