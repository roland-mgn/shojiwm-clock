// The sky over Rome through one winter day, as a texture: the time of day goes across, from midnight to
// midnight, and the height in the sky goes down. The colours and the sun are those of the app's
// src/sky.rs and src/time.rs. How well stars can be seen is in the alpha.
const RAD = Math.PI / 180;
const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const mix = (a, b, t) => a + (b - a) * t;

const NIGHT = [0x010107, 0x01030a, 0x02040d, 0x030510, 0x040713, 0x060815];
const DAY = [0x1f4a87, 0x2e5b92, 0x446b9a, 0x5f7e9e, 0x7a8da0, 0x8e99a1];
const LOW = [0x173d76, 0x2c4f81, 0x47638b, 0x657790, 0x80868f, 0x95938c];
const MORNING = [
  [-18, NIGHT],
  [-12, [0x03081a, 0x070f28, 0x0d1733, 0x161f3b, 0x212843, 0x2e3048]],
  [-8, [0x07112a, 0x0e1c3c, 0x1b2848, 0x2f3650, 0x494452, 0x614f50]],
  [-3.1, [0x0f2148, 0x1e3058, 0x384064, 0x5b4d64, 0x7f5a5c, 0x9c684e]],
  [0, [0x123058, 0x243f6a, 0x425072, 0x695f70, 0x8b6c67, 0xa57a5c]],
  [4, [0x15386a, 0x284978, 0x465c82, 0x6a6e80, 0x887d78, 0x9f8b70]],
  [9.2, LOW], [16, DAY], [90, DAY],
];
const EVENING = [
  [-18, NIGHT],
  [-12, [0x030718, 0x080d24, 0x10142e, 0x1c1b34, 0x2b2336, 0x3b2b36]],
  [-8, [0x07102a, 0x0f183a, 0x1f2145, 0x382b4a, 0x553647, 0x6e3f3f]],
  [-3.1, [0x0f1c3e, 0x1e274b, 0x383355, 0x5e4055, 0x824c4b, 0x9c5839]],
  [0, [0x122c58, 0x243a68, 0x434870, 0x6e566e, 0x916361, 0xaa704b]],
  [4, [0x15376a, 0x284778, 0x475a82, 0x6d6c80, 0x8c7b76, 0xa38868]],
  [9.2, LOW], [16, DAY], [90, DAY],
];

const lin = v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4;
const gam = v => v <= .0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - .055;
function lab(n) {
  const [r, g, b] = [n >> 16, n >> 8 & 255, n & 255].map(v => lin(v / 255));
  const l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b), m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b), s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b);
  return [.2104542553 * l + .793617785 * m - .0040720468 * s, 1.9779984951 * l - 2.428592205 * m + .4505937099 * s, .0259040371 * l + .7827717662 * m - .808675766 * s];
}
function rgb([L, a, b]) {
  const l = (L + .3963377774 * a + .2158037573 * b) ** 3, m = (L - .1055613458 * a - .0638541728 * b) ** 3, s = (L - .0894841775 * a - 1.291485548 * b) ** 3;
  return [4.0767416621 * l - 3.3077115913 * m + .2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - .3413193965 * s, -.0041960863 * l - .7034186147 * m + 1.707614701 * s].map(v => gam(clamp(v)));
}
const blend = (a, b, t) => a.map((v, i) => mix(v, b[i], t));
const TABLES = [MORNING, EVENING].map(k => k.map(([h, row]) => [h, row.map(lab)]));
function column(keys, h) {
  let i = 1;
  while (i < keys.length - 1 && h > keys[i][0]) i++;
  const [a, x] = keys[i - 1], [b, y] = keys[i], t = clamp((h - a) / (b - a));
  return x.map((c, n) => blend(c, y[n], t));
}

// Where the sun is over Rome at a minute of 27 December 2026 there.
function sun(minute) {
  const d = (Date.UTC(2026, 11, 27) + (minute - 60) * 6e4) / 864e5 + 2440587.5 - 2451545, wrap = v => ((v % 360) + 360) % 360;
  const L = wrap(280.46 + .9856474 * d), g = wrap(357.528 + .9856003 * d) * RAD, l = (L + 1.915 * Math.sin(g) + .02 * Math.sin(2 * g)) * RAD, e = 23.439 * RAD;
  const dec = Math.asin(Math.sin(e) * Math.sin(l)), ra = Math.atan2(Math.cos(e) * Math.sin(l), Math.cos(l)) / RAD;
  const H = (wrap(280.46061837 + 360.98564736629 * d) + 12.48 - ra) * RAD, p = 41.9 * RAD;
  return [Math.asin(Math.sin(p) * Math.sin(dec) + Math.cos(p) * Math.cos(dec) * Math.cos(H)) / RAD, clamp(.5 + .8 * Math.sin(H))];
}
const SKY = { w: 288, h: 32, data: new Uint8Array(288 * 32 * 4) };
for (let x = 0; x < SKY.w; x++) {
  const [height, evening] = sun(x * 5), a = column(TABLES[0], height), b = column(TABLES[1], height), six = a.map((c, i) => blend(c, b[i], evening));
  const faintest = height > -7.7 ? -2.01 - .81 * height : 2.78 - .18 * height;
  for (let y = 0; y < SKY.h; y++) {
    const at = y / (SKY.h - 1) * 5, i = Math.min(4, Math.floor(at)), c = rgb(blend(six[i], six[i + 1], at - i));
    SKY.data.set([...c.map(v => Math.round(v * 255)), Math.round(clamp(faintest / 6) * 255)], (y * SKY.w + x) * 4);
  }
}
