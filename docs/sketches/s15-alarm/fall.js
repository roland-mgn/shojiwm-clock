// The alarm that rings: a drop falls out of the bar and hangs under it, with the sky of its hour
// inside. Then its two buttons are pushed out of it, one after the other.
function Fall(el, words) {
  const gl = el.getContext('webgl2', { alpha: true, antialias: false });
  const REST = { y: 196, r: 92 }, still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const s = { y: 34, vy: 0, r: 8, vr: 0, a: 0, va: 0, b: 0, vb: 0 };
  let on = false, busy = false, last = 0, since = 0, hour = 0, two = true, draw = () => {};
  if (gl) {
    const program = gl.createProgram();
    for (const [type, src] of [[gl.VERTEX_SHADER, '#version 300 es\nvoid main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }'], [gl.FRAGMENT_SHADER, `#version 300 es
precision highp float; precision highp int;
uniform float scale, hour; uniform vec3 drop; uniform vec4 one, two; uniform sampler2D sky; out vec4 colour;
const vec3 BAR = vec3(.0706, .0745, .0941), DARK = vec3(.165, .176, .212), PALE = vec3(.816, .737, 1.);
float smin(float a, float b, float k){ float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }
float pill(vec2 p, vec4 b){ vec2 q = abs(p - b.xy) - b.zw + min(b.z, b.w); return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - min(b.z, b.w); }
float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float field(vec2 p, float bar){
  // The bar's lower edge, the thread the drop hangs from, and the drop.
  float neck = pill(p, vec4(560., (30. + drop.y) * .5, 1.8, max((drop.y - 30.) * .5, 1.8)));
  float d = smin(p.y - 39. + bar, neck, 34.);
  d = smin(d, length(p - drop.xy) - drop.z, 46.);
  if (one.z > 1.) d = smin(d, pill(p, one), 7.);
  if (two.z > 1.) d = smin(d, pill(p, two), 7.);
  return d;
}
void main(){
  vec2 p = vec2(gl_FragCoord.x, 856. * scale - gl_FragCoord.y) / scale;
  if (p.y < 39. || abs(p.x - 560.) > 210. || p.y > 380.) { colour = vec4(0.); return; }
  float d = field(p, 0.), shade = p.y < 40. ? 0. : .42 * exp(-max(field(p - vec2(0., 7.), 1e3), 0.) / 13.) * smoothstep(40., 60., p.y) * smoothstep(8., 40., drop.z);
  vec2 g = vec2(field(p + vec2(.8, 0.), 0.) - field(p - vec2(.8, 0.), 0.), field(p + vec2(0., .8), 0.) - field(p - vec2(0., .8), 0.)) / 1.6;
  vec2 q = (p - drop.xy) / drop.z; float l = length(q), r2 = min(l * l, 1.);
  vec4 air = texture(sky, vec2(hour + q.x * .012, (clamp(.5 - .5 * q.y * mix(.62, 1., r2), 0., 1.) * 31. + .5) / 32.));
  vec3 c = air.rgb; vec2 cell = floor(p / 15.), at = cell + .2 + .6 * vec2(hash(cell + 3.), hash(cell + 9.));
  c += clamp(1.1 - length(p / 15. - at) * 15., 0., 1.) * air.a * .75 * step(.45, hash(cell));
  c *= mix(1.04, .68, r2 * r2);
  c += (1. - c) * .42 * pow(max(dot(q, vec2(.42, .9)), 0.), 4.) * smoothstep(1.04, .84, l);
  c = mix(BAR, c, smoothstep(1.42, .9, l));
  float a = pill(p, one), b = pill(p, two), m = length(p - drop.xy) - drop.z;
  if (one.z > 1.) c = mix(c, two.z > 1. ? mix(PALE, DARK, smoothstep(-1.5, 1.5, a - b)) : PALE, smoothstep(3., -3., min(a, two.z > 1. ? b : a) - max(m, 0.)) * smoothstep(-4., 6., m));
  float light = dot(normalize(g + 1e-5), normalize(vec2(-.45, -.89))), t = max(-d, 0.);
  c += (1. - c) * (.13 * exp(-t / 2.4) + .3 * clamp(1. - t * scale / 1.4, 0., 1.)) * (.35 + .65 * abs(light)) * smoothstep(42., 62., p.y);
  float in_ = clamp(.5 - d * scale, 0., 1.);
  colour = vec4(c * in_, in_ + shade * (1. - in_));
}`]]) {
      const h = gl.createShader(type); gl.shaderSource(h, src); gl.compileShader(h);
      if (!gl.getShaderParameter(h, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(h));
      gl.attachShader(program, h);
    }
    gl.linkProgram(program); gl.useProgram(program); gl.bindVertexArray(gl.createVertexArray());
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, SKY.w, SKY.h, 0, gl.RGBA, gl.UNSIGNED_BYTE, SKY.data);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
    const u = n => gl.getUniformLocation(program, n), at = { scale: u('scale'), hour: u('hour'), drop: u('drop'), one: u('one'), two: u('two') };
    draw = () => {
      const scale = Math.min(2, devicePixelRatio || 1);
      if (el.width !== 1120 * scale) { el.width = 1120 * scale; el.height = 856 * scale; }
      gl.viewport(0, 0, el.width, el.height); gl.uniform1f(at.scale, scale); gl.uniform1f(at.hour, hour); gl.uniform3f(at.drop, 560, s.y, s.r);
      // A button starts inside the drop and grows as it is pushed out.
      const button = (v, x) => [560 + x * v, s.y + 116 * v + (v < 1 ? 30 * v * (1 - v) : 0), 56 * v, 22 * Math.min(1, v * 1.2)];
      gl.uniform4f(at.one, ...button(Math.max(0, s.a), two ? -60 : 0)); gl.uniform4f(at.two, ...button(two ? Math.max(0, s.b) : 0, 60));
      gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); if (on || s.y > 34.1) gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
  }
  const spring = (k, v, to, dt, stiff, ratio) => {
    const c = 2 * ratio * Math.sqrt(stiff), n = Math.ceil(dt / 4), h = dt / n / 1000;
    for (let i = 0; i < n; i++) { s[v] += (stiff * (to - s[k]) - c * s[v]) * h; s[k] += s[v] * h; }
    if (Math.abs(to - s[k]) < .002 && Math.abs(s[v]) < .02) { s[k] = to; s[v] = 0; return false; }
    return true;
  };
  function frame(now) {
    const dt = Math.max(1, Math.min(34, now - last)), t = now - since; last = now;
    const out = (after, back) => on ? +(t > after) : 0, home = !on && (s.a > .12 || s.b > .12);
    let m;
    if (still) { Object.assign(s, { y: on ? REST.y : 34, r: on ? REST.r : 8, a: +on, b: +on }); m = false; }
    else m = [spring('a', 'va', out(430), dt, on ? 190 : 520, .86), spring('b', 'vb', out(520), dt, on ? 190 : 520, .86), spring('y', 'vy', on || home ? REST.y : 34, dt, on ? 120 : 210, on ? .8 : 1), spring('r', 'vr', on || home ? REST.r : 8, dt, on ? 130 : 210, on ? .86 : 1)].some(v => v);
    if (on && t < 600) m = true;
    words.style.visibility = on || s.r > 60 ? 'visible' : 'hidden';
    const seen = Math.max(0, Math.min(1, (s.r - 66) / 22)); words.style.transform = `translateY(${s.y - REST.y}px)`;
    for (const e of words.children) e.style.opacity = e.id === 'stop' ? s.a * 3 - 2 : e.id === 'nap' ? s.b * 3 - 2 : seen;
    draw(); if (m) requestAnimationFrame(frame); else busy = false;
  }
  const wake = () => { if (!busy) { busy = true; last = performance.now(); requestAnimationFrame(frame); } };
  return {
    show(h, both) { hour = h; two = both; words.classList.toggle('single', !both); on = true; since = performance.now(); wake(); },
    // It swells once with every sound, and rests in between.
    beat() { if (on && !still) { s.vr += 46; wake(); } },
    hide() { on = false; wake(); },
  };
}
