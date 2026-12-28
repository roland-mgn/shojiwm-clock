//! The alarms: the day as a ring of sky with noon at the top, where each alarm is a drop of water glass
//! at its hour, and the same as a list. On the way from one to the other each row closes around its
//! toggle, which is the drop that goes to its place on the ring. What an alarm is and when it rings is
//! in `alarms.rs`, what is set of one in `alarm_set.rs`, and the controls at the top in `alarm_bar.rs`.

use crate::alarm_set as set;
use crate::alarms::{self, Alarm, clock};
use crate::cards::{empty, fit, undoing};
use crate::controls::{icon, press};
use crate::edges::{Melt, melting};
use crate::material::{mix, step};
use crate::metrics::{INSET, TOOLBAR};
use crate::tabs::move_window;
use crate::sky;
use crate::sound::Playing;
use crate::stopwatch::{boxed, on_grid};
use crate::ui::{FACES, FONT, NUMERALS, Section, Ui, corner};
use crate::{time, timers};
use anti_webui::core::animation::request_frame;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;
use std::f32::consts::TAU;
use std::time::Duration;

/// As many as there is room for on the ring.
pub const MOST: usize = 40;
const DAY: f32 = alarms::DAY as f32;

/// A row of the list, one that is open, and what is between them.
pub const ROW: f32 = 68.0;
const OPEN: f32 = 254.0;
const APART: f32 = 0.0;
/// Over the first row of a day, with its name.
const HEAD: f32 = 48.0;
/// The middle of the toggle of a row from its right edge, how far its drop goes to each side of it, and
/// how big one is that comes from the ring to be it.
const SWITCH: f32 = 51.5;
const SLIDES: f32 = 11.0;
const KNOB: f32 = 15.0;
/// How far from the left the plus of the row for a new alarm is.
const PLUS: f32 = 34.0;
/// From one name around the ring to the next, and the least for a name in two lines.
const NAMES: f32 = 38.0;
const NAME_WIDE: f32 = 140.0;
/// The rows start this long after they were asked for, and each so much after the one above it, in
/// milliseconds.
const STARTS: (i64, i64) = (60, 26);

/// Something on a spring.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub at: f32,
    v: f32,
    pub to: f32,
}

impl Spot {
    pub fn new(at: f32) -> Self {
        Self { at, v: 0.0, to: at }
    }
    fn jump(&mut self) {
        (self.at, self.v) = (self.to, 0.0);
    }
    /// Moves it on by so many milliseconds. Whether it still moves.
    pub fn step(&mut self, ms: f32, stiff: f32, ratio: f32) -> bool {
        self.go(ms, stiff, ratio, 0.02)
    }
    /// The same for something that only goes from 0 to 1.
    pub fn step_fine(&mut self, ms: f32, stiff: f32, ratio: f32) -> bool {
        self.go(ms, stiff, ratio, 0.002)
    }
    /// It is there when it is this near.
    fn go(&mut self, ms: f32, stiff: f32, ratio: f32, near: f32) -> bool {
        let damp = 2.0 * ratio * stiff.sqrt();
        let count = (ms / 4.0).ceil().max(1.0);
        let h = ms / count / 1000.0;
        for _ in 0..count as usize {
            self.v += (stiff * (self.to - self.at) - damp * self.v) * h;
            self.at += self.v * h;
        }
        if (self.to - self.at).abs() < near && self.v.abs() < near * 25.0 {
            self.jump();
            return false;
        }
        true
    }
}

/// Where things are in the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Place {
    /// The middle of the ring, its radius, and half as wide as it is.
    x: f32,
    y: f32,
    r: f32,
    half: f32,
    /// How big a drop is, and one of those that are close to another.
    big: f32,
    small: f32,
    /// Whether there is room for the names around it.
    names: bool,
    /// Where the list is cut off at the top, and its first row; the left edge and the width of a row.
    from: f32,
    first: f32,
    left: f32,
    wide: f32,
    /// How low the names can go.
    floor: f32,
}

impl Place {
    /// In a window with the sections at the top.
    fn wide((w, h): (f32, f32)) -> Self {
        let (high, side) = ((h - TOOLBAR - 4.0) * 0.5, w * 0.5);
        let named = (high - 78.0).min(side - 160.0).min(400.0);
        let names = named >= 170.0;
        let out = if names { named } else { (high - 18.0).min(side - 22.0).max(60.0) };
        let half = (out * 0.1224).min(46.0);
        let big = (half * 0.5833).min(24.0);
        let wide = (w - 2.0 * INSET - 32.0).clamp(1.0, 720.0);
        let x = w * 0.5;
        Self {
            x,
            y: TOOLBAR + 4.0 + high,
            r: out - half,
            half,
            big,
            small: big / 1.4,
            names,
            from: 0.0,
            first: TOOLBAR + 4.0,
            left: x - wide * 0.5,
            wide,
            floor: h - 26.0,
        }
    }

    /// Over the bar at the bottom of a narrow window: a small ring and the list under it.
    fn low((w, h): (f32, f32)) -> Self {
        let out = (w * 0.293).min(h * 0.154).max(56.0);
        let half = out * 0.1545;
        let y = TOOLBAR + 13.0 + out;
        Self {
            x: w * 0.5,
            y,
            r: out - half,
            half,
            big: half * 0.58,
            small: half * 0.395,
            names: false,
            from: y + out + 5.0,
            first: y + out + 11.0,
            left: 12.0,
            wide: (w - 24.0).max(1.0),
            floor: h,
        }
    }

    fn now(ui: Ui) -> Self {
        let (size, t) = (ui.main(), ui.low.get().clamp(0.0, 1.0));
        let (a, b) = (Self::wide(size), Self::low(size));
        if t <= 0.0 {
            return a;
        }
        let m = |of: fn(&Self) -> f32| mix(of(&a), of(&b), t);
        Self {
            x: m(|p| p.x),
            y: m(|p| p.y),
            r: m(|p| p.r),
            half: m(|p| p.half),
            big: m(|p| p.big),
            small: m(|p| p.small),
            names: a.names && t < 0.5,
            from: m(|p| p.from),
            first: m(|p| p.first),
            left: m(|p| p.left),
            wide: m(|p| p.wide),
            floor: m(|p| p.floor),
        }
    }

    /// A point on the ring, or so far out from its middle line.
    fn on(&self, time: f32, out: f32) -> (f32, f32) {
        let (sin, cos) = angle(time).sin_cos();
        (self.x + (self.r + out) * sin, self.y - (self.r + out) * cos)
    }

    /// The time that a point is at, in steps of five minutes.
    fn time(&self, (x, y): (f32, f32)) -> i16 {
        let turn = (x - self.x).atan2(self.y - y) / TAU + 0.5;
        ((turn * DAY / 5.0).round() as i16 * 5).rem_euclid(alarms::DAY)
    }

    fn is_on(&self, (x, y): (f32, f32)) -> bool {
        ((x - self.x).hypot(y - self.y) - self.r).abs() <= self.half
    }

    /// How much smaller than it should be what is set of an alarm has to be, to fit in the ring.
    fn fits(&self) -> f32 {
        ((self.r - self.half) / 222.0).min(1.0)
    }
}

/// Noon is at the top.
fn angle(time: f32) -> f32 {
    (time / DAY - 0.5) * TAU
}

/// Moves places that are in order apart until there is `gap` between them, each as little as it can.
fn apart(at: &[f32], gap: f32) -> Vec<f32> {
    // What touches moves as one: where it starts, and how many are in it.
    let mut blocks: Vec<(f32, f32)> = Vec::new();
    for (n, at) in at.iter().enumerate() {
        let mut b = (at - n as f32 * gap, 1.0);
        while let Some(last) = blocks.last().copied().filter(|l| l.0 >= b.0) {
            blocks.pop();
            let count = last.1 + b.1;
            b = ((last.0 * last.1 + b.0 * b.1) / count, count);
        }
        blocks.push(b);
    }
    (blocks.iter())
        .flat_map(|(start, count)| std::iter::repeat_n(*start, *count as usize))
        .enumerate()
        .map(|(n, start)| start + n as f32 * gap)
        .collect()
}

/// How an alarm is shown now.
#[derive(Clone, Debug)]
struct Body {
    id: u64,
    x: Spot,
    y: Spot,
    r: Spot,
    /// How far it is on, and how far its colour is that of one that rings within a day.
    lit: Spot,
    near: Spot,
    /// How far it has opened into its row.
    row: Spot,
    /// The top of the row and how high it is, and how far it is lit up.
    top: Spot,
    high: Spot,
    hot: Spot,
    picked: Spot,
    /// Where its name is, and on which side.
    name: Spot,
    right: bool,
    /// It waits for its turn until then.
    hold: i64,
    /// It is close to others, and in which of the two lanes it is.
    tight: bool,
    inner: bool,
    /// It comes from the bar.
    fresh: bool,
    gone: bool,
}

impl Body {
    /// How much of a card its row has: open, picked or under the pointer.
    fn card(&self) -> f32 {
        self.hot.at.max(self.picked.at).clamp(0.0, 1.0)
    }
}

/// What `Stage::arrange` goes by.
struct Shown<'a> {
    list: &'a [Alarm],
    now: i64,
    zone: jiff::tz::TimeZone,
    place: Place,
    low: bool,
    rows: bool,
    open: Option<u64>,
    held: Option<u64>,
    hover: Option<u64>,
    picked: &'a [u64],
}

/// Everything that moves.
#[derive(Clone, Debug, Default)]
pub struct Stage {
    bodies: Vec<Body>,
    /// How far the ring has become a list.
    view: Spot,
    place: Place,
    /// The days in the list and where each starts, and how high all of it is.
    heads: Vec<(&'static str, f32)>,
    tall: f32,
    /// Where the last alarm in it ends.
    end: f32,
    /// The names on the left and on the right have only room for one line.
    lines: [bool; 2],
    last: i64,
    runs: bool,
}

/// Alarms in the order of the day.
fn by_time(list: &[Alarm]) -> Vec<&Alarm> {
    let mut all: Vec<&Alarm> = list.iter().collect();
    all.sort_by_key(|a| (a.time, a.id));
    all
}

impl Stage {
    fn body(&self, id: u64) -> Option<&Body> {
        self.bodies.iter().find(|b| b.id == id)
    }

    /// How much of the line under a row there is: none next to a row that has a card.
    fn line(&self, b: &Body) -> f32 {
        let end = b.top.to + b.high.to;
        let next = self.bodies.iter().find(|n| !n.gone && (n.top.to - end).abs() < 0.5);
        (1.0 - b.card().max(next.map_or(0.0, Body::card))).max(0.0)
    }

    /// Says where everything goes.
    fn arrange(&mut self, s: &Shown) {
        let p = s.place;
        let listed = s.rows || s.low;
        self.view.to = if s.rows && !s.low { 1.0 } else { 0.0 };
        for b in &mut self.bodies {
            b.gone = !s.list.iter().any(|a| a.id == b.id);
            if b.gone {
                b.r.to = 0.0;
            }
        }
        for a in s.list.iter() {
            if self.body(a.id).is_none() {
                let (x, y) = p.on(f32::from(a.time), 0.0);
                self.bodies.push(Body {
                    id: a.id,
                    x: Spot::new(x),
                    y: Spot::new(y),
                    r: Spot::new(6.0),
                    lit: Spot::new(0.0),
                    near: Spot::new(0.0),
                    row: Spot::new(if s.low { 1.0 } else { 0.0 }),
                    top: Spot::new(f32::NAN),
                    high: Spot::new(ROW),
                    hot: Spot::new(0.0),
                    picked: Spot::new(0.0),
                    name: Spot::new(f32::NAN),
                    right: false,
                    hold: 0,
                    tight: false,
                    inner: false,
                    fresh: false,
                    gone: false,
                });
            }
        }
        self.drops(s);
        self.names(s);
        self.rows(s, listed);
        for b in self.bodies.iter_mut().filter(|b| !b.gone) {
            let Some(a) = s.list.iter().find(|a| a.id == b.id) else {
                continue;
            };
            let yes = |on: bool| if on { 1.0 } else { 0.0 };
            let active = s.open == Some(a.id) || s.hover == Some(a.id);
            b.lit.to = yes(a.on);
            b.near.to = yes(a.is_near(s.now, &s.zone));
            b.row.to = yes(listed);
            b.hot.to = yes(active);
            b.picked.to = yes(s.picked.contains(&a.id));
        }
    }

    /// One with room is in the middle of the ring. Those too close in time get smaller and take two
    /// lanes, side by side, so that none covers another.
    fn drops(&mut self, s: &Shown) {
        let (p, all) = (s.place, by_time(s.list));
        let around = |a: f32, b: f32| {
            let d = (a - b).rem_euclid(DAY);
            d.min(DAY - d)
        };
        let px = TAU * p.r.max(1.0) / DAY;
        let k = p.big / 21.0;
        let lane = |inner: bool| if inner { -p.half * 0.5 } else { p.half * 0.5 };
        let time = |n: usize| f32::from(all[n].time);
        let count = all.len();
        let mut at: Vec<f32> = (0..count).map(time).collect();
        let mut inner = vec![false; count];
        let close = |a: usize, b: usize| a != b && around(time(a), time(b)) * px < 49.0 * k;
        let mut tight: Vec<bool> = (0..count).map(|a| (0..count).any(|b| close(a, b))).collect();
        // One that is pushed can get close to another one.
        for _ in 0..4 {
            let mut lanes: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
            // What is held gives way to those that are there.
            let mut order: Vec<usize> = (0..count).filter(|n| tight[*n]).collect();
            order.sort_by_key(|n| (s.held == Some(all[*n].id), all[*n].id));
            for n in order {
                let taken = |l: &Vec<usize>| {
                    l.iter().filter(|o| around(time(n), time(**o)) * px < 37.0 * k).count()
                };
                inner[n] = taken(&lanes[1]) < taken(&lanes[0]);
                lanes[usize::from(inner[n])].push(n);
            }
            for (side, l) in lanes.iter_mut().enumerate() {
                if l.len() < 2 {
                    continue;
                }
                l.sort_unstable();
                // It starts after the widest gap, so that midnight is no edge.
                let before = |i: usize| l[(i + l.len() - 1) % l.len()];
                let cut = (0..l.len())
                    .max_by_key(|i| (time(l[*i]) - time(before(*i))).rem_euclid(DAY) as i32)
                    .unwrap_or(0);
                l.rotate_left(cut);
                let from = time(l[0]);
                let step = 35.0 * k / (TAU * (p.r + lane(side == 1)).max(1.0) / DAY);
                let places: Vec<f32> = l.iter().map(|n| (time(*n) - from).rem_euclid(DAY)).collect();
                for (n, to) in l.iter().zip(apart(&places, step)) {
                    at[*n] = from + to;
                }
            }
            let hit: Vec<usize> = (0..count)
                .filter(|a| !tight[*a])
                .filter(|a| (0..count).any(|b| tight[b] && around(time(*a), at[b]) * px < 40.0 * k))
                .collect();
            if hit.is_empty() {
                break;
            }
            hit.iter().for_each(|n| tight[*n] = true);
        }
        for (n, a) in all.iter().enumerate() {
            let Some(b) = self.bodies.iter_mut().find(|b| b.id == a.id) else {
                continue;
            };
            (b.tight, b.inner) = (tight[n], inner[n]);
            let to = p.on(at[n], if tight[n] { lane(inner[n]) } else { 0.0 });
            (b.x.to, b.y.to) = to;
            let size = if tight[n] { p.small } else { p.big };
            let active = s.held == Some(a.id)
                || s.open == Some(a.id)
                || s.low && s.hover == Some(a.id)
                || s.picked.contains(&a.id);
            let more = if !active { 0.0 } else if tight[n] { p.big * 0.1 } else { p.big * 0.24 };
            b.r.to = if a.on { size } else { size * 0.62 } + more;
        }
    }

    /// The names are outside, each on its own side of the ring, in order and never on each other.
    fn names(&mut self, s: &Shown) {
        let (p, all) = (s.place, by_time(s.list));
        for right in [false, true] {
            let mut side: Vec<&Alarm> =
                all.iter().copied().filter(|a| (a.time >= alarms::DAY / 2) == right).collect();
            if !right {
                side.reverse();
            }
            let (top, more) = (TOOLBAR + 28.0, side.len().saturating_sub(1).max(1) as f32);
            let gap = NAMES.min((p.floor - top) / more);
            self.lines[usize::from(right)] = gap < NAMES - 6.0;
            let out = p.half + 24.0;
            let at: Vec<f32> = side.iter().map(|a| p.on(f32::from(a.time), out).1).collect();
            for (n, (a, y)) in side.iter().zip(apart(&at, gap)).enumerate() {
                let Some(b) = self.bodies.iter_mut().find(|b| b.id == a.id) else {
                    continue;
                };
                let left = (side.len() - 1 - n) as f32;
                b.right = right;
                b.name.to = y.min(p.floor - left * gap).max(top + n as f32 * gap);
                if b.name.at.is_nan() {
                    b.name.jump();
                }
            }
        }
    }

    /// What rings next comes first, under the day it rings. Each drop becomes the toggle of its row.
    fn rows(&mut self, s: &Shown, listed: bool) {
        let p = s.place;
        let mut all: Vec<&Alarm> = s.list.iter().collect();
        all.sort_by_key(|a| (a.would(s.now, &s.zone), a.id));
        let mut y = p.first;
        self.heads.clear();
        for a in all {
            let day = match a.days_away(s.now, &s.zone) {
                0 => "Today",
                1 => "Tomorrow",
                _ => "Later",
            };
            if self.heads.last().is_none_or(|h| h.0 != day) {
                self.heads.push((day, y));
                y += HEAD;
            }
            let high = if s.open == Some(a.id) { OPEN } else { ROW };
            if let Some(b) = self.bodies.iter_mut().find(|b| b.id == a.id) {
                (b.top.to, b.high.to) = (y, high);
                if b.top.at.is_nan() || !listed {
                    b.top.jump();
                }
                if s.rows && !s.low {
                    b.x.to = p.left + p.wide - SWITCH + if a.on { SLIDES } else { -SLIDES };
                    b.y.to = y + ROW * 0.5;
                    b.r.to = KNOB;
                }
            }
            y += high + APART;
        }
        // Under the last one is the row for a new one.
        self.end = y;
        self.tall = y + ROW;
    }

    /// Puts everything where it goes, without moving there.
    fn jump(&mut self) {
        self.view.jump();
        self.bodies.retain(|b| !b.gone);
        for b in &mut self.bodies {
            b.hold = 0;
            b.fresh = false;
            for s in [
                &mut b.x, &mut b.y, &mut b.r, &mut b.lit, &mut b.near, &mut b.row, &mut b.top,
                &mut b.high, &mut b.hot, &mut b.picked, &mut b.name,
            ] {
                s.jump();
            }
        }
    }

    /// Moves everything on to a moment. Whether something still moves.
    fn step(&mut self, now: i64, held: Option<u64>, rows: bool) -> bool {
        let ms = (now - self.last).clamp(1, 34) as f32;
        self.last = now;
        let mut moves = self.view.step_fine(ms, 200.0, 1.0);
        for b in &mut self.bodies {
            if now < b.hold {
                moves = true;
                continue;
            }
            let held = held == Some(b.id);
            let (own, soft) = match (held, b.fresh) {
                (true, _) => (1100.0, 0.9),
                (_, true) => (120.0, 0.86),
                _ => (260.0, 0.86),
            };
            let mut on = b.near.step_fine(ms, 90.0, 1.0);
            on |= b.row.step_fine(ms, if rows { 170.0 } else { 520.0 }, 1.0);
            on |= b.x.step(ms, own, soft);
            on |= b.y.step(ms, own, soft);
            on |= b.r.step(ms, 260.0, 0.82);
            on |= b.lit.step_fine(ms, 90.0, 1.0);
            on |= b.name.step(ms, if held { 900.0 } else { 320.0 }, 1.0);
            on |= b.top.step(ms, 260.0, 0.95);
            on |= b.high.step(ms, 260.0, 0.95);
            on |= b.hot.step_fine(ms, 400.0, 1.0);
            on |= b.picked.step_fine(ms, 400.0, 1.0);
            b.fresh &= on;
            moves |= on;
        }
        self.bodies.retain(|b| !b.gone || b.r.at > 0.5);
        moves
    }
}

/// What the section knows. Everything in it is a handle, so it is copied around.
#[derive(Clone, Copy)]
pub struct Alarms {
    pub list: Signal<Vec<Alarm>>,
    /// The list is shown instead of the ring, where there isn't room for both.
    pub rows: Signal<bool>,
    /// The alarm that is open to be set, whether its sound is being picked, and whether its name should
    /// be typed right away.
    pub open: Signal<Option<u64>>,
    pub sounds: Signal<bool>,
    pub naming: Signal<bool>,
    /// The one that is being dragged, the one the pointer is on, and the time that it is over.
    held: Signal<Option<u64>>,
    hover: Signal<Option<u64>>,
    ghost: Signal<Option<i16>>,
    pub picked: Signal<Vec<u64>>,
    /// What there was before some were deleted, until it can no longer be brought back.
    removed: Signal<Option<Vec<Alarm>>>,
    scrolled: Signal<f32>,
    scroller: NodeRef,
    stage: Signal<Stage>,
    /// The sound that is being tried.
    pub playing: Signal<Option<Playing>>,
}

pub fn now() -> i64 {
    time::now().as_millisecond()
}

impl Alarms {
    pub fn new() -> Self {
        let mut list = alarms::load();
        list.retain(|a| !a.is_old(now(), &time::here()));
        Self {
            list: signal(list),
            rows: signal(crate::store::read(VIEW).is_some_and(|v| v.trim() == "list")),
            open: signal(None),
            sounds: signal(false),
            naming: signal(false),
            held: signal(None),
            hover: signal(None),
            ghost: signal(None),
            picked: signal(Vec::new()),
            removed: signal(None),
            scrolled: signal(0.0),
            scroller: node_ref(),
            stage: signal(Stage::default()),
            playing: signal(None),
        }
    }

    pub fn keep(&self) {
        self.list.with_untracked(|l| alarms::save(l));
    }

    /// Changes one of them, and keeps it.
    pub fn change(&self, id: u64, f: impl FnOnce(&mut Alarm, i64)) {
        self.list.update(|l| {
            if let Some(a) = l.iter_mut().find(|a| a.id == id) {
                f(a, now());
            }
        });
        self.keep();
    }

    fn new_id(&self) -> u64 {
        self.list.with_untracked(|l| l.iter().map(|a| a.id).max().unwrap_or(0) + 1)
    }

    pub fn is_full(&self) -> bool {
        self.list.with(|l| l.len() >= MOST)
    }

    /// Adds one at the next full hour and opens it. Its drop comes out of the plus at `from`.
    fn add(&self, ui: Ui, from: (f32, f32)) {
        let id = self.new_id();
        let zoned = now_zoned();
        self.close();
        self.list.update(|l| l.push(Alarm::new(id, String::new(), next_hour(zoned.hour()), now())));
        self.keep();
        self.show(id, true);
        self.stage.update_untracked(|s| {
            if let Some(b) = s.bodies.iter_mut().find(|b| b.id == id) {
                (b.x.at, b.y.at, b.r.at, b.fresh) = (from.0, from.1, 14.0, true);
            }
        });
        wake(ui);
        // Its row is somewhere further up, by when it rings. Where that is comes with the next frame.
        let all = *self;
        set_timeout(Duration::from_millis(16), move || all.scroll_to(id));
    }

    /// Scrolls the list to the row of an alarm, with the name of its day over it.
    fn scroll_to(&self, id: u64) {
        let first = untrack(|| self.stage.with(|s| s.body(id).map_or(0.0, |b| b.top.to) - s.place.first - HEAD));
        self.scroller.scroll_to(0.0, first.max(0.0));
    }

    pub fn show(&self, id: u64, naming: bool) {
        batch(|| {
            self.sounds.set_if_changed(false);
            self.naming.set(naming);
            self.open.set(Some(id));
        });
        self.playing.set(None);
    }

    pub fn close(&self) {
        batch(|| {
            self.open.set_if_changed(None);
            self.sounds.set_if_changed(false);
        });
        self.playing.set(None);
    }

    pub fn remove(&self, ids: &[u64]) {
        let before = self.list.get_untracked();
        batch(|| {
            self.close();
            self.list.update(|l| l.retain(|a| !ids.contains(&a.id)));
            self.picked.set(Vec::new());
            // Several in a row come back together.
            let mut was = self.removed.get_untracked().unwrap_or_default();
            was.retain(|a| !before.iter().any(|b| b.id == a.id));
            was.extend(before);
            self.removed.set(Some(was));
        });
        self.keep();
    }

    fn undo(&self) {
        let Some(mut was) = self.removed.get_untracked() else {
            return;
        };
        let list = self.list.get_untracked();
        was.retain(|a| !list.iter().any(|b| b.id == a.id));
        was.extend(list);
        batch(|| {
            self.list.set(was);
            self.removed.set(None);
        });
        self.keep();
    }

    pub fn pick(&self, id: u64) {
        self.picked.update(|l| match l.iter().position(|p| *p == id) {
            Some(n) => {
                l.remove(n);
            }
            None => l.push(id),
        });
    }

    /// From the ring to the list and back. They go one after the other, from the top row down.
    pub fn turn(&self) {
        let rows = !self.rows.get_untracked();
        crate::store::keep(VIEW, if rows { "list" } else { "ring" });
        batch(|| {
            self.ghost.set(None);
            self.hover.set(None);
            self.sounds.set_if_changed(false);
            self.stage.update_untracked(|s| {
                let mut order: Vec<(f32, u64)> = s.bodies.iter().map(|b| (b.top.to, b.id)).collect();
                order.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (n, (_, id)) in order.iter().enumerate() {
                    if let Some(b) = s.bodies.iter_mut().find(|b| b.id == *id) {
                        b.hold = timers::now() + STARTS.0 + n as i64 * STARTS.1;
                    }
                }
            });
            self.rows.set(rows);
        });
    }

    /// Escape: ends what is open. Whether something was.
    pub fn escape(&self) -> bool {
        if self.open.get_untracked().is_none() {
            return false;
        }
        if self.sounds.get_untracked() {
            self.sounds.set(false);
            self.playing.set(None);
        } else {
            self.close();
        }
        true
    }

    fn one(&self, id: u64) -> Memo<Alarm> {
        let list = self.list;
        // It stays what it was while it goes away.
        let last = std::cell::RefCell::new(Alarm::new(id, String::new(), 0, 0));
        memo(move || {
            list.with(|l| {
                if let Some(a) = l.iter().find(|a| a.id == id) {
                    last.replace(a.clone());
                }
            });
            last.borrow().clone()
        })
    }
}

fn now_zoned() -> jiff::Zoned {
    time::now().to_zoned(time::here())
}

/// The next full hour, in minutes of the day.
fn next_hour(hour: i8) -> i16 {
    (i16::from(hour) + 1) % 24 * 60
}

/// Which of the two was looked at last.
const VIEW: &str = "alarm-view";

/// Has things move until they are where they go.
fn wake(ui: Ui) {
    let stage = ui.alarms.stage;
    let sleeps = stage.update_untracked(|s| {
        let sleeps = !s.runs;
        if sleeps {
            (s.runs, s.last) = (true, timers::now());
        }
        sleeps
    });
    if sleeps {
        request_frame(move |_| frame(ui));
    }
}

fn frame(ui: Ui) {
    let all = ui.alarms;
    let (held, rows) = (all.held.get_untracked(), all.rows.get_untracked());
    let seen = ui.section.get_untracked() == Section::Alarm;
    let moves = all.stage.update(|s| {
        s.runs = seen && s.step(timers::now(), held, rows);
        s.runs
    });
    if moves {
        request_frame(move |_| frame(ui));
    }
}

/// Follows whether the section is open, the day, and what the helper changes.
pub fn follow_it(ui: Ui) {
    let all = ui.alarms;
    effect(move || {
        ui.section.get();
        untrack(|| {
            all.close();
            all.held.set(None);
            all.hover.set(None);
            all.ghost.set(None);
            ui.edit(false);
        });
    });
    effect(move || {
        if !ui.editing.get() {
            all.picked.set(Vec::new());
        } else {
            untrack(|| all.close());
        }
    });
    // What rang once is gone the next morning.
    effect(move || {
        ui.minute.get();
        let old = |a: &Alarm| a.is_old(now(), &time::here());
        if all.list.with_untracked(|l| l.iter().any(old)) {
            all.list.update(|l| l.retain(|a| !old(a)));
            all.keep();
        }
    });
    effect(move || {
        if all.removed.get().is_some() {
            set_timeout(Duration::from_secs(8), move || all.removed.set(None));
        }
    });
}

/// What the file says, where others changed it.
pub fn reload(ui: Ui) {
    let all = ui.alarms;
    let list = alarms::load();
    if all.held.get_untracked().is_some() || all.list.with_untracked(|l| *l == list) {
        return;
    }
    batch(|| {
        if all.open.get_untracked().is_some_and(|id| !list.iter().any(|a| a.id == id)) {
            all.close();
        }
        all.list.set(list);
    });
}

pub const PIECES: usize = 56;
const ROWS: usize = 32;

#[derive(ShaderParams, Clone, Copy, PartialEq)]
struct Params {
    /// The middle of the ring, its radius and half as wide as it is.
    ring: [f32; 4],
    /// How far it has become a list, where that is cut off in a narrow window, and how many drops and
    /// rows there are.
    view: [f32; 4],
    /// How the sun goes, see `sky::day`, and the theme.
    sun: [f32; 4],
    /// As in `water.wgsl`.
    lens: [f32; 4],
    look: [f32; 4],
    /// The corners of a row, and where the box of all this starts in the window.
    shape: [f32; 4],
    ground: [f32; 3],
    card: [f32; 3],
    raised: [f32; 3],
    accent: [f32; 3],
    deep: [f32; 3],
    pale: [f32; 3],
    /// The middle of each drop, how big it is and what is in it.
    drops: [[f32; 4]; PIECES],
    /// How far each reaches for the others, and whether it is picked.
    inks: [[f32; 4]; PIECES],
    /// The middle and half the size of each row, and how far it is on, lit up, open, and picked.
    rows: [[f32; 4]; ROWS],
    states: [[f32; 4]; ROWS],
    keys: [[f32; 4]; sky::TABLE],
    /// As in `melt.wgsl`.
    ends: [f32; 4],
    much: [f32; 2],
}

/// The shadows of the drops, and how far one that is dragged or grows sticks out of the ring.
const AROUND: f32 = 60.0;

static RING: Shader<Params> =
    Shader::new("alarm", concat!(include_str!("shaders/melt.wgsl"), include_str!("shaders/alarm.wgsl")));

#[derive(ShaderParams, Clone, Copy, PartialEq)]
struct Cores {
    origin: [f32; 2],
    count: f32,
    accent: [f32; 3],
    drops: [[f32; 4]; PIECES],
    inks: [[f32; 4]; PIECES],
}

/// What is in the drops, where ShojiWM draws their glass.
static CORES: Shader<Cores> = Shader::new("alarm cores", include_str!("shaders/cores.wgsl"));

pub fn preload() {
    CORES.preload();
    RING.preload();
}

fn rgb3(c: Color) -> [f32; 3] {
    [c.r, c.g, c.b]
}

/// The drops of the ring as glass that ShojiWM draws, and what is in them. `from` is where their box
/// starts in the window.
fn cores(ui: Ui, from: Memo<[f32; 4]>, drawn: Memo<Params>) -> Div {
    let glass = move || {
        if !glass_available() {
            return Vec::new();
        }
        let ([left, top, ..], p, dark) = (from.get(), drawn.get(), ui.pal.get().dark);
        // Next to each other in the list as they are on the ring, so that they can join.
        let mut all: Vec<[f32; 4]> = p.drops.into_iter().filter(|d| d[2] >= 1.0).collect();
        let [x, y, ..] = p.ring;
        all.sort_by(|a, b| (a[0] - x).atan2(y - a[1]).total_cmp(&(b[0] - x).atan2(y - b[1])));
        let near = |a: &[f32; 4], b: &[f32; 4]| (a[0] - b[0]).hypot(a[1] - b[1]) < a[2] + b[2] + 8.0;
        all.chunks(8)
            .map(|group| {
                let pieces: Vec<GlassPiece> = (group.iter().enumerate())
                    .map(|(n, d)| GlassPiece {
                        rect: [d[0] - d[2] - left, d[1] - d[2] - top, 2.0 * d[2], 2.0 * d[2]],
                        radius: d[2],
                        ink: dark,
                        reach: if n > 0 && near(&group[n - 1], d) { 5.0 } else { 0.0 },
                        ..GlassPiece::default()
                    })
                    .collect();
                Glass::new("clear", pieces)
            })
            .collect()
    };
    div().absolute().plane(FACES).pointer_events_none().dyn_style(move |s| boxed(s, from.get())).glass(glass).fill(move || {
        if !glass_available() {
            return None;
        }
        let ([x, y, ..], p) = (from.get(), drawn.get());
        let count = p.drops.iter().take_while(|d| d[2] > 0.0).count() as f32;
        Some(CORES.params(Cores { origin: [x, y], count, accent: p.accent, drops: p.drops, inks: p.inks }))
    })
}

fn paint(
    ui: Ui,
    sun: Memo<([f32; 3], [[f32; 4]; sky::TABLE])>,
    from: (f32, f32),
    melt: Memo<Melt>,
) -> Params {
    let all = ui.alarms;
    let (m, p) = (ui.mats.get().water, ui.pal.get());
    let (low, rows_on) = (ui.narrow.get(), all.rows.get());
    let (open, held) = (all.open.get(), all.held.get());
    let (h, scrolled) = (ui.main().1, all.scrolled.get());
    let (mut drops, mut inks) = ([[0.0; 4]; PIECES], [[0.0; 4]; PIECES]);
    let (mut rows, mut states) = ([[0.0; 4]; ROWS], [[0.0; 4]; ROWS]);
    let (mut count, mut lines) = (0, 0);
    let mut drop = |at: [f32; 4], ink: [f32; 4]| {
        if count < PIECES {
            (drops[count], inks[count]) = (at, ink);
            count += 1;
        }
    };
    let mut row = |at: [f32; 4], state: [f32; 4]| {
        if lines < ROWS && at[1] + at[3] > 0.0 && at[1] - at[3] < h {
            (rows[lines], states[lines]) = (at, state);
            lines += 1;
        }
    };
    let (place, view) = all.stage.with(|s| {
        let pl = s.place;
        for b in &s.bodies {
            let chosen = !rows_on && (open == Some(b.id) || held == Some(b.id));
            let core = |r: f32| r * if chosen { 0.56 } else { 0.42 } * b.lit.at.clamp(0.0, 1.0);
            let near = b.near.at.clamp(0.0, 1.0);
            let state = |q: f32| [b.lit.at.clamp(0.0, 1.0), b.hot.at.clamp(0.0, 1.0), q, b.picked.at];
            let r = b.r.at.max(0.0);
            // In a narrow window the ring and the list are both there.
            if low {
                drop([b.x.at, b.y.at, r, core(r) * near], [3.0, b.picked.at, 0.0, 0.0]);
                let y = b.top.at - scrolled;
                if b.gone || y + b.high.at < pl.from - 10.0 || y > h {
                    continue;
                }
                let half = b.high.at * 0.5;
                row([pl.left + pl.wide * 0.5, y + half, pl.wide * 0.5, half], state(1.0));
                continue;
            }
            let q = b.row.at.clamp(0.0, 1.0);
            let y = b.y.at - scrolled * q;
            // A row is its drop, opened wide. Going back to the ring it closes around the drop again.
            if q > 0.0 {
                let left = mix(b.x.at - r, pl.left, q);
                let end = mix(b.x.at + r, pl.left + pl.wide, q);
                let half = mix(r, b.high.at * 0.5, q);
                let own = y + (b.high.at - ROW) * 0.5 * q;
                let there = b.top.at + b.high.at * 0.5 - scrolled * q;
                let middle = mix(own, there, (q * 10.0 - 9.0).clamp(0.0, 1.0));
                row([(left + end) * 0.5, middle, (end - left) * 0.5, half], state(q));
            }
            // It turns into the drop of its toggle there.
            let r = r * (1.0 - toggled(b.row.at));
            if r >= 1.0 {
                drop([b.x.at, y, r, core(r) * near], [6.0 * (1.0 - q), b.picked.at * (1.0 - q), 0.0, 0.0]);
            }
        }
        (pl, s.view.at.clamp(0.0, 1.0))
    });
    if let Some(t) = all.ghost.get() {
        let (x, y) = place.on(f32::from(t), 0.0);
        drop([x, y, place.half * 0.25, 0.0], [0.0; 4]);
    }
    let shown = if glass_available() { 0 } else { count };
    let dark = p.dark;
    let (day, keys) = sun.get();
    // The ring doesn't go under the edges, only what it turns into.
    let (melt, listed) = (melt.get(), if low { 1.0 } else { view });
    Params {
        ring: [place.x, place.y, place.r, place.half],
        view: [view, if low { place.from } else { -100.0 }, shown as f32, lines as f32],
        sun: [day[0], day[1], day[2], dark],
        lens: [m.bend(), m.rim(), m.split(), m.softness_px()],
        look: [m.highlight / 100.0, m.frost / 100.0, m.hint(), m.border / 100.0],
        shape: [20.0, from.0, from.1, 0.0],
        ground: rgb3(p.ground),
        card: rgb3(p.card),
        raised: rgb3(p.raised),
        accent: rgb3(p.accent),
        deep: p.deep,
        pale: p.pale,
        drops,
        inks,
        rows,
        states,
        keys,
        ends: melt.ends,
        much: melt.much.map(|m| m * listed),
    }
}

/// How much of its toggle there is, for an alarm that is this far on its way from the ring to its row.
pub fn toggled(row: f32) -> f32 {
    step(0.86, 1.0, row)
}

/// How the sun goes over this place today.
fn sun(ui: Ui) -> Memo<([f32; 3], [[f32; 4]; sky::TABLE])> {
    let day = memo(move || {
        ui.minute.get();
        let zone = time::here();
        let today = ui.now.get_untracked().to_zoned(zone.clone());
        let start = today.start_of_day().map_or(today.timestamp(), |d| d.timestamp());
        sky::day(start, sky::here())
    });
    memo(move || (day.get(), sky::table(ui.pal.get().dark)))
}

/// What is written in the ring and around it fades out on the way to the list.
fn ringed(ui: Ui) -> f32 {
    ui.alarms.stage.with(|s| (1.0 - s.view.at * 6.0).clamp(0.0, 1.0))
}

/// From physical pixels to logical ones.
fn local(e_local: PointF) -> (f32, f32) {
    let s = window_scale().as_f32();
    (e_local.x / s, e_local.y / s)
}

/// Pressing the ring adds an alarm there, and it can be dragged on right away.
fn band(ui: Ui) -> Div {
    let all = ui.alarms;
    let place = move || all.stage.with(|s| s.place);
    // From a point in the box around the ring to one in the window.
    let point = move |at: PointF| {
        let (p, (x, y)) = (untrack(place), local(at));
        (p.x - p.r - p.half + x, p.y - p.r - p.half + y)
    };
    let ready = move || !ui.editing.get_untracked() && !untrack(|| all.is_full());
    let fresh = std::cell::Cell::new(false);
    div()
        .absolute()
        .dyn_style(move |s| {
            let p = place();
            let out = p.r + p.half;
            let s = s.left(p.x - out).top(p.y - out).size(2.0 * out);
            let s = s.cursor(if all.ghost.get().is_some() { CursorIcon::Copy } else { CursorIcon::Default });
            if ringed(ui) < 0.5 { s.hidden() } else { s }
        })
        .on_pointer_move(move |e| {
            let (p, at) = (untrack(place), point(e.local));
            let over = ready() && all.held.get_untracked().is_none() && p.is_on(at);
            all.ghost.set_if_changed(over.then(|| p.time(at)));
        })
        .on_hover(move |on| {
            if !on {
                all.ghost.set_if_changed(None);
            }
        })
        .on_pointer_down(move |e| {
            if ready() && untrack(place).is_on(point(e.local)) && e.button == Some(PointerButton::Primary) {
                e.stop_propagation();
            }
        })
        .grab_threshold(0.0)
        .on_grab(move |e| {
            let (p, at) = (untrack(place), point(e.local));
            match e.phase {
                GrabPhase::Start => {
                    fresh.set(ready() && p.is_on(at));
                    if fresh.get() {
                        let (id, time) = (all.new_id(), p.time(at));
                        batch(|| {
                            all.close();
                            all.ghost.set(None);
                            all.held.set(Some(id));
                            all.list.update(|l| l.push(Alarm::new(id, String::new(), time, now())));
                        });
                    }
                }
                GrabPhase::Move if fresh.get() => drag(ui, p.time(at)),
                GrabPhase::End | GrabPhase::Cancel if fresh.replace(false) => {
                    all.keep();
                    if let Some(id) = all.held.get_untracked() {
                        all.held.set(None);
                        all.show(id, true);
                    }
                }
                _ => {}
            }
        })
}

/// Sets the time of the one that is held.
fn drag(ui: Ui, time: i16) {
    let all = ui.alarms;
    let Some(id) = all.held.get_untracked() else {
        return;
    };
    let same = |a: &Alarm| a.id == id && a.time == time;
    if !all.list.with_untracked(|l| l.iter().any(same)) {
        all.list.update(|l| {
            if let Some(a) = l.iter_mut().find(|a| a.id == id) {
                a.set_time(time, now());
            }
        });
    }
}

impl Alarms {
    /// How far an alarm is on its way from the ring to its row.
    pub fn stage_row(&self, id: u64) -> f32 {
        self.stage.with(|s| s.body(id).map_or(1.0, |b| b.row.at))
    }

    /// How wide a row is.
    pub fn wide(&self) -> f32 {
        self.stage.with(|s| s.place.wide)
    }

    /// What a click on an alarm does.
    pub fn press(&self, ui: Ui, id: u64) {
        click(ui, id);
    }
}

fn click(ui: Ui, id: u64) {
    let all = ui.alarms;
    if ui.editing.get_untracked() {
        all.pick(id);
    } else if all.open.get_untracked() == Some(id) {
        all.close();
    } else {
        // Without room for it in the ring it opens in the list.
        let fits = untrack(|| all.stage.with(|s| s.place.fits() >= 0.8));
        if untrack(|| ui.narrow.get()) {
            all.scroll_to(id);
        } else if !fits && !all.rows.get_untracked() {
            all.turn();
        }
        all.show(id, false);
    }
}

/// A drop on the ring: a click opens it, and dragging it changes its time.
fn hit(ui: Ui, id: u64) -> Div {
    let all = ui.alarms;
    let alarm = all.one(id);
    let around = move || all.stage.with(|s| {
        let b = s.body(id)?;
        let r = (b.r.to.max(s.place.small) + 3.0).round();
        Some((b.x.at, b.y.at, r))
    });
    press(ui, div())
        .absolute()
        .cursor(CursorIcon::Grab)
        .dyn_style(move |s| match around() {
            Some((x, y, r)) if ringed(ui) > 0.5 => s.left(x - r).top(y - r).size(2.0 * r).rounded(r),
            _ => s.hidden(),
        })
        .access(move |a| {
            let a = a.role(Role::Button).label(alarm.with(label));
            if ui.editing.get() { a.selected(all.picked.with(|p| p.contains(&id))) } else { a }
        })
        .on_hover(move |on| all.hover.set_if_changed(on.then_some(id)))
        .on_pointer_down(|e| e.stop_propagation())
        .on_grab(move |e| match e.phase {
            GrabPhase::Start if ui.editing.get_untracked() => {}
            GrabPhase::Start => batch(|| {
                if all.open.get_untracked() != Some(id) {
                    all.close();
                }
                all.held.set(Some(id));
            }),
            GrabPhase::Move => {
                let at = local(e.position);
                drag(ui, untrack(|| all.stage.with(|s| s.place)).time(at));
            }
            GrabPhase::End | GrabPhase::Cancel => {
                all.held.set(None);
                all.keep();
            }
        })
        .on_click(move |_| click(ui, id))
        .on_key_down(move |e| {
            let by = match e.key {
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowRight) => 5,
                Key::Named(NamedKey::ArrowDown | NamedKey::ArrowLeft) => -5,
                Key::Named(NamedKey::Delete) => return all.remove(&[id]),
                _ => return,
            };
            all.change(id, |a, now| a.set_time(a.time + by, now));
            e.prevent_default();
            e.stop_propagation();
        })
}

/// An alarm in words.
pub fn label(a: &Alarm) -> String {
    format!("{} at {}{}", a.named(), a.clock(), if a.on { "" } else { ", off" })
}

fn small(size: f32, weight: u16) -> Style {
    Style::default().font_family(FONT).text_size(size).font_weight(FontWeight(weight))
}

/// The time and the name of an alarm outside the ring.
fn name(ui: Ui, id: u64) -> Div {
    let all = ui.alarms;
    let alarm = all.one(id);
    let line = memo(move || all.stage.with(|s| s.body(id).is_some_and(|b| s.lines[usize::from(b.right)])));
    let chosen = memo(move || all.open.get() == Some(id) || all.held.get() == Some(id));
    let busy = memo(move || all.open.get().is_some() || all.held.get().is_some());
    let over = memo(move || all.hover.get() == Some(id));
    let says = memo(move || {
        ui.minute.get();
        alarm.with(|a| {
            let (now, zone) = (now(), time::here());
            if a.on && !a.is_near(now, &zone) {
                format!("{}, {}", a.named(), &a.weekday(now, &zone)[..3])
            } else {
                a.named()
            }
        })
    });
    let seen = follow(
        move || match (alarm.with(|a| a.on), busy.get() && !chosen.get() && !over.get()) {
            (_, true) => 0.5,
            (false, _) => 0.62,
            _ => 1.0,
        },
        Transition::ms(160).ease_out(),
    );
    let body = small(13.0, 500);
    let top = div()
        .whitespace_nowrap()
        .child(text(move || {
            let time = alarm.with(Alarm::clock);
            if line.get() { fit(&format!("{time}  {}", says.get()), NAME_WIDE, &small(13.0, 600)) } else { time }
        }))
        .dyn_style(move |s| {
            let s = if line.get() { s.text_size(13.0_f32) } else { s.text_size(16.0_f32) };
            s.font_weight(FontWeight(650)).font_axis(b"wdth", 108.0).line_height(LineHeight::Px(20.0))
        });
    let below = div()
        .whitespace_nowrap()
        .child(text(move || if line.get() { String::new() } else { fit(&says.get(), NAME_WIDE, &body) }))
        .dyn_style(move |s| {
            let p = ui.pal.get();
            let s = s.text_size(13.0_f32).line_height(LineHeight::Px(17.0)).font_weight(FontWeight::MEDIUM);
            s.text_color(if chosen.get() { p.accent } else { p.ink.mix(p.muted, 0.45) })
        });
    div()
        .absolute()
        .w(NAME_WIDE)
        .flex()
        .flex_col()
        .cursor(CursorIcon::Pointer)
        .dyn_style(move |s| {
            let shown = ringed(ui);
            let at = all.stage.with(|s| {
                let (b, p) = (s.body(id).filter(|_| s.place.names)?, s.place);
                // As near to the ring as its height lets it, and there when its drop has landed.
                let (out, dy) = (p.r + p.half + 10.0, ((b.name.at - p.y).abs() - 17.0).max(0.0));
                let x = (out * out - dy * dy).max(0.0).sqrt() + 8.0;
                let far = (b.x.at - b.x.to).hypot(b.y.at - b.y.to);
                let landed = if b.fresh || all.held.get() == Some(id) { 1.0 } else { (1.6 - far / 40.0).clamp(0.0, 1.0) };
                let there = landed * (1.0 - b.row.at * 5.0).clamp(0.0, 1.0) * if b.gone { 0.0 } else { 1.0 };
                Some((if b.right { p.x + x } else { p.x - x - NAME_WIDE }, b.name.at, b.right, there))
            });
            let Some((x, y, right, there)) = at.filter(|a| a.3 > 0.0 && shown > 0.0) else {
                return s.hidden();
            };
            let high = if line.get() { 20.0 } else { 37.0 };
            let s = if right { s.items_start() } else { s.items_end() };
            s.left(x).top(y - high * 0.5).h(high).opacity(there * shown * seen.get()).text_color(if chosen.get() {
                ui.pal.get().accent
            } else {
                ui.pal.get().ink
            })
        })
        .child(top)
        .child(below)
        .on_hover(move |on| all.hover.set_if_changed(on.then_some(id)))
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| click(ui, id))
}

/// The hours on the inside of the ring, the time where the pointer is, and the line of the time that it
/// is now.
fn hours(ui: Ui) -> Div {
    let all = ui.alarms;
    let word = |s: Style| {
        s.absolute().w(60.0).h(18.0).text_align(TextAlign::Center).line_height(LineHeight::Px(18.0)).whitespace_nowrap()
    };
    let mut d = div().absolute().inset(0.0).pointer_events_none();
    for hour in [0_i16, 6, 12, 18] {
        d = d.child(text(format!("{hour:02}")).dyn_style(move |s| {
            let p = all.stage.with(|s| s.place);
            let (x, y) = p.on(f32::from(hour * 60), -p.half - 18.0);
            let s = word(s).left(x - 30.0).top(y - 9.0).text_size(13.0_f32).font_weight(FontWeight::MEDIUM);
            let much = if ui.narrow.get() { 0.0 } else { ringed(ui) };
            s.text_color(ui.pal.get().muted).opacity(much * 0.85)
        }));
    }
    d.child(text(move || all.ghost.get().map(clock).unwrap_or_default()).dyn_style(move |s| {
        let p = all.stage.with(|s| s.place);
        let (x, y) = p.on(f32::from(all.ghost.get().unwrap_or(0)), -p.half - 26.0);
        let much = if all.ghost.get().is_some() { ringed(ui) } else { 0.0 };
        word(s).left(x - 30.0).top(y - 9.0).text_size(15.0_f32).font_weight(FontWeight(650)).opacity(much)
    }))
    .child(div().absolute().w(2.0).rounded(1.0_f32).dyn_style(move |s| {
        let p = all.stage.with(|s| s.place);
        ui.minute.get();
        let now = ui.now.get_untracked().to_zoned(time::here());
        let at = f32::from(now.hour()) * 60.0 + f32::from(now.minute());
        let (x, y) = p.on(at, 0.0);
        let s = s.left(x - 1.0).top(y - p.half).h(2.0 * p.half).rotate(angle(at).to_degrees());
        s.bg(Color::WHITE).opacity(0.85 * ringed(ui))
    }))
}

/// In the middle of the ring: the alarm that rings next, or the one that is held.
fn hero(ui: Ui) -> Div {
    let all = ui.alarms;
    let who = memo(move || {
        ui.minute.get();
        let (now, zone) = (now(), time::here());
        let chosen = all.held.get().or_else(|| all.open.get().filter(|_| ui.narrow.get()));
        all.list.with(|l| {
            let one = l.iter().find(|a| Some(a.id) == chosen);
            one.or_else(|| l.iter().filter(|a| a.on).min_by_key(|a| a.would(now, &zone)))
                .map(|a| (a.named(), a.clock(), a.says(now, &zone)))
        })
    });
    let place = move || all.stage.with(|s| s.place);
    // In a wide window as big as in the sketch, where the ring has the room.
    let k = memo(move || {
        let p = place();
        if ui.narrow.get() { p.r / 104.0 } else { p.fits() }
    });
    let much = move || {
        let open = all.open.get().is_some() && !ui.narrow.get();
        if open && all.held.get().is_none() { 0.0 } else { ringed(ui) }
    };
    let line = move |s: Style, at: f32, high: f32| {
        let p = place();
        let s = s.absolute().left(p.x - p.r).w(2.0 * p.r).top(p.y + at).h(high);
        s.text_align(TextAlign::Center).line_height(LineHeight::Px(high)).whitespace_nowrap().opacity(much())
    };
    let big = move |a: f32, b: f32| if ui.narrow.get() { b * k.get() } else { a * k.get() };
    div()
        .absolute()
        .inset(0.0)
        .pointer_events_none()
        .child(
            text(move || {
                let none = if all.list.with(Vec::is_empty) { "No alarms yet" } else { "No alarm is on" };
                let name = who.with(|w| w.as_ref().map_or(none.into(), |w| w.0.clone()));
                let room = place().r * 2.0 - place().half * 2.0;
                fit(&name, room * if ui.narrow.get() { 0.72 } else { 0.8 }, &small(big(19.0, 14.0), 600))
            })
            .dyn_style(move |s| {
                let size = big(19.0, 14.0);
                // Without a time the two lines come together.
                let at = if who.with(Option::is_none) { -size * 1.4 } else { big(-86.0, -39.0) };
                line(s, at, size * 1.35).text_size(size).font_weight(FontWeight::SEMIBOLD).font_axis(b"wdth", 108.0)
            }),
        )
        .child(
            text(move || who.with(|w| w.as_ref().map_or(String::new(), |w| w.1.clone()))).dyn_style(move |s| {
                let size = big(88.0, 38.0);
                line(s, -size * 0.6, size * 1.2)
                    .font_family(NUMERALS)
                    .text_size(size)
                    .font_weight(FontWeight::BOLD)
            }),
        )
        .child(
            text(move || who.with(|w| w.as_ref().map_or("Press the ring to add one".into(), |w| w.2.clone())))
                .dyn_style(move |s| {
                    let size = big(16.0, 13.0);
                    let at = if who.with(Option::is_none) { size * 0.3 } else { big(58.0, 22.0) };
                    line(s, at, size * 1.35)
                        .text_size(size)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(ui.pal.get().muted)
                }),
        )
}

/// What is set of the open alarm, in the ring.
fn middle(ui: Ui) -> Show {
    let all = ui.alarms;
    let there = memo(move || all.open.get().filter(|_| !all.rows.get() && !ui.narrow.get()));
    let last = signal(0_u64);
    effect(move || {
        if let Some(id) = there.get() {
            last.set_if_changed(id);
        }
    });
    show(
        move || there.get().is_some(),
        move || {
            div()
                .absolute()
                .w(320.0)
                .h(360.0)
                .dyn_style(move |s| {
                    let p = all.stage.with(|s| s.place);
                    let s = s.left(p.x - 160.0).top(p.y - 180.0).scale(p.fits());
                    let much = if all.held.get().is_some() { 0.0 } else { ringed(ui) };
                    if much <= 0.0 { s.hidden() } else { s.opacity(much) }
                })
                .on_pointer_down(|e| e.stop_propagation())
                .child(dyn_view(move || {
                    let id = last.get();
                    set::middle(ui, id, all.one(id))
                }))
        },
    )
    .enter(|s| s.opacity(0.0_f32))
    .exit(|s| s.opacity(0.0_f32))
    .transition(Transition::ms(160).ease_out())
}

/// The list: the words of its rows, which are drawn with the drops.
fn rows(ui: Ui, melt: Memo<Melt>) -> Div {
    let all = ui.alarms;
    let there = memo(move || {
        ui.narrow.get() || all.rows.get() || all.stage.with(|s| s.bodies.iter().any(|b| b.row.at > 0.7))
    });
    let from = move || all.stage.with(|s| s.place.from);
    let heads = memo(move || all.stage.with(|s| s.heads.iter().map(|h| h.0).collect::<Vec<_>>()));
    let inside = div()
        .relative()
        .dyn_style(move |s| {
            let tall = all.stage.with(|s| s.tall) - from() + 12.0 + ui.floor();
            s.w(ui.main().0).h(tall.max(0.0))
        })
        .child(for_each(
            move || heads.get(),
            |day: &&'static str| *day,
            move |day| {
                text(day)
                    .absolute()
                    .whitespace_nowrap()
                    .font_weight(FontWeight(650))
                    .font_axis(b"wdth", 110.0)
                    .text_size(17.0_f32)
                    .dyn_style(move |s| {
                        let (at, p, view) = all.stage.with(|s| {
                            let at = s.heads.iter().find(|h| h.0 == day).map_or(0.0, |h| h.1);
                            (at, s.place, s.view.at)
                        });
                        let much = if ui.narrow.get() { 1.0 } else { (view * 3.0 - 2.0).clamp(0.0, 1.0) };
                        let left = if ui.narrow.get() { 16.0 } else { 24.0 };
                        s.left(p.left + left).top(at - p.from + 18.0).opacity(much)
                    })
            },
        ))
        .child(
            for_each(
                move || all.list.with(|l| l.iter().map(|a| a.id).collect::<Vec<_>>()),
                |id| *id,
                move |id| row(ui, id),
            )
            .exit(|s| s.opacity(0.0_f32))
            .transition(Transition::ms(120).ease_out()),
        )
        .child(new_one(ui));
    let list = div()
        .absolute()
        .left(0.0)
        .bottom(0.0)
        .overflow_y_scroll()
        .node_ref(all.scroller)
        .on_scrolled(move |at| all.scrolled.set_if_changed(at.y))
        .scrollbar_color(Color::TRANSPARENT)
        .dyn_style(move |s| {
            let s = s.top(from()).w(ui.main().0);
            if there.get() { s } else { s.hidden() }
        })
        .child(inside);
    melting(list, move || melt.get())
}

/// The last row, which adds an alarm.
fn new_one(ui: Ui) -> Div {
    let all = ui.alarms;
    let hand = Interaction::new();
    let off = memo(move || ui.editing.get() || all.is_full());
    let seen = follow(move || if off.get() { 0.4 } else { 1.0_f32 }, Transition::ms(160).ease_out());
    let lit = follow(move || if hand.hovered() && !off.get() { 1.0 } else { 0.0_f32 }, Transition::ms(120).ease_out());
    let row = div()
        .absolute()
        .h(ROW)
        .rounded(20.0_f32)
        .flex()
        .items_center()
        .gap(12.0_f32)
        .pl(PLUS - 10.0)
        .text_size(15.0_f32)
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .interaction(hand)
        .dyn_style(move |s| {
            let (p, end, view) = all.stage.with(|s| (s.place, s.end, s.view.at));
            let much = if ui.narrow.get() { 1.0 } else { (view * 3.0 - 2.0).clamp(0.0, 1.0) };
            let c = ui.pal.get();
            let s = s.left(p.left).w(p.wide).top(end - p.from).opacity(much * seen.get());
            s.text_color(c.accent).bg(c.raised.with_alpha(lit.get()))
        })
        .child(icon(icons::ADD, 20.0))
        .child(text(move || {
            if all.is_full() { format!("{MOST} alarms are as many as fit") } else { "New alarm".into() }
        }))
        .disabled(move || off.get())
        .access(|a| a.role(Role::Button).label("New alarm"))
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| {
            let (p, end) = untrack(|| all.stage.with(|s| (s.place, s.end)));
            all.add(ui, (p.left + PLUS, end + ROW * 0.5));
        });
    press(ui, row)
}

fn row(ui: Ui, id: u64) -> Div {
    let all = ui.alarms;
    let alarm = all.one(id);
    let open = memo(move || all.open.get() == Some(id));
    div()
        .absolute()
        .overflow_hidden()
        .rounded(20.0_f32)
        .cursor(CursorIcon::Pointer)
        .dyn_style(move |s| {
            let at = all.stage.with(|s| {
                let (b, p) = (s.body(id)?, s.place);
                let q = if ui.narrow.get() { 1.0 } else { b.row.at.clamp(0.0, 1.0) };
                let left = mix(b.x.at - b.r.at, p.left, q).max(p.left);
                Some((left, p, b.top.at, b.high.at, (q * 4.0 - 3.0).clamp(0.0, 1.0)))
            });
            match at {
                Some((left, p, top, high, much)) if much > 0.0 => {
                    s.left(left).w((p.left + p.wide - left).max(0.0)).top(top - p.from).h(high).opacity(much)
                }
                _ => s.hidden(),
            }
        })
        .child(
            div()
                .absolute()
                .right(0.0)
                .top(0.0)
                .dyn_style(move |s| s.w(all.stage.with(|s| s.place.wide)))
                .child(set::head(ui, id, alarm, open))
                .child(show(move || open.get(), move || set::more(ui, id, alarm))),
        )
        // The line to the next one, as between the laps of the stopwatch.
        .child(div().absolute().right(20.0).bottom(0.0).h(1.0).pointer_events_none().dyn_style(move |s| {
            let (wide, seen) = all.stage.with(|s| (s.place.wide, s.body(id).map_or(0.0, |b| s.line(b))));
            let start = if ui.narrow.get() { 16.0 } else { 24.0 };
            s.w((wide - start - 20.0).max(0.0)).bg(ui.pal.get().ink.with_alpha(0.1 * seen))
        }))
        .on_hover(move |on| {
            if on {
                all.hover.set_if_changed(Some(id));
            } else if all.hover.get_untracked() == Some(id) {
                all.hover.set(None);
            }
        })
        .on_pointer_down(|e| e.stop_propagation())
}

/// The section.
pub fn panel(ui: Ui) -> Div {
    let all = ui.alarms;
    all.scrolled.set(0.0);
    all.stage.set(Stage::default());
    // Where everything goes changes with all of these. With the window it moves at once.
    effect(move || {
        ui.minute.get();
        let place = Place::now(ui);
        let (list, picked) = (all.list.get(), all.picked.get());
        let shown = Shown {
            list: &list,
            now: now(),
            zone: time::here(),
            place,
            low: ui.narrow.get(),
            rows: all.rows.get(),
            open: all.open.get(),
            held: all.held.get(),
            hover: all.hover.get(),
            picked: &picked,
        };
        all.stage.update_untracked(|s| {
            let moved = s.place != place;
            s.place = place;
            s.arrange(&shown);
            if moved {
                s.jump();
            }
        });
        wake(ui);
    });
    let sun = sun(ui);
    // While there is no list only the ring and the drops on it are drawn.
    let area = memo(move || {
        let (w, h) = ui.main();
        let ring = !ui.narrow.get() && !all.rows.get();
        let out = all.stage.with(|s| {
            (ring && s.view.at <= 0.0).then_some((s.place.x, s.place.y, s.place.r + s.place.half + AROUND))
        });
        match out {
            Some((x, y, r)) => on_grid([x - r, y - r, x + r, y + r]),
            None => [0.0, 0.0, w, h],
        }
    });
    // Only the list goes under the controls at the top.
    let listed = memo(move || all.rows.get() && !ui.narrow.get());
    let tall = memo(move || if listed.get() || ui.narrow.get() { all.stage.with(|s| s.tall) + 12.0 + ui.floor() } else { 0.0 });
    let melt = memo(move || {
        let from = all.stage.with(|s| s.place.from);
        Melt::of(ui, all.scrolled.get(), tall.get(), from)
    });
    let drawn = memo(move || {
        let [x, y, ..] = area.get();
        paint(ui, sun, (x, y), melt)
    });
    let each = move |f: fn(Ui, u64) -> Div| {
        for_each(move || all.list.with(|l| l.iter().map(|a| a.id).collect::<Vec<_>>()), |id| *id, move |id| f(ui, id))
    };
    div()
        .absolute()
        .inset(0.0)
        .overflow_hidden()
        .dyn_style(move |s| s.rounded(corner(ui)))
        .on_pointer_down(move |e| {
            all.close();
            move_window(e);
        })
        .child(
            shader(move || RING.params(drawn.get()))
            .absolute()
            .pointer_events_none()
            .dyn_style(move |s| boxed(s, area.get())),
        )
        .child(cores(ui, area, drawn))
        .child(band(ui))
        .child(hours(ui))
        .child(hero(ui))
        .child(each(name))
        .child(each(hit))
        .child(middle(ui))
        .child(rows(ui, melt))
        .child(empty(
            ui,
            move || listed.get() && all.list.with(Vec::is_empty) && all.stage.with(|s| s.view.at > 0.9),
            "No alarms yet",
            "Press New alarm to add one.",
        ))
}

/// Brings back what was just deleted.
pub fn undo(ui: Ui) -> Show {
    let all = ui.alarms;
    undoing(
        ui,
        move || ui.section.get() == Section::Alarm && all.removed.get().is_some(),
        move || {
            let before = all.removed.get().unwrap_or_default();
            let gone = |l: &Vec<Alarm>| before.iter().filter(|b| !l.iter().any(|a| a.id == b.id)).count();
            match all.list.with(gone) {
                1 => String::from("1 alarm deleted"),
                n => format!("{n} alarms deleted"),
            }
        },
        move || all.undo(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shaders_are_valid() {
        anti_webui::wgpu::check_shader(&RING).unwrap();
        anti_webui::wgpu::check_shader(&CORES).unwrap();
    }

    fn stage(times: &[&str], size: (f32, f32), low: bool, rows: bool) -> Stage {
        let list: Vec<Alarm> = (times.iter().enumerate())
            .map(|(n, t)| Alarm::new(n as u64 + 1, "Tea".into(), alarms::read_clock(t).unwrap(), 0))
            .collect();
        let mut s = Stage { place: if low { Place::low(size) } else { Place::wide(size) }, ..Stage::default() };
        let place = s.place;
        let zone = jiff::tz::TimeZone::UTC;
        s.arrange(&Shown { list: &list, now: 0, zone, place, low, rows, open: None, held: None, hover: None, picked: &[] });
        s.jump();
        s
    }

    /// Alarms next to each other, across midnight, at the same time, and many.
    fn days() -> Vec<Vec<String>> {
        let own = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let every = |n: usize| (0..MOST).map(|i| clock((i * n) as i16)).collect::<Vec<_>>();
        vec![
            own(&["12:30", "12:35", "12:40", "18:00"]),
            own(&["23:50", "23:55", "00:00", "00:05", "00:10"]),
            own(&["14:40", "14:40", "14:40"]),
            own(&["08:00", "08:20", "08:40", "09:00", "09:20", "09:40"]),
            every(36),
            every(10),
        ]
    }

    #[test]
    fn drops_that_are_close_can_all_be_seen() {
        for (day, times) in days().iter().enumerate() {
            let times: Vec<&str> = times.iter().map(String::as_str).collect();
            for (size, low) in [((1120.0, 800.0), false), ((420.0, 800.0), true)] {
                let s = stage(&times, size, low, false);
                for (n, a) in s.bodies.iter().enumerate() {
                    for b in &s.bodies[..n] {
                        let far = (a.x.at - b.x.at).hypot(a.y.at - b.y.at);
                        // Side by side in the two lanes they may touch.
                        let near = a.r.at + b.r.at;
                        assert!(far >= near * 0.99 - 1.5, "day {day}: {far} between two of {near} at {size:?}");
                    }
                    // And all are on the ring.
                    let out = (a.x.at - s.place.x).hypot(a.y.at - s.place.y) - s.place.r;
                    assert!(out.abs() + a.r.at <= s.place.half + 0.5, "day {day}: {out} at {size:?}");
                }
            }
        }
    }

    #[test]
    fn names_have_room_and_stay_in_the_window() {
        for (day, times) in days().iter().enumerate() {
            let times: Vec<&str> = times.iter().map(String::as_str).collect();
            for size in [(1120.0, 800.0), (1000.0, 640.0), (1920.0, 1080.0)] {
                let s = stage(&times, size, false, false);
                if !s.place.names {
                    continue;
                }
                for right in [false, true] {
                    let mut at: Vec<f32> = s.bodies.iter().filter(|b| b.right == right).map(|b| b.name.at).collect();
                    at.sort_by(f32::total_cmp);
                    let least = if s.lines[usize::from(right)] { 13.0 } else { 32.0 };
                    assert!(at.windows(2).all(|w| w[1] - w[0] >= least), "day {day}: {at:?} at {size:?}");
                    assert!(at.iter().all(|y| *y >= TOOLBAR && *y <= size.1 - 18.0), "day {day}: {at:?} at {size:?}");
                }
            }
        }
    }

    #[test]
    fn pushes_apart_as_little_as_it_can() {
        assert_eq!(apart(&[0.0, 100.0], 10.0), [0.0, 100.0]);
        assert_eq!(apart(&[50.0, 50.0], 10.0), [45.0, 55.0]);
        let three = apart(&[0.0, 2.0, 40.0], 10.0);
        assert_eq!(three, [-4.0, 6.0, 40.0]);
    }

    #[test]
    fn a_new_alarm_is_at_the_next_full_hour() {
        assert_eq!([0, 9, 22, 23].map(next_hour), [60, 600, 23 * 60, 0]);
    }

    #[test]
    fn a_point_on_the_ring_is_a_time() {
        let p = Place::wide((1120.0, 800.0));
        for time in [0_i16, 5, 360, 720, 995, 1435] {
            assert_eq!(p.time(p.on(f32::from(time), 7.0)), time);
        }
        assert!(p.on(720.0, 0.0).1 < p.y);
        assert!(p.on(360.0, 0.0).0 < p.x);
    }

    #[test]
    fn the_drops_become_the_switches_of_their_rows() {
        let s = stage(&["18:00", "07:00", "12:30"], (1120.0, 800.0), false, true);
        for b in &s.bodies {
            assert_eq!(b.x.at, s.place.left + s.place.wide - SWITCH + SLIDES);
            assert_eq!(b.y.at, b.top.at + ROW * 0.5);
        }
        // Under the last one there is room for the row of a new one.
        let last = s.bodies.iter().map(|b| b.top.at + b.high.at).fold(0.0, f32::max);
        assert_eq!((s.end, s.tall), (last, last + ROW));
        // What rings next is at the top.
        assert!(s.body(2).unwrap().top.at < s.body(3).unwrap().top.at);
        assert_eq!(s.heads, [("Today", TOOLBAR + 4.0)]);
    }
}
