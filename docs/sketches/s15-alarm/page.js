{
const $ = id => document.getElementById(id);
let NOW, TODAY; // Sunday 27 December, 11:40
const DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
const ALL = [0, 1, 2, 3, 4, 5, 6], WORK = [0, 1, 2, 3, 4];
const START = [['Stretch', 750, ALL], ['Call mum', 825, []], ['Medicine', 835, ALL], ['Water the plants', 960, [0, 3]], ['Gym', 1095, WORK, 1], ['Start dinner', 1170, ALL], ['Take out the bins', 1260, [1]], ['Laundry', 1265, [6]], ['Charge the bike', 1275, [6]], ['Wind down', 1365, ALL], ['Wake up', 420, WORK]];
// The wide window and the narrow one: how wide, the ring (middle, radius, half its width), how big a
// drop is, where the list starts, and the rows (from the left, how wide).
const WIDE = { W: 1120, X: 586, Y: 428, R: 258, HW: 36, BIG: 21, FROM: 0, LIST: 56, EDGE: 52, RX: 226, RW: 720 };
const SLIM = { W: 420, X: 210, Y: 188, R: 104, HW: 19, BIG: 11, FROM: 316, LIST: 322, EDGE: 320, RX: 12, RW: 396 };
let { W, X, Y, R, HW, BIG, FROM, LIST, EDGE, RX, RW } = WIDE, slim = false;
const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
const pad = n => String(n).padStart(2, '0'), clock = t => pad(Math.floor(t / 60)) + ':' + pad(t % 60);
const esc = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const angle = t => (t / 1440 - .5) * 2 * Math.PI;

// Minutes until it rings, looking at its days.
function away(a) {
  if (a.left) return a.left;
  for (let d = 0; d < 8; d++) { const m = d * 1440 + a.t - NOW; if (m > 0 && (!a.days.length || a.days.includes((TODAY + d) % 7))) return m; }
}
function until(a) {
  if (!a.on) return a.spent ? 'Rang today' : 'Off';
  if (a.left) return `snoozed, ${a.left} min left`;
  const m = away(a), h = Math.floor(m / 60);
  return m < 60 ? `in ${m} min` : m < 1440 ? `in ${h} h${m % 60 ? ` ${m % 60} min` : ''}` : NOW + m < 2880 ? 'tomorrow' : `on ${DAYS[(TODAY + Math.floor((NOW + m) / 1440)) % 7]}`;
}
function repeat(a) {
  const d = [...a.days].sort(), is = l => d.length === l.length && l.every(x => d.includes(x));
  return !d.length ? 'Once' : is(ALL) ? 'Every day' : is(WORK) ? 'Weekdays' : is([5, 6]) ? 'Weekends' : d.length === 1 ? `Every ${DAYS[d[0]]}` : d.map(x => DAYS[x].slice(0, 3)).join(', ');
}

let list = [], heads = [], view = { v: 0, w: 0 }, rowsOn = false, id = 0, held = null, open = null, page = 'set', ghost = null, busy = false, last = 0;
const draw = Glass($('c')), over = $('over'), mid = $('mid'), rows = $('rows'), win = $('win');
const make = (name, t, days, on, x, y) => ({ id: ++id, name, t, days: [...days], on, sound: 0, snooze: true, nap: 9, col: 1, vc: 0, x, y, r: 6, ly: null, lit: 0, vx: 0, vy: 0, vr: 0, vl: 0, vly: 0, ry: null, rh: 68, vry: 0, vrh: 0, hot: 0, vh: 0, q: 0, vq: 0, hold: 0 });
const byTime = l => [...l].sort((a, b) => a.t - b.t || a.id - b.id);

// Moves sorted places apart until they are `gap` from each other, each as little as it can.
function apart(at, gap) {
  const blocks = [];
  at.forEach((v, i) => {
    let b = [v - i * gap, 1];
    while (blocks.length && blocks.at(-1)[0] >= b[0]) { const [s, n] = blocks.pop(); b = [(s * n + b[0] * b[1]) / (n + b[1]), n + b[1]]; }
    blocks.push(b);
  });
  return blocks.flatMap(([s, n]) => Array(n).fill(s)).map((s, i) => s + i * gap);
}
// Where every drop goes. One with room sits in the middle of the ring. Those too close in time get
// smaller and take two lanes, side by side, so that none covers another.
const FULL = 1440, near = a => away(a) <= 1440;
function arrange() {
  const all = byTime(list), gap = (a, b) => { const d = Math.abs(a - b) % FULL; return Math.min(d, FULL - d); };
  const px = 2 * Math.PI * R / FULL, k = BIG / 21, LANE = HW / 2, SMALL = slim ? 7.5 : 15;
  all.forEach(a => { a.at = a.t; a.tight = all.some(b => b !== a && gap(a.t, b.t) * px < 45 * k); });
  for (let round = 0; round < 4; round++) {
    const lanes = [[], []];
    all.filter(a => a.tight).sort((a, b) => (a === held) - (b === held) || a.id - b.id).forEach(a => {
      const cost = lanes.map(l => l.filter(b => gap(a.t, b.t) * px < 37 * k).length);
      a.lane = cost[1] < cost[0] ? 1 : 0; lanes[a.lane].push(a);
    });
    lanes.forEach((l, n) => {
      if (l.length < 2) return;
      l = byTime(l);
      // Start after the widest gap, so that midnight is no edge.
      let cut = 0, wide = -1;
      l.forEach((a, i) => { const g = (a.t - l.at(i - 1).t + FULL) % FULL; if (g > wide) { wide = g; cut = i; } });
      l = [...l.slice(cut), ...l.slice(0, cut)];
      const from = l[0].t, step = 35 * k / (2 * Math.PI * (R + (n ? -LANE : LANE)) / FULL);
      apart(l.map(a => (a.t - from + FULL) % FULL), step).forEach((v, i) => l[i].at = from + v);
    });
    const hit = all.filter(a => !a.tight && all.some(b => b.tight && gap(a.t, b.at) * px < 40 * k));
    if (!hit.length) break;
    hit.forEach(a => a.tight = true);
  }
  for (const a of all) {
    const w = angle(a.at), r = R + (a.tight ? (a.lane ? -LANE : LANE) : 0), size = a.tight ? SMALL : BIG;
    a.to = [X + r * Math.sin(w), Y - r * Math.cos(w), (a.on ? size : size * .62) + (a === held || a === open || slim && a.hover ? (a.tight ? 2 : 5) : 0)];
  }
  if (rowsOn || slim) line();
  // The names stand outside, on their own side of the ring, in order and never on each other.
  for (const right of [true, false]) {
    const side = all.filter(a => (a.t >= 720) === right); if (!right) side.reverse();
    const n = side.length, y = apart(side.map(a => Y - 318 * Math.cos(angle(a.t))), 38);
    side.forEach((a, i) => { a.right = right; a.lyTo = Math.max(80 + i * 38, Math.min(774 - (n - 1 - i) * 38, y[i])); a.ly ??= a.lyTo; });
  }
}

// The list: what rings next comes first, under the day it rings. Each drop is the switch of its row.
const tall = () => page === 'set' ? 268 : 252, soon = () => [...list].sort((a, b) => away(a) - away(b) || a.id - b.id);
function line() {
  let y = LIST, was = ''; heads = [];
  for (const a of soon()) {
    const d = Math.floor((NOW + away(a)) / 1440), day = d === 0 ? 'Today' : d === 1 ? 'Tomorrow' : 'Later';
    if (day !== was) { heads.push([day, y]); y += 48; was = day; }
    a.ryTo = y; a.rhTo = a === open ? tall() : 68; a.ry ??= y; y += a.rhTo + 8;
    if (!slim) a.to = [RX + RW - 50 + (a.on ? 13 : -13), y - a.rhTo - 8 + 34, a.on ? 19 : 13];
  }
  heads.end = y + (slim ? 68 : 12) - FROM;
}
const daysOf = a => `<div class="days" role="group" aria-label="Repeat">${DAYS.map((d, i) => `<button data-day="${i}" aria-label="${d}" aria-pressed="${a.days.includes(i)}">${d[0]}</button>`).join('')}</div>`;
const doOf = a => `<div class="do"><button id="gone">Delete</button><button id="flip">${a.on ? 'Turn off' : 'Turn on'}</button><button id="done" class="yes">Done</button></div>`;
const linesOf = a => `<button class="line" id="sound">Sound<i>${esc(soundOf(a))}</i></button><div class="line">Snooze<span class="nap ${a.snooze ? '' : 'no'}"><button id="less" aria-label="Snooze for less">\u2212</button><em id="long">${a.nap} min</em><button id="more" aria-label="Snooze for longer">+</button></span><button class="sw" id="snooze" role="switch" aria-checked="${a.snooze}" aria-label="Snooze"></button></div>`;
const soundsOf = a => SOUNDS.map((s, i) => `<button class="line" role="radio" data-sound="${i}" aria-checked="${a.sound === i}">${s}</button>`).join('') + `<button class="line" role="radio" data-sound="6" aria-checked="${a.sound === 6}">${esc(a.file ? a.file.name.slice(0, 26) : 'Choose a file\u2026')}</button>`;
const soundOf = a => a.sound === 6 ? a.file.name.slice(0, 26) : SOUNDS[a.sound];
const sum = a => rowsOn || slim ? repeat(a) : `${repeat(a)}, ${until(a).replace(/^O/, 'o')}`;
function writeRows() {
  arrange();
  const top = rows.scrollTop;
  rows.innerHTML = heads.map(([s, y]) => `<h2 style="transform:translateY(${y - FROM}px)">${s}</h2>`).join('') + `<div style="height:${heads.end}px"></div>` + soon().map(a => {
    const me = a === open;
    return `<div class="row ${a.on ? '' : 'off'}" data-row="${a.id}"><div class="head">${me ? `<input class="big" id="time" aria-label="Time" inputmode="numeric" maxlength="5" autocomplete="off" value="${clock(a.t)}">` : `<b>${clock(a.t)}</b>`}<p>${me ? `<input id="name" aria-label="Name" placeholder="Name it" maxlength="28" autocomplete="off" spellcheck="false" value="${esc(a.name)}">` : `<span>${esc(a.name || 'Alarm')}</span>`}<small${me ? ' id="sum"' : ''}>${repeat(a)}${slim && !me ? ', ' + until(a).replace(/^[OR]/, c => c.toLowerCase()) : ''}</small></p><small>${until(a)}</small></div><button class="knob" role="switch" aria-checked="${a.on}" aria-label="${esc(a.name || 'Alarm')} at ${clock(a.t)}"></button>`
      + (me ? `<div class="more">${page === 'set' ? daysOf(a) + linesOf(a) + doOf(a) : `<div class="sounds" role="radiogroup" aria-label="Sound">${soundsOf(a)}</div><div class="do"><button id="back" class="yes">Back</button></div>`}</div>` : '') + '</div>';
  }).join('');
  rows.scrollTop = top;
  for (const a of list) a.row = rows.querySelector(`[data-row="${a.id}"]`);
}

// The words around the ring.
function write() {
  if (rowsOn || slim) writeRows(); else arrange();
  $('bar').textContent = `${DAYS[TODAY].slice(0, 3)} ${clock(NOW)}`;
  over.className = (rowsOn ? 'hide ' : '') + (open || held ? 'busy' : ''); mid.className = rowsOn ? 'hide' : ''; rows.className = rowsOn || slim ? 'show' : '';
  const far = [[720, '12'], [1080, '18'], [0, '00'], [360, '06']].map(([t, s]) => `<div class="hour" style="transform:translate(${X + 204 * Math.sin(angle(t))}px,${Y - 204 * Math.cos(angle(t))}px)">${s}</div>`).join('');
  const n = angle(NOW);
  over.innerHTML = `<svg viewBox="0 0 ${W} 800" aria-hidden="true"><circle id="band" cx="${X}" cy="${Y}" r="${R}"/></svg>${far}<div class="now" style="transform:translate(${X + R * Math.sin(n)}px,${Y - R * Math.cos(n)}px) rotate(${n}rad)"></div>`
    + byTime(list).map(a => `<div class="t ${a.on ? '' : 'off'} ${a === open || a === held ? 'at' : ''}" data-of="${a.id}"><b>${clock(a.t)}</b><span>${esc(a.name || 'Alarm')}${a.on && !near(a) ? ', ' + DAYS[(TODAY + Math.floor((NOW + away(a)) / 1440)) % 7].slice(0, 3) : ''}</span></div><button class="hit" data-id="${a.id}" aria-label="${esc(a.name || 'Alarm')} at ${clock(a.t)}${a.on ? '' : ', off'}"></button>`).join('') + '<div class="ghost"></div>';
  for (const a of list) { a.hit = over.querySelector(`[data-id="${a.id}"]`); a.el = over.querySelector(`[data-of="${a.id}"]`); }
}
const SOUNDS = ['Drip', 'Glass', 'Bell', 'Tide', 'Chime', 'Pulse'];
// The middle: the next alarm, or the one that is open.
function middle() {
  if (rowsOn) { mid.innerHTML = ''; return; }
  const a = open ?? held;
  if (!open || slim) {
    const h = held ?? open ?? list.filter(a => a.on).sort((a, b) => away(a) - away(b))[0];
    mid.innerHTML = `<div class="hero" style="animation:none"><span>${h ? esc(h.name || 'New alarm') : 'No alarm is on'}</span><b class="big">${h ? clock(h.t) : '--:--'}</b><small>${h ? until(h) : 'Press the ring to add one'}</small></div>`;
  } else if (page === 'set') {
    mid.innerHTML = `<div class="set"><input class="name" id="name" aria-label="Name" placeholder="Name it" maxlength="28" autocomplete="off" spellcheck="false"><input class="big" id="time" aria-label="Time" inputmode="numeric" maxlength="5" autocomplete="off"><small id="sum"></small>
      ${daysOf(a)}${linesOf(a)}${doOf(a)}</div>`;
    $('name').value = a.name; refresh();
  } else {
    mid.innerHTML = `<div class="pick"><h2>Sound</h2><div role="radiogroup" aria-label="Sound">${soundsOf(a)}</div><div class="do"><button id="back" class="yes">Back</button></div></div>`;
  }
}
function refresh() {
  if (!open || slim) middle();
  if (!open) return;
  if (page !== 'set') return;
  if (document.activeElement !== $('time')) $('time').value = clock(open.t);
  $('sum').textContent = sum(open);
  win.querySelectorAll('[data-day]').forEach(b => b.setAttribute('aria-pressed', open.days.includes(+b.dataset.day)));
  $('flip').textContent = open.on ? 'Turn off' : 'Turn on';
}
const turnOn = (a, on) => { a.on = on; a.spent = false; a.left = 0; };
function show(a, focus) { if (open && open !== a) settle(); open = a; page = 'set'; write(); middle(); wake(); if (slim) rows.scrollTo({ top: a.ryTo - LIST - 48, behavior: still ? 'auto' : 'smooth' }); if (focus) $('name').focus({ preventScroll: true }); }
const settle = () => { if (open && !open.name) open.name = 'Alarm'; };
function close() { if (!open) return; settle(); open = null; write(); middle(); wake(); }
// Rewriting the rows must not lose the button that was pressed.
const changed = () => { const f = document.activeElement, k = f?.dataset?.day ? `[data-day="${f.dataset.day}"]` : f?.id && rows.contains(f) ? '#' + f.id : null; write(); refresh(); wake(); if (k) win.querySelector(k)?.focus({ preventScroll: true }); };
const turn = p => { page = p; if (rowsOn || slim) { write(); wake(); } else middle(); };
$('view').addEventListener('click', () => {
  rowsOn = !rowsOn; ghost = null; page = 'set'; icon();
  // They go one after the other, from the top row down.
  soon().forEach((a, i) => { if (rowsOn) a.ry = null; a.hold = performance.now() + 60 + i * 26; });
  write(); middle(); wake();
});
const icon = () => { $('view').innerHTML = `<span class="i">${rowsOn ? 'donut_large' : 'format_list_bulleted'}</span>`; $('view').setAttribute('aria-label', rowsOn ? 'Show the ring' : 'Show the list'); };
rows.addEventListener('scroll', () => paint());
rows.addEventListener('click', e => {
  const row = e.target.closest('.row'); if (!row) return close();
  const a = list.find(a => a.id == row.dataset.row);
  if (e.target.closest('.knob')) { turnOn(a, !a.on); changed(); }
  else if (e.target.closest('.head') && !e.target.closest('input')) a === open ? close() : show(a);
});
rows.addEventListener('pointerover', e => { const r = e.target.closest('.row')?.dataset.row; let m = false; for (const a of list) { const h = a.id == r ? 1 : 0; m ||= a.hover !== h; a.hover = h; } if (m) { if (slim) arrange(); wake(); } });
rows.addEventListener('pointerleave', () => { for (const a of list) a.hover = 0; if (slim) arrange(); wake(); });

// Springs with the app's little flow. The loop only runs while something moves.
const wake = () => { if (!busy) { busy = true; last = performance.now(); requestAnimationFrame(frame); } };
function spring(a, key, vel, to, dt, stiff, ratio) {
  const c = 2 * ratio * Math.sqrt(stiff), n = Math.ceil(dt / 4), h = dt / n / 1000;
  for (let i = 0; i < n; i++) { a[vel] += (stiff * (to - a[key]) - c * a[vel]) * h; a[key] += a[vel] * h; }
  if (Math.abs(to - a[key]) < .02 && Math.abs(a[vel]) < .5) { a[key] = to; a[vel] = 0; return false; }
  return true;
}
function frame(now) {
  const dt = Math.max(1, Math.min(34, now - last)); last = now; let moving = still ? (view.v = +rowsOn, false) : spring(view, 'v', 'w', +rowsOn, dt, 200, 1);
  for (const a of list) {
    const [x, y, r] = a.to;
    if (still) { Object.assign(a, { x, y, r, lit: +a.on, ly: a.lyTo, q: +(rowsOn || slim), col: +near(a), ry: a.ryTo ?? null, rh: a.rhTo ?? 68, hot: a.hover || a === open ? 1 : 0 }); continue; }
    if (now < a.hold) { moving = true; continue; }
    const own = a === held ? 1100 : a.new ? 120 : 260, soft = a === held ? .9 : .86;
    const m = [spring(a, 'col', 'vc', +near(a), dt, 90, 1), spring(a, 'q', 'vq', +(rowsOn || slim), dt, rowsOn ? 170 : 520, 1), spring(a, 'x', 'vx', x, dt, own, soft), spring(a, 'y', 'vy', y, dt, own, soft), spring(a, 'r', 'vr', r, dt, 260, .82), spring(a, 'lit', 'vl', +a.on, dt, 90, 1), spring(a, 'ly', 'vly', a.lyTo, dt, a === held ? 900 : 320, 1), a.ry !== null && spring(a, 'ry', 'vry', a.ryTo, dt, 260, .95), spring(a, 'rh', 'vrh', a.rhTo ?? 68, dt, 260, .95), spring(a, 'hot', 'vh', +!!(a.hover || a === open), dt, 400, 1)].some(v => v);
    if (!m) a.new = false;
    moving ||= m;
  }
  paint();
  if (moving) requestAnimationFrame(frame); else busy = false;
}
function paint() {
  const move = (e, x, y) => e.style.transform = `translate(${x}px,${y}px)`;
  for (const a of list) {
    if ((rowsOn || slim) && a.row) { a.row.style.transform = `translateY(${a.ry - FROM}px)`; a.row.style.height = a.rh + 'px'; }
    if (a.row) { a.row.style.opacity = clamp(a.q * 4 - 3); a.row.style.clipPath = a.q < .999 && !slim ? `inset(0 0 0 ${(a.x - a.r - RX) * (1 - clamp(a.q))}px)` : ''; }
    // A name shows up when its drop has landed.
    a.el.style.setProperty('--there', clamp(1 - a.q * 5) * (a === held || a.new ? 1 : clamp(1.6 - Math.hypot(a.x - a.to[0], a.y - a.to[1]) / 40)));
    const k = slim ? (a.tight ? 9 : 15) : a.tight ? 17 : 24;
    a.hit.style.width = a.hit.style.height = 2 * k + 'px'; move(a.hit, a.x - k, a.y - k);
    // As near to the ring as its height lets it.
    const dy = Math.max(0, Math.abs(a.ly - Y) - 17), x = Math.sqrt(Math.max(0, 304 * 304 - dy * dy)) + 8;
    a.el.style.textAlign = a.right ? 'left' : 'right'; move(a.el, a.right ? X + x : X - x - 140, a.ly);
  }
  mid.style.opacity = clamp(1 - view.v * 6); over.querySelectorAll('.hour,.now').forEach(e => e.style.opacity = clamp(1 - view.v * 6));
  rows.style.visibility = rowsOn || slim || list.some(a => a.q > .7) ? 'visible' : 'hidden';
  const g = over.querySelector('.ghost');
  if (ghost !== null) { const w = angle(ghost); g.textContent = clock(ghost); move(g, X + (R - HW - 26) * Math.sin(w), Y - (R - HW - 26) * Math.cos(w)); } else g.textContent = '';
  if (!draw) return;
  const pieces = slim ? [{ box: [210, 766, 144, 26], corner: 26 }, { box: [384, 26, 28, 18], corner: 18 }, { box: [216, 26, 124, 18], corner: 18, reach: 6 }] : [{ box: [34, 400, 26, 114], corner: 26 }, { box: [1084, 26, 28, 18], corner: 18 }, { box: [560, 26, 160, 18], corner: 18, reach: 6 }, { box: [374, 26, 18, 18], corner: 18 }];
  const top = rows.scrollTop, cards = []; rows.querySelectorAll('h2').forEach(h => h.style.opacity = slim ? 1 : clamp(view.v * 3 - 2));
  const last = clamp(Math.min(1, ...list.filter(a => !a.new).map(a => a.q)) * 4 - 3);
  for (const a of list) {
    // In a narrow window the ring and the list are both there, so the switch has a drop of its own.
    if (slim) {
      const y = a.ry - top, fall = clamp((EDGE + 22 - y - 34) / 16), r = (13 + 6 * a.lit) * (1 - fall);
      pieces.push({ box: [a.x, a.y, a.r, a.r], corner: a.r, reach: 3, core: a.r * (a === open || a === held ? .56 : .42) * a.lit * a.col });
      if (y + a.rh < EDGE - 10 || y > 800) continue;
      if (r > 1) pieces.push({ box: [RX + RW - 63 + 26 * a.lit, y + 34, r, r], corner: r, core: r * .42 * a.lit, dark: 1 });
      cards.push({ box: [RX + RW / 2, y + a.rh / 2, RW / 2, a.rh / 2], on: a.lit, hot: a.hot, open: 1 });
      continue;
    }
    // Under the toolbar a drop is gone.
    const q = clamp(a.q), y = a.y - top * q, r = a.new ? a.r : a.r * (1 - q * clamp((74 - y) / 16)), mix = (a, b) => a + (b - a) * q;
    // A row is its drop, opened wide. Going back to the ring it closes around the drop again.
    if (q > 0 && a.ry !== null) {
      const l = mix(a.x - a.r, RX), e = mix(a.x + a.r, RX + RW), h = mix(a.r, a.rh / 2), w = clamp(q * 10 - 9), m = y + (a.rh / 2 - 34) * q, m1 = a.ry + a.rh / 2 - top * q;
      const c = m + (m1 - m) * w; if (c + h > 40 && c - h < 800) cards.push({ box: [(l + e) / 2, c, (e - l) / 2, h], on: a.lit, hot: a.hot, open: q });
    }
    if (r < 1) continue;
    pieces.push({ box: [a.x, y, r, r], corner: r, reach: 6 * (1 - q), core: r * (!rowsOn && (a === open || a === held) ? .56 : .42) * a.lit * Math.max(a.col, last), dark: last });
  }
  if (ghost !== null) { const w = angle(ghost); const r = slim ? 5 : 9; pieces.push({ box: [X + R * Math.sin(w), Y - R * Math.cos(w), r, r], corner: r }); }
  draw({ view: clamp(view.v), wide: W, edge: EDGE, ring: [X, Y, R, HW], pieces, cards });
}

// Pressing the ring adds one, dragging sets the time in steps of five minutes, a tap opens it.
const at = e => { const b = $('win').getBoundingClientRect(), k = W / b.width; return [(e.clientX - b.left) * k, (e.clientY - b.top) * k]; };
const timeAt = ([x, y]) => Math.round((Math.atan2(x - X, Y - y) / (2 * Math.PI) + .5) * 288) * 5 % 1440;
let from = null, dragged = false;
over.addEventListener('pointerdown', e => {
  const name = e.target.closest('.t'), hit = e.target.closest('.hit'), p = at(e);
  if (e.target.id === 'band' && list.length < 18) {
    const t = timeAt(p), w = angle(t), a = make('', t, [], true, X + R * Math.sin(w), Y - R * Math.cos(w));
    if (open) { settle(); open = null; }
    list.push(a); ghost = null; held = a; from = [a, p, true]; dragged = false; write(); middle(); wake();
  } else if (hit || name) { from = [list.find(a => a.id == (hit?.dataset.id ?? name.dataset.of)), p, false]; dragged = false; }
  else { close(); return; }
  e.preventDefault(); document.activeElement?.blur?.(); over.setPointerCapture(e.pointerId);
});
over.addEventListener('pointermove', e => {
  const p = at(e);
  if (!from) { const g = e.target.id === 'band' && e.pointerType === 'mouse' ? timeAt(p) : null; if (g !== ghost) { ghost = g; paint(); } return; }
  const [a, p0] = from;
  if (!dragged && Math.hypot(p[0] - p0[0], p[1] - p0[1]) < 5) return;
  dragged = true; const t = timeAt(p);
  if (held === a && a.t === t) return;
  held = a; turnOn(a, true); a.t = t; if (open && open !== a) { settle(); open = null; }
  write(); refresh(); wake();
});
over.addEventListener('pointerleave', () => { if (ghost !== null) { ghost = null; paint(); } });
const drop = () => { if (!from) return; const [a, , fresh] = from; from = null; held = null; if (fresh) show(a, true); else if (!dragged) a === open ? close() : show(a); else { write(); refresh(); wake(); } };
over.addEventListener('pointerup', drop); over.addEventListener('pointercancel', drop);
over.addEventListener('click', e => { const hit = e.target.closest('.hit'); if (hit && e.detail === 0) show(list.find(a => a.id == hit.dataset.id), true); });

win.addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b || !open) return;
  const a = open;
  if (b.dataset.day) { const d = +b.dataset.day; a.days = a.days.includes(d) ? a.days.filter(x => x !== d) : [...a.days, d]; changed(); }
  else if (b.dataset.sound) { if (b.dataset.sound === '6') { $('file').click(); if (!a.file) return; } a.sound = +b.dataset.sound; win.querySelectorAll('[data-sound]').forEach(s => s.setAttribute('aria-checked', s === b)); play(a); }
  else if (b.id === 'sound') { turn('sound'); win.querySelector('[data-sound]'+'[aria-checked=true]').focus({ preventScroll: true }); }
  else if (b.id === 'back') { turn('set'); $('sound').focus({ preventScroll: true }); }
  else if (b.id === 'snooze') { a.snooze = !a.snooze; b.setAttribute('aria-checked', a.snooze); win.querySelector('.nap').classList.toggle('no', !a.snooze); }
  else if (b.id === 'less' || b.id === 'more') { const up = b.id === 'more', s = a.nap > 10 || up && a.nap === 10 ? 5 : 1; a.nap = Math.max(1, Math.min(60, a.nap + (up ? s : -s))); $('long').textContent = `${a.nap} min`; }
  else if (b.id === 'flip') { turnOn(a, !a.on); changed(); }
  else if (b.id === 'gone') { list = list.filter(x => x !== a); open = null; write(); middle(); wake(); }
  else if (b.id === 'done') close();
});
win.addEventListener('input', e => { if (e.target.id === 'name' && open) { open.name = e.target.value; open.el.lastChild.textContent = open.name || 'Alarm'; } });
const parse = s => { const m = s.trim().match(/^(\d{1,2})[:. ]?(\d{2})?$/); return m && m[1] < 24 && (m[2] ?? 0) < 60 ? m[1] * 60 + +(m[2] ?? 0) : null; };
win.addEventListener('focusin', e => { if (e.target.id === 'time') e.target.select(); });
win.addEventListener('focusout', e => { if (e.target.id === 'time' && open) { const t = parse(e.target.value); if (t !== null && t !== open.t) { open.t = t; turnOn(open, true); changed(); } if (open) e.target.value = clock(open.t); } });
win.addEventListener('keydown', e => { if (e.key === 'Enter' && e.target.matches('#name,#time')) { e.preventDefault(); e.target.blur(); if (e.target.id === 'name') close(); } });
win.addEventListener('wheel', e => { if (e.target.id === 'time') { e.preventDefault(); open.t = (open.t + (e.deltaY > 0 ? 1439 : 1)) % 1440; e.target.blur(); changed(); } }, { passive: false });
addEventListener('keydown', e => { if (e.key === 'Escape') { if (page === 'sound' && open) turn('set'); else close(); } });

// Stand-ins for the real sounds: [start, pitch, pitch at the end, length, loudness].
let audio = null;
const NOTES = [
  [[0, 520, 1250, .16, .5], [.34, 610, 1500, .14, .4], [.8, 470, 1120, .18, .5]],
  [[0, 1568, 1568, 1.3, .25], [.02, 2349, 2349, .8, .12], [.42, 2093, 2093, 1.4, .22]],
  [[0, 440, 440, 2, .32], [0, 1108, 1108, 1.2, .14], [0, 1864, 1864, .6, .08]],
  [[0, 196, 262, 1.4, .4], [.7, 247, 330, 1.5, .35]],
  [[0, 784, 784, .9, .28], [.2, 988, 988, .9, .28], [.4, 1175, 1175, 1.4, .28]],
  [[0, 660, 660, .16, .35], [.24, 660, 660, .16, .35], [.48, 880, 880, .3, .35]],
];
const track = new Audio();
function hush() { track.pause(); audio?.close(); audio = null; }
function play(a) {
  hush();
  if (a.sound === 6) { track.src = a.file.url; track.play().catch(() => {}); return; }
  const i = a.sound; try { audio = new AudioContext(); } catch { return; }
  for (const [s, f, to, len, loud] of NOTES[i]) {
    const o = audio.createOscillator(), g = audio.createGain(), t = audio.currentTime + .03 + s;
    o.frequency.setValueAtTime(f, t); o.frequency.exponentialRampToValueAtTime(to, t + len);
    g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(loud * .5, t + .012); g.gain.exponentialRampToValueAtTime(.0004, t + len);
    o.connect(g).connect(audio.destination); o.start(t); o.stop(t + len + .02);
  }
}

// "15:30 stretch", "stretch 9", "tea in 20 min".
$('new').addEventListener('submit', e => {
  e.preventDefault();
  let s = $('say').value.trim(), t = null, m;
  if (m = s.match(/\bin (\d+) ?(m\w*|h\w*)/i)) t = NOW + m[1] * (/^h/i.test(m[2]) ? 60 : 1);
  else if ((m = s.match(/\b(?:at )?(\d{1,2})(?:[:.](\d{2}))?\b/)) && m[1] < 24 && (m[2] ?? 0) < 60) t = m[1] * 60 + +(m[2] ?? 0);
  if (t === null || list.length >= 18) { $('say').value = ''; $('say').placeholder = list.length >= 18 ? 'The sketch is full, press Start over' : 'It needs a time, like 15:30 stretch'; return; }
  const name = s.replace(m[0], '').trim() || 'Alarm';
  list.push({ ...make(name[0].toUpperCase() + name.slice(1, 28), t % 1440, [], true, 560, 30), r: 14, new: true });
  $('say').value = ''; close(); changed();
});

$('file').addEventListener('change', e => { const f = e.target.files[0]; e.target.value = ''; if (!f || !open) return; open.file = { name: f.name, url: URL.createObjectURL(f) }; open.sound = 6; play(open); turn(page); });

// Time jumps to the next alarm, and it rings.
let rung = null, beat = 0;
const fall = Fall($('fall'), $('ringing'));
$('ring').addEventListener('click', () => {
  if (rung) return;
  const a = list.filter(a => a.on).sort((a, b) => away(a) - away(b))[0]; if (!a) return;
  if (open) close();
  const m = away(a), days = Math.floor((NOW + m) / 1440);
  for (const b of list) if (b.left) b.left = Math.max(1, b.left - m);
  NOW = (NOW + m) % 1440; TODAY = (TODAY + days) % 7; a.left = 0; rung = a;
  // What rang once is gone the next morning.
  if (days) list = list.filter(b => !b.spent);
  $('ringing').querySelector('span').textContent = a.name; $('ringing').querySelector('b').textContent = clock(a.t);
  $('nap').textContent = a.snooze ? `Snooze ${a.nap} min` : ''; $('nap').hidden = !a.snooze;
  changed(); fall.show(a.t / 1440, a.snooze);
  const once = () => { play(a); fall.beat(); }; setTimeout(() => { if (rung === a) { once(); beat = setInterval(once, 3200); } }, 380);
});
function answer(nap) {
  if (!rung) return;
  const a = rung; rung = null; clearInterval(beat); hush(); fall.hide();
  if (nap) a.left = a.nap; else if (!a.days.length) { a.on = false; a.spent = true; }
  changed();
}
$('stop').addEventListener('click', () => answer(false)); $('nap').addEventListener('click', () => answer(true));
$('slim').addEventListener('click', () => {
  slim = !slim; ({ W, X, Y, R, HW, BIG, FROM, LIST, EDGE, RX, RW } = slim ? SLIM : WIDE);
  open = held = ghost = null; rowsOn = false; page = 'set'; Object.assign(view, { v: 0, w: 0 });
  win.classList.toggle('narrow', slim); $('slim').setAttribute('aria-pressed', slim); $('slim').textContent = slim ? 'Wide window' : 'Narrow window';
  for (const a of list) a.ry = a.ly = null;
  icon(); write(); middle(); rows.scrollTop = 0;
  for (const a of list) { [a.x, a.y, a.r] = a.to; a.q = +slim; a.vq = a.vx = a.vy = a.vr = 0; }
  wake();
});
function reset() { rung = null; clearInterval(beat); hush(); fall.hide(); NOW = 11 * 60 + 40; TODAY = 6; open = held = ghost = null; list = START.map(([name, t, days, off]) => make(name, t, days, !off, X + R * Math.sin(angle(t)), Y - R * Math.cos(angle(t)))); write(); middle(); icon(); wake(); }
$('again').addEventListener('click', reset);
const fit = () => { $('desk').style.transform = `scale(${$('stage').clientWidth / 1120})`; };
const ro = new ResizeObserver(fit); ro.observe($('stage')); fit();
if (!draw) $('about').insertAdjacentHTML('beforebegin', '<p>This browser has no WebGL 2, so the glass cannot be shown.</p>');
reset();
}
