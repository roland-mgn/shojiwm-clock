{
const $ = id => document.getElementById(id);
const NOW = 11 * 60 + 40, HOURS = 24;
const START = [['Stretch', 750, 'Weekdays'], ['Call mum', 825, 'Once'], ['Water the plants', 960, 'Mon, Thu'], ['Gym', 1095, 'Weekdays', 1], ['Start dinner', 1170, 'Every day'], ['Take out the bins', 1260, 'Tuesday'], ['Wind down', 1365, 'Every day'], ['Wake up', 420, 'Weekdays']];
const LAYOUTS = [
  ['A', 'Hanging drops', 'Every alarm hangs as a drop with the sky of its hour inside. The sooner it rings, the lower and heavier it hangs, so the next one is always the lowest. Tap a drop to switch it off. Pull it down to make it sooner, or push it up to make it later.'],
  ['B', 'Day line', 'The next 24 hours are one strip of sky, from now on the left to this time tomorrow. Drag a drop along it to change its time, and drops that come close flow together. The list below is always in the order they ring.'],
  ['C', 'Sky cards', 'Every alarm is a low card with the sky of its hour, like your city clocks. Tap a card to switch it off, and its sky drains away.'],
  ['D', 'Day ring', 'One whole day as a ring, with noon at the top and midnight at the bottom. Drag a drop around it to change its time, or tap it to switch it off. The next alarm is in the middle.'],
];
const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
const pad = n => String(n).padStart(2, '0'), clock = t => pad(Math.floor(t / 60)) + ':' + pad(t % 60);
const away = t => (t - NOW + 1439) % 1440 + 1;
const until = a => { const m = away(a.t); return !a.on ? 'Off' : m < 60 ? `in ${m} min` : `in ${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ''}`; };

let scene = 0, list = [], id = 0, held = null, busy = false, last = 0;
const draw = Glass($('c')), over = $('over');
const make = (name, t, days, on, x, y) => ({ id: ++id, name, t, days, on, x, y, r: 6, lit: 0, vx: 0, vy: 0, vr: 0, vl: 0 });
const order = () => [...list].sort((a, b) => away(a.t) - away(b.t));

// Where each layout puts the drop of an alarm.
const SPAN = 330, LOWEST = 545, hang = t => LOWEST - (SPAN + 60) * Math.log(1 + away(t) / 60) / Math.log(1 + HOURS);
const unhang = y => (Math.pow(1 + HOURS, (LOWEST - y) / (SPAN + 60)) - 1) * 60;
const angle = t => (t / 1440 - .5) * 2 * Math.PI;
const cardAt = i => ({ x: 72 + i % 3 * 347.3, y: 64 + Math.floor(i / 3) * 166, w: 333.3, h: 152 });
function place(a, i, n) {
  if (scene === 0) return a.on ? [72 + 1028 * (i + .5) / n, 74 + hang(a.t), 30 + 17 * (hang(a.t) - 150) / 330] : [72 + 1028 * (i + .5) / n, 90, 9];
  if (scene === 1) return [92 + 988 * away(a.t) / 1440, 184, (a.on ? 19 : 11) + (a.hot ? 5 : 0)];
  if (scene === 2) { const c = cardAt(i); return [c.x + c.w - 40, c.y + c.h / 2, a.on ? 18 : 10]; }
  const w = angle(a.t); return [586 + 258 * Math.sin(w), 428 - 258 * Math.cos(w), (a.on ? 21 : 12) + (a === held ? 6 : 0)];
}

// The words, over the glass. They follow their drops.
function write() {
  const L = 'ABCD'[scene], sorted = order(), next = sorted.find(a => a.on);
  over.className = L + (scene === 2 ? '' : ' can');
  const hits = sorted.map((a, i) => `<button class="hit" data-id="${a.id}" aria-pressed="${a.on}" aria-label="${esc(a.name)} at ${clock(a.t)}"></button><div class="t ${a.on ? '' : 'off'}" data-of="${a.id}">${words(a)}</div>`).join('');
  let more = '';
  if (scene === 1) {
    for (let h = 12; h < 36; h += 3) more += `<div class="tick" style="transform:translate(${92 + 988 * (h * 60 - NOW) / 1440}px,280px)">${pad(h % 24)}</div>`;
    more += `<div class="rows">${sorted.map(a => `<div class="row" data-row="${a.id}"><b class="${a.on ? '' : 'off'}">${clock(a.t)}</b><p class="${a.on ? '' : 'off'}"><span>${esc(a.name)}</span><small>${a.days}</small></p><small style="font-size:13px;color:#b0b2bb">${until(a)}</small><button class="sw" role="switch" data-sw="${a.id}" aria-checked="${a.on}" aria-label="${esc(a.name)}"></button></div>`).join('')}</div>`;
  }
  if (scene === 3) { const h = held ?? next; more += `<div class="hero"><span>${h ? esc(h.name) : 'No alarm is on'}</span><b>${h ? clock(h.t) : '--:--'}</b><small>${h ? until(h) : ''}</small></div>`; }
  over.innerHTML = more + hits;
  over.querySelectorAll('[data-id]').forEach(e => list.find(a => a.id == e.dataset.id).hit = e);
  over.querySelectorAll('[data-of]').forEach(e => list.find(a => a.id == e.dataset.of).el = e);
}
const esc = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const words = a => scene === 0 ? `<b>${clock(a.t)}</b><span>${esc(a.name)}</span><small>${until(a)}</small>`
  : scene === 1 ? `<b>${clock(a.t)}</b><small>${esc(a.name)}</small>`
  : scene === 2 ? `<b>${clock(a.t)}</b><span>${esc(a.name)}</span><small>${a.on ? `${a.days}, ${until(a)}` : 'Off'}</small>`
  : `<b>${clock(a.t)}</b><span>${esc(a.name)}</span>`;
function follow(sorted) {
  let up = false, before = -1e3;
  sorted.forEach((a, i) => {
    if (!a.el) return;
    const c = cardAt(i), move = (e, x, y) => e.style.transform = `translate(${x}px,${y}px)`;
    const hit = (x, y, w, h) => { a.hit.style.width = w + 'px'; a.hit.style.height = h + 'px'; move(a.hit, x, y); };
    const R = Math.max(22, a.r);
    if (scene !== 2) hit(a.x - R, a.y - R, 2 * R, 2 * R);
    if (scene === 0) {
      const b = a.el.firstChild, small = a.lit < .5;
      move(a.el, a.x, a.y);
      b.style.cssText = small ? `position:absolute;left:0;right:0;top:18px;font-size:19px` : `position:absolute;left:0;right:0;top:0;transform:translateY(-50%) scale(${a.r / 44})`;
      a.el.children[1].style.marginTop = (small ? 42 : a.r + 12) + 'px';
    } else if (scene === 1) {
      // Names of neighbours go above and below in turn.
      up = a.x - before < 112 ? !up : true; before = a.x;
      move(a.el, a.x, up ? a.y - 70 : a.y + 30);
    } else if (scene === 2) { hit(c.x, c.y, c.w, c.h); move(a.el, c.x + 22, c.y + 24); }
    else {
      const w = angle(a.t), s = Math.sin(w), x = 586 + 312 * s, y = 428 - 318 * Math.cos(w);
      a.el.style.textAlign = s > .3 ? 'left' : s < -.3 ? 'right' : 'center';
      move(a.el, s > .3 ? x : s < -.3 ? x - 130 : x - 65, y - 20);
    }
  });
}

// Springs with the app's little flow. The loop only runs while something moves.
const wake = () => { if (!busy) { busy = true; last = performance.now(); requestAnimationFrame(frame); } };
function spring(a, key, vel, to, dt, stiff, ratio) {
  const c = 2 * ratio * Math.sqrt(stiff), n = Math.ceil(dt / 4), h = dt / n / 1000;
  for (let i = 0; i < n; i++) { a[vel] += (stiff * (to - a[key]) - c * a[vel]) * h; a[key] += a[vel] * h; }
  if (Math.abs(to - a[key]) < .02 && Math.abs(a[vel]) < .5) { a[key] = to; a[vel] = 0; return false; }
  return true;
}
function frame(now) {
  const dt = Math.min(34, now - last); last = now;
  const sorted = order(); let moving = false;
  sorted.forEach((a, i) => {
    let [x, y, r] = place(a, i, sorted.length);
    if (a === held && scene === 0) y = a.py;
    if (still) { Object.assign(a, { x, y, r, lit: +a.on }); return; }
    const own = a === held ? 1100 : a.new ? 120 : 230, soft = a === held ? .9 : a.new ? .86 : .8;
    const m = [spring(a, 'x', 'vx', x, dt, own, soft), spring(a, 'y', 'vy', y, dt, own, soft), spring(a, 'r', 'vr', r, dt, 260, .8), spring(a, 'lit', 'vl', +a.on, dt, 90, 1)].some(v => v);
    if (!m) a.new = false;
    moving ||= m;
  });
  paint(sorted); follow(sorted);
  if (moving || held) requestAnimationFrame(frame); else busy = false;
}
function paint(sorted) {
  if (!draw) return;
  const pieces = [{ box: [34, 400, 26, 114], corner: 26 }, { box: [1084, 26, 28, 18], corner: 18 }, { box: [560, 26, 160, 18], corner: 18, reach: 12 }];
  // What the drops hang from. It is only there in the first layout.
  if (scene === 0) pieces.push({ box: [586, 74, 502, 4], corner: 4, reach: 12 });
  for (const a of sorted) {
    if (scene === 0 && a.y > 84) pieces.push({ box: [a.x, (74 + a.y) / 2, 1.7, Math.max(1, (a.y - 74) / 2)], corner: 2, reach: 16 });
    pieces.push({ box: [a.x, a.y, a.r, a.r], corner: a.r, reach: scene === 0 ? 30 : scene === 2 && !a.new ? 0 : 16, hour: a.t / 1440, sky: scene === 0 ? Math.min(1, a.lit * 1.2) : 0, core: scene === 0 ? 0 : a.r * .42 * a.lit });
  }
  const cards = scene === 2 ? sorted.map((a, i) => { const c = cardAt(i); return { box: [c.x + c.w / 2, c.y + c.h / 2, c.w / 2, c.h / 2], hour: a.t / 1440, left: a.lit }; }) : [];
  const fresh = sorted.find(a => a.new);
  draw({ scene, cut: scene ? 0 : fresh ? clamp((fresh.y - 90) / 50) : 1, now: NOW / 1440, pieces, cards });
}

// Tapping switches, dragging sets the time in steps of five minutes.
const at = e => { const b = $('win').getBoundingClientRect(), k = 1120 / b.width; return [(e.clientX - b.left) * k, (e.clientY - b.top) * k]; };
const flip = a => { a.on = !a.on; write(); wake(); };
let from = null, dragged = false;
over.addEventListener('pointerdown', e => {
  const hit = e.target.closest('.hit'); if (!hit || scene === 2) return;
  const a = list.find(a => a.id == hit.dataset.id); from = [a, at(e), a.y]; dragged = false;
  over.setPointerCapture(e.pointerId);
});
over.addEventListener('pointermove', e => {
  if (!from) return;
  const [a, [x0, y0], ay] = from, [x, y] = at(e);
  if (!dragged && Math.hypot(x - x0, y - y0) < 5) return;
  dragged = true; held = a; a.on = true;
  let m;
  if (scene === 0) { a.py = clamp(ay + y - y0, 100, 74 + LOWEST); m = NOW + clamp(unhang(a.py - 74), 5, 1435); }
  else if (scene === 1) m = NOW + clamp((x - 92) / 988 * 1440, 5, 1435);
  else m = (Math.atan2(x - 586, 428 - y) / (2 * Math.PI) + .5) * 1440;
  a.t = Math.round(m / 5) * 5 % 1440;
  write(); wake();
});
const drop = () => { if (!from) return; const [a] = from; from = null; held = null; if (!dragged) flip(a); else { write(); wake(); } };
over.addEventListener('pointerup', drop); over.addEventListener('pointercancel', drop);
over.addEventListener('click', e => {
  const sw = e.target.closest('.sw'), hit = e.target.closest('.hit');
  if (sw) { flip(list.find(a => a.id == sw.dataset.sw)); over.querySelector(`[data-sw="${sw.dataset.sw}"]`).focus({ preventScroll: true }); }
  else if (hit && (scene === 2 || e.detail === 0)) { const n = hit.dataset.id; flip(list.find(a => a.id == n)); over.querySelector(`[data-id="${n}"]`).focus({ preventScroll: true }); }
});
over.addEventListener('pointerover', e => { const row = e.target.closest('.row')?.dataset.row; let m = false; for (const a of list) { const hot = a.id == row; m ||= !!a.hot !== hot; a.hot = hot; } if (m) wake(); });

// "15:30 stretch", "stretch 9", "tea in 20 min".
$('new').addEventListener('submit', e => {
  e.preventDefault();
  let s = $('say').value.trim(), t = null, m;
  if (m = s.match(/\bin (\d+) ?(m\w*|h\w*)/i)) t = NOW + m[1] * (/^h/i.test(m[2]) ? 60 : 1);
  else if ((m = s.match(/\b(?:at )?(\d{1,2})(?:[:.](\d{2}))?\b/)) && m[1] < 24 && (m[2] ?? 0) < 60) t = m[1] * 60 + +(m[2] ?? 0);
  if (t === null || list.length >= 12) { $('say').value = ''; $('say').placeholder = list.length >= 12 ? 'The sketch is full, press Start over' : 'It needs a time, like 15:30 stretch'; return; }
  const name = s.replace(m[0], '').trim() || 'Alarm';
  // It is pushed out of the bar it was typed in.
  list.push({ ...make(name[0].toUpperCase() + name.slice(1, 28), t % 1440, 'Once', true, 560, 30), r: 14, new: true });
  $('say').value = ''; write(); wake();
});

function show(n) {
  scene = n; held = null;
  $('tabs').innerHTML = LAYOUTS.map(([l, name], i) => `<button id="tab${l}" aria-pressed="${i === n}">${l}. ${name}</button>`).join('');
  $('about').textContent = LAYOUTS[n][2];
  over.style.opacity = 0; write(); wake();
  setTimeout(() => over.style.opacity = 1, still ? 0 : 200);
}
$('tabs').addEventListener('click', e => { const i = [...$('tabs').children].indexOf(e.target.closest('button')); if (i >= 0) { show(i); $('tabs').children[i].focus({ preventScroll: true }); } });
function reset() { list = START.map(([name, t, days, off], i) => make(name, t, days, !off, 72 + 130 * (i + .5), 90)); }
$('again').addEventListener('click', () => { reset(); show(scene); });
const fit = () => { $('win').style.transform = `scale(${$('stage').clientWidth / 1120})`; };
const ro = new ResizeObserver(fit); ro.observe($('stage')); fit();
if (!draw) $('about').insertAdjacentHTML('beforebegin', '<p>This browser has no WebGL 2, so the glass cannot be shown.</p>');
reset(); show(0);
}
