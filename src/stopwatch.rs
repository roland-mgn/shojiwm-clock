//! The stopwatch: a big dial of water glass with a lamp behind it, which follows the drop that glides
//! round its rim once a minute. At a lap a drop comes off it and falls into the list, and a reset has
//! all of them flow back into it. How it counts is in `watch.rs`.

use crate::controls::{Made, Pair, Tint, split_button};
use crate::material::{Flow, mix, step};
use crate::metrics::{INSET, TABS, TOOLBAR};
use crate::tabs::move_window;
use crate::theme::colour;
use crate::ui::{FACES, NUMERALS, Section, Ui, corner};
use crate::watch::{self, Watch};
use anti_webui::core::animation::{Timeout, request_frame};
use anti_webui::prelude::*;
use std::f32::consts::TAU;
use std::time::Duration;

/// How many drops can be on their way at once.
const DROPS: usize = 16;
/// How far out the drop runs and how big it is, in parts of the radius of the dial.
const RIM: f32 = 0.89;
const DROP: f32 = 0.036;
/// How long its tail gets, in radians, and how much smaller the drop is by then.
const TAIL: f32 = 0.34;
const THINNER: f32 = 0.12;
/// How bright the lamp is while the drop runs, and while it rests.
const GLOW: (f32, f32) = (1.0, 0.5);

/// A row of the list, and the least its times need with and without the sum.
const ROW: f32 = 46.0;
const LIST: f32 = 400.0;
const LIST_LEAST: f32 = 216.0;
const WITH_SUM: f32 = 310.0;
/// Where the drop of a row is, from its left edge.
const SEED: f32 = 23.0;
/// Between the dial and the list, and what else is free at the sides of both.
const BESIDE: f32 = 64.0;
const SIDES: f32 = 190.0;
/// The buttons are this far under the dial, up to their middle.
const UNDER: f32 = 54.0;
const UNDER_LOW: f32 = 42.0;

/// How fast a lap goes into the list, so that its drop is there after 420 ms. The times of it below are
/// those at a speed of 1.
const LAPS: f32 = 1.81;
/// How long a drop falls, in milliseconds, and until its row is only a row.
const FALL: f32 = 760.0;
const LANDED: f32 = 1360.0;
/// How long the laps take to make room for it.
const MAKES_ROOM: f32 = 720.0;
/// How long the list takes back to its start for that.
const UNROLL: f32 = 255.0;
/// How long a row takes to become a drop again, and how long that flows back.
const SHRINK: f32 = 180.0;
const FLOW: f32 = 420.0;
/// How long the drop on the dial takes to the top, and for each radian that is.
const SWEEP: (f32, f32) = (440.0, 110.0);
/// How long ago it was where its tail reaches back to then, and where the lamp is.
const BEHIND: i64 = 70;
const LAMP: i64 = 95;

/// A drop on its way from the dial into the list.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fall {
    /// Which lap it is, from 0.
    lap: usize,
    at: i64,
    angle: f32,
}

impl Fall {
    fn age(&self, now: i64) -> f32 {
        ms(now - self.at) * LAPS
    }
}

/// Everything on its way back into the drop.
#[derive(Clone, Debug, PartialEq)]
struct Back {
    at: i64,
    angle: f32,
    time: i64,
    /// The laps that are in view, the lowest first: which it is, and where its drop is.
    rows: Vec<(usize, (f32, f32))>,
}

impl Back {
    /// How long after the one before it each row starts, so that many don't take longer.
    fn apart(&self) -> f32 {
        (320.0 / self.rows.len().max(1) as f32).min(45.0)
    }
    /// When the drop on the dial starts: with the last ones coming in.
    fn sweep(&self) -> f32 {
        match self.rows.len() {
            0 => 0.0,
            n => SHRINK + (n - 1) as f32 * self.apart() + FLOW - 200.0,
        }
    }
    /// Where it goes: the short way to the top.
    fn to(&self) -> f32 {
        if self.angle > TAU * 0.5 { TAU } else { 0.0 }
    }
    /// How long that takes. Further takes longer, but not by as much.
    fn takes(&self) -> f32 {
        SWEEP.0 + SWEEP.1 * (self.to() - self.angle).abs()
    }
    /// How far it has got to the top.
    fn swept(&self, now: i64) -> f32 {
        ((ms(now - self.at) - self.sweep()) / self.takes()).clamp(0.0, 1.0)
    }
    /// Where the drop on the dial is.
    fn angle(&self, now: i64) -> f32 {
        mix(self.angle, self.to(), glide(self.swept(now)))
    }
    /// How long its tail is, which is below 0 where it goes back.
    fn tail(&self, now: i64) -> f32 {
        let way = self.angle(now) - self.angle(now - BEHIND);
        trail(way.abs()).copysign(way)
    }
    /// How far the lamp is behind it.
    fn lag(&self, now: i64) -> f32 {
        self.angle(now - LAMP) - self.angle(now)
    }
    /// When each of the rows is back in the drop.
    fn arrivals(&self) -> Vec<i64> {
        let at = |n| self.at + (SHRINK + n as f32 * self.apart() + FLOW) as i64 - 20;
        (0..self.rows.len()).map(at).collect()
    }
    /// What the numbers show on their way to zero.
    fn shown(&self, now: i64) -> i64 {
        let left = 1.0 - landing(self.swept(now));
        (self.time as f64 * f64::from(left * left)) as i64
    }
}

/// What the stopwatch knows. Everything in it is a handle, so it is copied around.
#[derive(Clone, Copy)]
pub struct Stopwatch {
    pub watch: Signal<Watch>,
    /// The moment that is shown. It moves on with every frame while something moves.
    now: Signal<i64>,
    /// How far the list is open, 0 to 1.
    open: Animated<f32>,
    /// How long the second button has been dropping out of the first; see `split_button`.
    apart: Animated<f32>,
    /// The tail while it stands still: what was left of it runs into the drop.
    tail: Animated<f32>,
    /// How far the drop had come from the end of its tail when it was started.
    pulled: Signal<f32>,
    /// How far the lamp is behind the drop after a reset.
    lag: Animated<f32>,
    /// When water came off the drop, and when it went into it.
    took: Signal<i64>,
    gave: Signal<Vec<i64>>,
    glow: Animated<f32>,
    /// How the dial gives when something is pressed.
    push: Animated<f32>,
    falls: Signal<Vec<Fall>>,
    back: Signal<Option<Back>>,
    /// The list of the laps, how far it is scrolled, and how far it was when a drop left for it: it
    /// goes back to its start for that.
    list: NodeRef,
    scrolled: Signal<f32>,
    unroll: Signal<(i64, f32)>,
    /// It is moving on by itself, and the timer for that where slow is enough.
    beating: Signal<bool>,
    pause: Signal<Option<Timeout>>,
}

/// How something at a moment looks for the shader and the numbers.
fn ms(by: i64) -> f32 {
    by as f32
}
fn landing(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}
/// From rest to rest, without a jolt at either end.
fn glide(t: f32) -> f32 {
    t.powi(3) * (t * (6.0 * t - 15.0) + 10.0)
}
/// The tail of a drop that has come this far. Its end stays where the drop started until it is as long
/// as it gets, so it never reaches further back than that.
fn trail(way: f32) -> f32 {
    TAIL * (1.0 - (-way / TAIL).exp())
}
fn untrail(tail: f32) -> f32 {
    -TAIL * (1.0 - (tail / TAIL).clamp(0.0, 0.999)).ln()
}
/// Comes up quickly and wears off, `dt` milliseconds after something happened.
fn pulse(dt: f32, up: f32, down: f32) -> f32 {
    if dt <= 0.0 {
        0.0
    } else {
        (1.0 - (-dt / up).exp()) * (-dt / down).exp()
    }
}
fn both(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t.powi(3)
    } else {
        1.0 - (2.0 - 2.0 * t).powi(3) * 0.5
    }
}
fn angle_of(total: i64) -> f32 {
    total.rem_euclid(60_000) as f32 / 60_000.0 * TAU
}
fn bezier(a: (f32, f32), b: (f32, f32), c: (f32, f32), t: f32) -> (f32, f32) {
    let of = |a: f32, b: f32, c: f32| (1.0 - t).powi(2) * a + 2.0 * t * (1.0 - t) * b + t * t * c;
    (of(a.0, b.0, c.0), of(a.1, b.1, c.1))
}

impl Stopwatch {
    pub fn new() -> Self {
        let watch = watch::load();
        let (runs, any, laps) = (watch.running(), !watch.is_new(), !watch.laps.is_empty());
        let yes = |on: bool, much: f32| animated(if on { much } else { 0.0 });
        Self {
            watch: signal(watch),
            now: signal(watch::now()),
            open: yes(laps, 1.0),
            apart: yes(any, crate::controls::APART),
            tail: animated(0.0),
            pulled: signal(0.0),
            lag: animated(0.0),
            took: signal(0),
            gave: signal(Vec::new()),
            glow: animated(if runs { GLOW.0 } else { GLOW.1 }),
            push: animated(0.0),
            falls: signal(Vec::new()),
            back: signal(None),
            list: node_ref(),
            scrolled: signal(0.0),
            unroll: signal((0, 0.0)),
            beating: signal(false),
            pause: signal(None),
        }
    }

    /// Where the drop is, in radians from the top.
    pub fn angle(&self) -> f32 {
        let now = self.now.get();
        self.back.with(|b| match b {
            Some(b) => b.angle(now),
            None => self.watch.with(|w| angle_of(w.total(now))),
        })
    }

    /// How long its tail is, in radians.
    fn tail(&self) -> f32 {
        let now = self.now.get();
        if let Some(tail) = self.back.with(|b| b.as_ref().map(|b| b.tail(now))) {
            // What a stop just before has left of it may still be there.
            let left = self.tail.get();
            return if tail.abs() > left { tail } else { left };
        }
        match self.watch.with(|w| w.since) {
            Some(since) => trail(self.pulled.get() + ms((now - since).max(0)) / 60_000.0 * TAU),
            None => self.tail.get(),
        }
    }

    /// How big the drop is: smaller with a long tail and for a moment after some of it came off, and
    /// bigger after some came back.
    fn plump(&self) -> f32 {
        let now = self.now.get();
        let more: f32 = self
            .gave
            .with(|g| g.iter().map(|at| pulse(ms(now - at), 40.0, 240.0)).sum());
        let less = pulse(ms(now.saturating_sub(self.took.get())), 50.0, 300.0);
        1.0 - THINNER * self.tail().abs() / TAIL - 0.3 * less + 0.4 * (1.0 - (-0.5 * more).exp())
    }

    /// Whether it is still getting back to its size.
    fn settling(&self, now: i64) -> bool {
        now.saturating_sub(self.took.get_untracked()) < 1500
            || self
                .gave
                .with_untracked(|g| g.iter().any(|at| now - at < 1200))
    }

    /// The time that is shown.
    fn shown(&self) -> i64 {
        let now = self.now.get();
        self.back.with(|b| match b {
            Some(b) => b.shown(now),
            None => self.watch.with(|w| w.total(now)),
        })
    }

    fn keep(&self) {
        self.watch.with_untracked(watch::save);
    }
}

/// Moves the shown moment on: with every frame while the stopwatch can be seen, once a second
/// while only the drop of its section shows it, and not at all while it stands still.
fn beat(ui: Ui) {
    let s = ui.stopwatch;
    s.pause.update_untracked(|p| *p = None);
    let now = watch::now();
    s.now.set(now);
    if s.falls
        .with_untracked(|f| f.iter().any(|f| f.age(now) > LANDED))
    {
        s.falls.update(|f| f.retain(|f| f.age(now) <= LANDED));
    }
    if s.back
        .with_untracked(|b| b.as_ref().is_some_and(|b| b.swept(now) >= 1.0))
    {
        s.lag.set(
            s.back
                .with_untracked(|b| b.as_ref().map_or(0.0, |b| b.lag(now))),
        );
        s.lag.spring_to(0.0, Spring::from_ratio(90.0, 1.0));
        batch(|| {
            s.watch.set(Watch::default());
            s.back.set(None);
            s.scrolled.set(0.0);
        });
        s.open.spring_to(0.0, Spring::from_ratio(120.0, 1.0));
        s.glow.to(GLOW.1, Transition::ms(500).ease_in_out());
        crate::controls::drop_out(s.apart, false);
        nudge(ui, 0.2);
    }
    let (at, from) = s.unroll.get_untracked();
    if from > 0.0 {
        let t = (ms(now - at) / UNROLL).clamp(0.0, 1.0);
        s.list.scroll_to(0.0, from * (1.0 - glide(t)));
        if t >= 1.0 {
            s.unroll.set((0, 0.0));
        }
    }
    let moves = !s.falls.with_untracked(Vec::is_empty)
        || s.back.with_untracked(Option::is_some)
        || s.settling(now);
    let runs = s.watch.with_untracked(Watch::running);
    if moves || runs && ui.section.get_untracked() == Section::Stopwatch {
        request_frame(move |_| beat(ui));
    } else if runs {
        let next = set_timeout(Duration::from_millis(1001 - now.rem_euclid(1000) as u64), move || beat(ui));
        s.pause.update_untracked(|p| *p = Some(next));
    } else {
        s.beating.set(false);
    }
}

fn wake(ui: Ui) {
    let s = ui.stopwatch;
    if let Some(slow) = s.pause.update_untracked(Option::take) {
        slow.cancel();
    } else if s.beating.get_untracked() {
        return;
    }
    s.beating.set(true);
    beat(ui);
}

/// Goes on counting where the window was closed, and follows whether the section is open.
pub fn follow_it(ui: Ui) {
    effect(move || {
        ui.section.get();
        untrack(|| wake(ui));
    });
}

fn nudge(ui: Ui, by: f32) {
    let push = ui.stopwatch.push;
    push.set(push.get_untracked() + by);
    push.spring_to(0.0, Spring::from_ratio(260.0, 0.5));
}

/// What the file says, where a command changed it.
pub fn reload(ui: Ui) {
    let (s, new) = (ui.stopwatch, watch::load());
    let old = s.watch.get_untracked();
    // On the way back to zero the file is there already.
    if new == old || s.back.with_untracked(Option::is_some) {
        return;
    }
    let runs = new.running();
    if runs != old.running() {
        s.pulled.set(0.0);
        s.glow.to(if runs { GLOW.0 } else { GLOW.1 }, Transition::ms(500).ease_in_out());
    }
    s.open.spring_to(if new.laps.is_empty() { 0.0 } else { 1.0 }, Spring::from_ratio(120.0, 1.0));
    crate::controls::drop_out(s.apart, !new.is_new());
    batch(|| {
        s.falls.update(Vec::clear);
        s.now.set(watch::now());
        s.watch.set(new);
    });
    wake(ui);
}

/// Start, Stop and Resume.
pub fn start_or_stop(ui: Ui) {
    let s = ui.stopwatch;
    if s.back.with_untracked(Option::is_some) {
        return;
    }
    let now = watch::now();
    s.now.set(now);
    let tail = untrack(|| s.tail());
    s.watch.update(|w| w.toggle(now));
    s.keep();
    let runs = s.watch.with_untracked(Watch::running);
    if runs {
        s.pulled.set(untrail(tail));
    } else {
        s.tail.set(tail);
        s.tail.spring_to(0.0, Spring::from_ratio(60.0, 1.0));
    }
    s.glow.to(
        if runs { GLOW.0 } else { GLOW.1 },
        Transition::ms(500).ease_in_out(),
    );
    crate::controls::drop_out(s.apart, true);
    nudge(ui, if runs { 0.35 } else { -0.35 });
    wake(ui);
}

pub fn lap(ui: Ui) {
    let (s, now) = (ui.stopwatch, watch::now());
    if s.back.with_untracked(Option::is_some) || !s.watch.with_untracked(Watch::running) {
        return;
    }
    let angle = s.watch.with_untracked(|w| angle_of(w.total(now)));
    batch(|| {
        s.watch.update(|w| w.lap(now));
        let lap = s.watch.with_untracked(|w| w.laps.len()) - 1;
        s.falls.update(|f| {
            f.push(Fall {
                lap,
                at: now,
                angle,
            })
        });
        s.took.set(now);
        s.unroll.set((now, s.scrolled.get_untracked()));
    });
    s.keep();
    s.open.spring_to(1.0, Spring::from_ratio(120.0, 0.95));
    nudge(ui, -0.2);
    wake(ui);
}

pub fn reset(ui: Ui) {
    let (s, now) = (ui.stopwatch, watch::now());
    let w = s.watch.get_untracked();
    if w.running() || w.is_new() || s.back.with_untracked(Option::is_some) {
        return;
    }
    let (place, scrolled) = untrack(|| (Place::now(ui), s.scrolled.get()));
    let ([x, y, _, tall], first) = (place.list, place.first());
    // Not from behind the buttons of the window.
    let top = if place.lead > 0.0 { TOOLBAR } else { y };
    let count = w.laps.len();
    let mut rows: Vec<_> = (0..count)
        .map(|n| {
            (
                n,
                (
                    x + SEED,
                    first - scrolled + (count - 1 - n) as f32 * ROW + ROW * 0.5,
                ),
            )
        })
        .filter(|(_, at)| (top..y + tall).contains(&at.1))
        .collect();
    rows.truncate(DROPS - 1);
    let time = w.total(now);
    s.falls.update(Vec::clear);
    let back = Back {
        at: now,
        angle: angle_of(time),
        time,
        rows,
    };
    s.gave.set(back.arrivals());
    s.back.set(Some(back));
    // A window that is closed on the way has it reset as well.
    watch::save(&Watch::default());
    s.glow.to(0.75, Transition::ms(300).ease_in_out());
    wake(ui);
}

/// The second button: Lap while it runs, and Reset while it stands still.
pub fn lap_or_reset(ui: Ui) {
    if ui.stopwatch.watch.with_untracked(Watch::running) {
        lap(ui);
    } else {
        reset(ui);
    }
}

/// Where things are in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    middle: (f32, f32),
    radius: f32,
    /// The height of the middle of the buttons, and half the width of each when both are out.
    buttons: f32,
    half: f32,
    /// Left, top, width and height of what the laps scroll in, and how far down in it the first one is.
    /// In a narrow window they scroll on under the buttons and the dial.
    list: [f32; 4],
    lead: f32,
}

impl Place {
    /// The dial in the middle, and with the list open to the left of it.
    fn wide((w, h): (f32, f32), open: f32) -> Self {
        let alone = ((h - 180.0) * 0.5).min(w * 0.235).max(40.0);
        let beside = alone.min((w - SIDES - LIST_LEAST) * 0.5).max(40.0);
        let list = LIST.min(w - 2.0 * beside - SIDES).max(1.0);
        // Both together are in the middle.
        let left = (w - (2.0 * beside + BESIDE + list)) * 0.5;
        let radius = mix(alone, beside, open);
        let middle = (mix(w * 0.5, left + beside, open), (h - 80.0) * 0.5);
        let buttons = middle.1 + radius + UNDER;
        let top = middle.1 - beside;
        Self {
            middle,
            radius,
            buttons,
            half: 62.0,
            list: [
                left + 2.0 * beside + BESIDE,
                top,
                list,
                2.0 * beside + UNDER + 24.0,
            ],
            lead: 0.0,
        }
    }

    /// Over the bar at the bottom of a narrow window: the dial, the buttons and then the list.
    fn low((w, h): (f32, f32), open: f32) -> Self {
        let (top, floor) = (TOOLBAR + 6.0, h - TABS - 2.0 * INSET);
        let most = (w * 0.41)
            .min((floor - top - UNDER_LOW - 24.0) * 0.5)
            .max(24.0);
        let radius = mix(most, most.min((h * 0.215).max(56.0)), open);
        let all = 2.0 * radius + UNDER_LOW + 24.0;
        let middle = (w * 0.5, mix((top + floor - all) * 0.5, top, open) + radius);
        let buttons = middle.1 + radius + UNDER_LOW;
        let list = buttons + 24.0 + 14.0;
        Self {
            middle,
            radius,
            buttons,
            half: 62.0_f32.min((w - 2.0 * INSET - crate::controls::APART_GAP) * 0.25),
            list: [20.0, 0.0, (w - 40.0).max(1.0), floor.max(0.0)],
            lead: list,
        }
    }

    fn of(size: (f32, f32), low: f32, open: f32) -> Self {
        let (a, b) = (Self::wide(size, open), Self::low(size, open));
        if low <= 0.0 {
            return a;
        }
        Self {
            middle: (
                mix(a.middle.0, b.middle.0, low),
                mix(a.middle.1, b.middle.1, low),
            ),
            radius: mix(a.radius, b.radius, low),
            buttons: mix(a.buttons, b.buttons, low),
            half: mix(a.half, b.half, low),
            list: std::array::from_fn(|i| mix(a.list[i], b.list[i], low)),
            lead: mix(a.lead, b.lead, low),
        }
    }

    fn now(ui: Ui) -> Self {
        Self::of(
            ui.main(),
            ui.low.get().clamp(0.0, 1.0),
            ui.stopwatch.open.get(),
        )
    }

    /// The top of the first row while nothing is scrolled.
    fn first(&self) -> f32 {
        self.list[1] + self.lead
    }

    fn on_rim(&self, angle: f32, out: f32) -> (f32, f32) {
        let r = self.radius * out;
        (
            self.middle.0 + angle.sin() * r,
            self.middle.1 - angle.cos() * r,
        )
    }

    /// Where a falling drop is: it is pushed out over the rim, its neck breaks, and it falls into the
    /// first row.
    fn falling(&self, angle: f32, t: f32) -> (f32, f32) {
        let (from, out) = (self.on_rim(angle, RIM), self.on_rim(angle, 1.34));
        let to = (self.list[0] + SEED, self.first() + ROW * 0.5);
        // It hangs on the rim for a moment, and then falls faster and faster.
        let way =
            0.11 * landing((t / 0.42).min(1.0)) + 0.89 * ((t - 0.26) / 0.74).max(0.0).powf(2.3);
        bezier(
            from,
            (mix(out.0, to.0, 0.25), out.1 - self.radius * 0.12),
            to,
            way,
        )
    }
}

#[derive(ShaderParams, Clone, Copy, PartialEq)]
struct Params {
    /// Where the box of the layer starts in the window.
    origin: [f32; 2],
    /// The middle of the dial and half its size, and at which angle the lamp is.
    dial: [f32; 4],
    /// Where the drop is and how long its tail, in radians, how bright the lamp and how big the drop.
    run: [f32; 4],
    /// The drops that are on their way, from their thick end to the thin one, and how thick those are.
    drops: [[f32; 4]; DROPS],
    sizes: [[f32; 4]; DROPS],
    /// How far the glass bends, how wide its edge is, the split of the colours and the softness.
    lens: [f32; 4],
    /// The light on the edge, the hint of the system colour, the line around it, and the light theme.
    look: [f32; 4],
    ground: [f32; 3],
    deep: [f32; 3],
    pale: [f32; 3],
    wet: [f32; 3],
    ink: [f32; 3],
}

static ROOM: Shader<Params> = Shader::new(
    "stopwatch room",
    concat!(
        include_str!("shaders/stopwatch.wgsl"),
        "fn seen(p: vec2<f32>, milk: f32) -> vec3<f32> { return room(p); }
        fn paint(f: Frag) -> vec4<f32> { return floor_of(f); }"
    ),
);
static DIAL: Shader<Params> = Shader::new(
    "stopwatch dial",
    concat!(
        include_str!("shaders/stopwatch.wgsl"),
        "fn seen(p: vec2<f32>, milk: f32) -> vec3<f32> { return room(p); }
        fn paint(f: Frag) -> vec4<f32> { return dial_of(f); }"
    ),
);
/// The same with laps under it: what they change is read from the window, and from the same with some
/// blur where the glass is milky.
static DIAL_OVER: Shader<Params> = Shader::new(
    "stopwatch dial over laps",
    concat!(
        include_str!("shaders/stopwatch.wgsl"),
        "fn seen(p: vec2<f32>, milk: f32) -> vec3<f32> {
            let at = (p - params.origin) * aw_box.scale;
            let clean = room(p);
            if (any(at < vec2<f32>(0.0)) || any(at > vec2<f32>(aw_box.size))) { return clean; }
            let v = mix(read0(at), read1(at), milk);
            let there = v.rgb + params.ground * (1.0 - v.a) - clean;
            return clean + there * mix(1.0, 0.5, milk);
        }
        fn paint(f: Frag) -> vec4<f32> { return dial_of(f); }"
    ),
);
/// Only its marks, where ShojiWM draws the glass.
static MARKS: Shader<Params> = Shader::new(
    "stopwatch marks",
    concat!(
        include_str!("shaders/stopwatch.wgsl"),
        "fn seen(p: vec2<f32>, milk: f32) -> vec3<f32> { return room(p); }
        fn paint(f: Frag) -> vec4<f32> { return marks_of(f); }"
    ),
);
static WET: Shader<Params> = Shader::new(
    "stopwatch drops",
    concat!(
        include_str!("shaders/stopwatch.wgsl"),
        "fn seen(p: vec2<f32>, milk: f32) -> vec3<f32> { return room(p); }
        fn paint(f: Frag) -> vec4<f32> { return drops_of(f); }"
    ),
);

pub fn preload() {
    for shader in [&ROOM, &DIAL, &DIAL_OVER, &MARKS, &WET] {
        shader.preload();
    }
}

/// The lamp and the dial move on this often while only the drop runs, in milliseconds. The lamp takes
/// that long for about a pixel, so it can't be seen, and all that is glass is over it.
const CALM: i64 = 50;
/// Boxes start and end on multiples of this, which are whole pixels at the usual scales.
const GRID: f32 = 20.0;
/// The shadow of the dial reaches this far.
const SHADOW: f32 = 52.0;

/// The smallest box on the grid around this one, given by its edges.
pub fn on_grid([left, top, right, bottom]: [f32; 4]) -> [f32; 4] {
    let (x, y) = ((left / GRID).floor() * GRID, (top / GRID).floor() * GRID);
    [x, y, (right / GRID).ceil() * GRID - x, (bottom / GRID).ceil() * GRID - y]
}

pub fn boxed(s: Style, [x, y, w, h]: [f32; 4]) -> Style {
    s.left(x).top(y).w(w).h(h)
}

/// The blur of the laps in the middle of the dial.
const MILK: f32 = 5.0;

fn rgb3(c: Color) -> [f32; 3] {
    [c.r, c.g, c.b]
}

/// The colour of the drops: that of the seconds on the city clocks.
fn wet(ui: Ui) -> Color {
    let p = ui.pal.get();
    colour(p.deep, 1.0).mix(p.on_sky, p.dark)
}

/// What the layers show. That of the room and the dial moves on less often while only the drop runs.
fn looks(ui: Ui, calm: bool) -> Params {
    let s = ui.stopwatch;
    {
        let place = Place::now(ui);
        let (m, p) = (ui.mats.get().water, ui.pal.get());
        let r = place.radius;
        let mut drops = [[0.0; 4]; DROPS];
        let mut sizes = [[0.0; 4]; DROPS];
        let mut count = 0;
        let mut put = |a: (f32, f32), b: (f32, f32), thick: f32, thin: f32| {
            if count < DROPS {
                drops[count] = [a.0, a.1, b.0, b.1];
                sizes[count] = [r * thick, r * thin, 0.0, 0.0];
                count += 1;
            }
        };
        let (falls, back) = (s.falls.get(), s.back.get());
        let still = calm && falls.is_empty() && back.is_none();
        let angle = if still {
            let now = s.now.get();
            let now = if s.watch.with(Watch::running) { now - now.rem_euclid(CALM) } else { now };
            s.watch.with(|w| angle_of(w.total(now)))
        } else {
            s.angle()
        };
        let mut lag = s.lag.get();
        if !calm && !falls.is_empty() || back.is_some() {
            let now = s.now.get();
            for f in &falls {
                let t = f.age(now) / FALL;
                if t < 1.0 {
                    let behind = place.falling(f.angle, (t - 0.06).max(0.0));
                    let thin = mix(0.8, 0.4, glide(((t - 0.2) / 0.4).clamp(0.0, 1.0)));
                    let thick = mix(0.8, 1.2, landing(t));
                    put(place.falling(f.angle, t), behind, DROP * thick, DROP * thin);
                }
            }
            if let Some(b) = &back {
                lag = b.lag(now);
                let to = place.on_rim(angle, RIM);
                for (n, (_, from)) in b.rows.iter().enumerate() {
                    let t = (ms(now - b.at) - SHRINK - n as f32 * b.apart()) / FLOW;
                    if t <= 0.0 || t >= 1.0 {
                        continue;
                    }
                    let over = ((from.0 + to.0) * 0.5, from.1.min(to.1) - 40.0);
                    // The dial draws it in, faster and faster.
                    let at = |t: f32| bezier(*from, over, to, t * t * (1.7 - 0.7 * t));
                    let thick = 0.034 * mix(0.8, 1.0, (t * 4.0).min(1.0));
                    put(at(t), at((t - 0.08).max(0.0)), thick, 0.013);
                }
            }
        }
        Params {
            origin: [0.0; 2],
            dial: [
                place.middle.0,
                place.middle.1,
                r + 4.0 * s.push.get(),
                angle + lag,
            ],
            run: if calm { [angle, 0.0, s.glow.get(), 0.0] } else { [angle, s.tail(), 0.0, DROP * s.plump()] },
            drops,
            sizes,
            // As the clocks of the cities, whose edge gathers the light around them, but less of it
            // on a dial this big. The numbers are for the values in the materials file.
            lens: [
                m.bend() * -2.2 * r,
                (m.rim() * 0.02435 * r).max(0.5),
                m.split() * 2.15,
                m.softness_px(),
            ],
            look: [
                m.highlight / 100.0 * 3.4,
                m.hint(),
                m.border / 100.0,
                1.0 - p.dark,
            ],
            ground: rgb3(p.ground),
            deep: p.deep,
            pale: p.pale,
            wet: rgb3(wet(ui)),
            ink: rgb3(Color::WHITE.mix(p.ink, 1.0 - p.dark)),
        }
    }
}

/// The window and the lamp, under the laps.
fn floor(looks: Memo<Params>) -> Div {
    shader(move || ROOM.params(looks.get()))
        .absolute()
        .inset(0.0)
}

/// The dial, over them.
fn dial(ui: Ui, looks: Memo<Params>) -> Div {
    // Reading the window costs a little, so only where a lap can be under the glass.
    let over = memo(move || !glass_available() && ui.low.get() > 0.0 && ui.stopwatch.scrolled.get() > 0.0);
    // The glass over laps reads far around it.
    let area = memo(move || {
        if over.get() {
            let (w, h) = ui.main();
            return [0.0, 0.0, w, h];
        }
        let [x, y, r, _] = looks.with(|l| l.dial);
        let r = r + SHADOW;
        on_grid([x - r, y - r, x + r, y + r])
    });
    let glass = move || {
        if !glass_available() {
            return Vec::new();
        }
        let ([left, top, ..], [x, y, r, _]) = (area.get(), looks.with(|l| l.dial));
        let rect = [x - r - left, y - r - top, 2.0 * r, 2.0 * r];
        vec![Glass::new("regular", [GlassPiece { rect, radius: r, ink: ui.pal.get().dark, ..GlassPiece::default() }])]
    };
    div().glass(glass).fill(move || {
        let [x, y, ..] = area.get();
        let looks = Params { origin: [x, y], ..looks.get() };
        if glass_available() {
            return MARKS.params(looks);
        }
        if !over.get() {
            return DIAL.params(looks);
        }
        let back = Image::backdrop();
        DIAL_OVER
            .params(looks)
            .inputs([back.clone(), back.blur(MILK)])
    })
    .absolute()
    .dyn_style(move |s| boxed(s, area.get()))
    .pointer_events_none()
}

/// The running drop, and over the whole window while others are on their way.
fn drops(ui: Ui) -> Div {
    let s = ui.stopwatch;
    let looks = memo(move || looks(ui, false));
    let area = memo(move || {
        if !s.falls.with(Vec::is_empty) || s.back.with(Option::is_some) {
            let (w, h) = ui.main();
            return [0.0, 0.0, w, h];
        }
        let place = Place::now(ui);
        let l = looks.get();
        let [angle, tail, _, own] = l.run;
        // A few points along the tail are enough: it is short, and there is room around it.
        let points = [0.0, 0.5, 1.0].map(|u| place.on_rim(angle - tail * u, RIM));
        let room = l.dial[2] * own + 6.0;
        let (mut a, mut b) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for (x, y) in points {
            a = (a.0.min(x), a.1.min(y));
            b = (b.0.max(x), b.1.max(y));
        }
        on_grid([a.0 - room, a.1 - room, b.0 + room, b.1 + room])
    });
    shader(move || {
        let [x, y, ..] = area.get();
        WET.params(Params { origin: [x, y], ..looks.get() })
    })
    .absolute()
    .dyn_style(move |s| boxed(s, area.get()))
    .pointer_events_none()
}

/// The big numbers.
const NUMBERS: f32 = 0.355;
const NUMBERS_LONG: f32 = 0.265;

pub fn numbers(size: f32) -> Style {
    Style::default()
        .font_family(NUMERALS)
        .text_size(size)
        .font_weight(FontWeight::BOLD)
}

fn time(ui: Ui) -> Div {
    let s = ui.stopwatch;
    let place = memo(move || Place::now(ui));
    let long = memo(move || s.shown() >= 3_600_000);
    let size =
        move || (place.get().radius * if long.get() { NUMBERS_LONG } else { NUMBERS }).round();
    let whole = memo(move || watch::clock(s.shown()));
    let part = memo(move || watch::hundredths(s.shown()));
    let laps = memo(move || s.watch.with(|w| w.laps.len()));
    let numbers_as = move |st: Style, much: f32| {
        st.font_family(NUMERALS)
            .text_size((size() * much).round())
            .font_weight(FontWeight::BOLD)
    };
    div()
        .absolute()
        .pointer_events_none()
        .flex()
        .flex_col()
        .items_center()
        .whitespace_nowrap()
        .dyn_style(move |st| {
            let (p, size) = (place.get(), size());
            st.left(p.middle.0 - p.radius)
                .w(p.radius * 2.0)
                // The numbers are in the middle, whether or not a lap is under them.
                .top(p.middle.1 - size * 0.5)
        })
        .child(
            div()
                .flex()
                .items_end()
                .line_height(LineHeight::Relative(1.0))
                .child(text(move || whole.get()).dyn_style(move |st| numbers_as(st, 1.0)))
                .child(text(move || part.get()).dyn_style(move |st| {
                    // Down to the same line as the big ones.
                    numbers_as(st, 0.5).ml(size() * 0.05).mb(size() * 0.09)
                })),
        )
        .child(
            text(move || {
                let n = laps.get();
                if n == 0 || s.back.with(Option::is_some) {
                    return String::new();
                }
                let now = s.now.get();
                format!(
                    "Lap {}\u{2002}{}",
                    n + 1,
                    s.watch.with(|w| watch::full(w.lap_time(now)))
                )
            })
            .font_weight(FontWeight::MEDIUM)
            .dyn_style(move |st| {
                let r = place.get().radius;
                let p = ui.pal.get();
                st.text_size((r * 0.078).max(13.0).round())
                    .mt(r * 0.05)
                    .text_color(p.ink.with_alpha(0.8))
            }),
        )
        .access(move |a| a.role(Role::Text).label(whole.get()))
}

/// A lap: its number, its time, and what the watch showed then.
fn row(ui: Ui, n: usize, took: i64) -> Div {
    let s = ui.stopwatch;
    let sum = s.watch.with_untracked(|w| w.laps[..=n].iter().sum::<i64>());
    let mark = memo(move || s.watch.with(|w| w.mark(n)));
    // How long ago its drop left the dial, while that matters.
    let age = memo(move || {
        let at = s
            .falls
            .with(|f| f.iter().find(|f| f.lap == n).copied());
        at.map_or(LANDED, |f| f.age(s.now.get()))
    });
    // How far it has turned into a drop again.
    let gone = memo(move || {
        let start = s.back.with(|b| {
            let b = b.as_ref()?;
            let i = b.rows.iter().position(|r| r.0 == n);
            Some(i.map(|i| (b.at, i as f32 * b.apart())))
        });
        match start {
            None => -1.0,
            Some(None) => SHRINK,
            Some(Some((at, wait))) => (ms(s.now.get() - at) - wait).clamp(-1.0, SHRINK),
        }
    });
    let place = memo(move || Place::now(ui));
    // It fades where it scrolls out of the list.
    let seen = move || {
        let count = s.watch.with(|w| w.laps.len());
        let place = place.get();
        let at =
            place.lead + count.saturating_sub(n + 1) as f32 * ROW - s.scrolled.get() - to_come(ui);
        let end = place.list[3];
        // At the top of a narrow window, before it gets to the buttons of the window.
        let low = ui.low.get().clamp(0.0, 1.0);
        let top = step(mix(-ROW * 0.8, 8.0, low), mix(0.0, TOOLBAR, low), at);
        top * (1.0 - step(end - ROW, end - ROW * 0.2, at))
    };
    // A lap under the glass can be seen, but not pressed.
    let covered = memo(move || {
        let (place, count) = (place.get(), s.watch.with(|w| w.laps.len()));
        let at = count.saturating_sub(n + 1) as f32 * ROW - s.scrolled.get() - to_come(ui);
        place.lead > 0.0 && at < 0.0
    });
    // The words come up one after the other, behind the water as it spreads.
    let words = move |nth: f32| {
        let left = if gone.get() < 0.0 {
            1.0
        } else {
            1.0 - step(0.0, 110.0, gone.get())
        };
        step(960.0 + nth * 60.0, 1190.0 + nth * 60.0, age.get()) * left
    };
    let come = move |st: Style, nth: f32| st.opacity(words(nth));
    // The drop spreads out over the row, or what is in the row draws together into one.
    let pill = div().absolute().dyn_style(move |st| {
        let (age, gone, w) = (age.get(), gone.get(), place.get().list[2]);
        let r = place.get().radius * DROP * 1.25;
        let (much, wide) = if gone >= 0.0 {
            if gone >= SHRINK {
                return st.hidden();
            }
            (step(0.0, 54.0, gone), 1.0 - both(gone / SHRINK))
        } else if (FALL - 10.0..LANDED).contains(&age) {
            (
                1.0 - step(880.0, LANDED, age),
                landing(((age - FALL) / 420.0).clamp(0.0, 1.0)),
            )
        } else {
            return st.hidden();
        };
        let half = mix(r, ROW * 0.5 - 4.0, wide);
        let left = mix(SEED - r, 0.0, wide);
        st.left(left)
            .w(mix(2.0 * r, w, wide))
            .top(ROW * 0.5 - half)
            .h(half * 2.0)
            .rounded(half)
            .opacity(much)
            .bg(wet(ui))
    });
    let quiet = move |st: Style| st.text_color(ui.pal.get().muted);
    div()
        .relative()
        .h(ROW)
        .text_size(16.0_f32)
        .dyn_style(move |st| {
            let st = st.w(place.get().list[2]).opacity(seen());
            if covered.get() {
                st.pointer_events_none()
            } else {
                st
            }
        })
        .child(pill)
        .child(
            div()
                .absolute()
                .inset(0.0)
                .flex()
                .items_center()
                .px(16.0_f32)
                .child(
                    div()
                        .w(64.0_f32)
                        .flex_none()
                        .child(format!("Lap {}", n + 1))
                        .dyn_style(move |st| come(quiet(st), 0.0)),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .gap(10.0_f32)
                        .whitespace_nowrap()
                        .font_weight(FontWeight::SEMIBOLD)
                        .font_axis(b"wdth", 106.0)
                        .dyn_style(move |st| {
                            let p = ui.pal.get();
                            come(st, 1.0).text_color(match mark.get() {
                                None => p.ink,
                                Some(true) => p.good,
                                Some(false) => p.bad,
                            })
                        })
                        .child(watch::full(took))
                        .child(
                            text(move || match mark.get() {
                                None => "",
                                Some(true) => "fastest",
                                Some(false) => "slowest",
                            })
                            .text_size(13.0_f32)
                            .font_weight(FontWeight::MEDIUM),
                        ),
                )
                .child(
                    div()
                        .flex_none()
                        .child(watch::full(sum))
                        .dyn_style(move |st| {
                            if place.get().list[2] < WITH_SUM {
                                return st.hidden();
                            }
                            come(quiet(st), 2.0)
                        }),
                ),
        )
        .child(
            div()
                .absolute()
                .left(0.0)
                .right(0.0)
                .bottom(0.0)
                .h(1.0_f32)
                .dyn_style(move |st| st.bg(ui.pal.get().ink.with_alpha(0.1 * words(2.0)))),
        )
        .access(move |a| a.role(Role::Row))
}

/// How far up the laps still are: they make room while the drop falls, once it is off the dial.
fn to_come(ui: Ui) -> f32 {
    let s = ui.stopwatch;
    s.falls.with(|f| {
        f.iter()
            .map(|f| ROW * (1.0 - glide((f.age(s.now.get()) / MAKES_ROOM).clamp(0.0, 1.0))))
            .sum()
    })
}

fn laps(ui: Ui) -> Div {
    let s = ui.stopwatch;
    let room = memo(move || to_come(ui));
    div()
        .absolute()
        .overflow_y_scroll()
        .scrollbar_color(Color::TRANSPARENT)
        .on_scrolled(move |at| s.scrolled.set_if_changed(at.y))
        .node_ref(s.list)
        .dyn_style(move |st| {
            let place = Place::now(ui);
            let [x, y, w, h] = place.list;
            if s.watch.with(|w| w.laps.is_empty()) || h - place.lead < ROW * 0.5 {
                return st.hidden();
            }
            st.left(x).top(y).w(w).h(h)
        })
        .access(|a| a.role(Role::Table).label("Laps"))
        .child(
            div()
                .flex()
                .flex_col()
                .dyn_style(move |st| st.pt(Place::now(ui).lead).mt(-room.get()))
                .child(for_each(
                    move || {
                        s.watch
                            .with(|w| w.laps.iter().copied().enumerate().rev().collect())
                    },
                    |(n, _): &(usize, i64)| *n,
                    move |(n, took)| row(ui, n, took),
                )),
        )
}

/// The section.
pub fn panel(ui: Ui) -> Div {
    let s = ui.stopwatch;
    let runs = memo(move || s.watch.with(Watch::running));
    let any = memo(move || s.watch.with(|w| !w.is_new()));
    let looks = memo(move || looks(ui, true));
    div()
        .absolute()
        .inset(0.0)
        .overflow_hidden()
        .dyn_style(move |st| st.rounded(corner(ui)))
        .on_pointer_down(move_window)
        .child(floor(looks))
        .child(laps(ui))
        .child(dial(ui, looks).plane(FACES))
        .child(drops(ui).plane(FACES))
        .child(time(ui).plane(FACES))
        .child(
            split_button(
                ui,
                Made::Glass,
                move || {
                    let p = Place::now(ui);
                    Pair::big(p.middle.0, p.buttons, p.half)
                },
                s.apart,
                (
                    move || match (runs.get(), any.get()) {
                        (true, _) => ("Stop", Tint::Stop),
                        (_, true) => ("Resume", Tint::Go),
                        _ => ("Start", Tint::Go),
                    },
                    move || start_or_stop(ui),
                ),
                (
                    move || {
                        if runs.get() {
                            ("Lap", Tint::Plain)
                        } else {
                            ("Reset", Tint::Stop)
                        }
                    },
                    move || lap_or_reset(ui),
                ),
            )
            // Someone who takes laps has the pointer there.
            .plane(FACES)
            .on_scroll(move |e| {
                s.list
                    .scroll_to(0.0, s.scrolled.get_untracked() + e.delta_y)
            }),
        )
}

/// Space starts and stops, L takes a lap and R resets. Whether it was one of them.
pub fn key(ui: Ui, e: &KeyboardEvent) -> bool {
    let m = e.modifiers;
    if e.repeat || m.ctrl || m.alt {
        return false;
    }
    let runs = ui.stopwatch.watch.with_untracked(Watch::running);
    match &e.key {
        // Someone who got to a button with Tab means that one.
        Key::Named(NamedKey::Space) if !ui.tabbed.get_untracked() => start_or_stop(ui),
        k if k.is_char('l') && runs => lap(ui),
        k if k.is_char('r') && !runs => reset(ui),
        _ => return false,
    }
    true
}

/// The drop that circles the icon of the stopwatch while it runs and another section is
/// open: how visible it is.
pub fn elsewhere(ui: Ui) -> Animated<f32> {
    let s = ui.stopwatch;
    follow(
        move || {
            let away = ui.section.get() != Section::Stopwatch;
            if away && s.watch.with(Watch::running) {
                1.0
            } else {
                0.0
            }
        },
        Flow::of(0.05).home(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::NARROW;
    use anti_webui::core::svg::measure_text;

    #[test]
    fn the_shader_is_valid() {
        for shader in [&ROOM, &DIAL, &DIAL_OVER, &MARKS, &WET] {
            anti_webui::wgpu::check_shader(shader).unwrap();
        }
    }

    #[test]
    fn nothing_overlaps_in_a_wide_window() {
        for w in [NARROW, 700.0, 900.0, 1120.0, 1600.0, 2560.0] {
            for h in [360.0, 500.0, 800.0, 1300.0] {
                for open in [0.0, 0.5, 1.0] {
                    let p = Place::of((w, h), 0.0, open);
                    assert!(
                        p.middle.0 - p.radius >= 60.0,
                        "{w} {h} {open} {p:?}"
                    );
                    assert!(
                        p.middle.1 - p.radius >= TOOLBAR - 4.0,
                        "{w} {h} {open} {p:?}"
                    );
                    assert!(p.buttons + 24.0 <= h - INSET, "{w} {h} {open} {p:?}");
                }
                let p = Place::of((w, h), 0.0, 1.0);
                let pair = p.middle.0 + 2.0 * p.half + crate::controls::APART_GAP * 0.5;
                assert!(
                    p.list[0] >= (p.middle.0 + p.radius).max(pair),
                    "{w} {h} {p:?}"
                );
                assert!(p.list[0] + p.list[2] <= w - INSET, "{w} {h} {p:?}");
                assert!(p.list[2] >= LIST_LEAST - 0.1, "{w} {h} {p:?}");
            }
        }
    }

    #[test]
    fn nothing_overlaps_in_a_narrow_window() {
        for w in [240.0, 314.0, 420.0, NARROW - 1.0] {
            for h in [400.0, 560.0, 760.0, 1000.0] {
                for open in [0.0, 1.0] {
                    let p = Place::of((w, h), 1.0, open);
                    assert!(p.middle.1 - p.radius >= TOOLBAR, "{w} {h} {open} {p:?}");
                    assert!(p.buttons + 24.0 <= h - TABS - INSET, "{w} {h} {open} {p:?}");
                    assert!(p.middle.0 - p.radius >= INSET, "{w} {h} {open} {p:?}");
                }
            }
        }
    }

    #[test]
    fn the_numbers_fit_between_the_marks() {
        crate::font();
        let r = 200.0;
        for (whole, much) in [
            ("00:00", NUMBERS),
            ("88:88", NUMBERS),
            ("188:88:88", NUMBERS_LONG * 0.8),
            ("8:88:88", NUMBERS_LONG),
        ] {
            let size = r * much;
            let wide = measure_text(whole, &numbers(size)).0
                + size * 0.05
                + measure_text(".88", &numbers(size * 0.5)).0;
            assert!(wide <= 2.0 * r * (RIM - DROP) - 12.0, "{whole} {wide}");
        }
    }

    #[test]
    fn a_reset_ends_at_the_top_and_at_zero() {
        for (angle, to) in [(1.0, 0.0), (5.0, TAU)] {
            let b = Back {
                at: 0,
                angle,
                time: 254_000,
                rows: vec![(0, (0.0, 0.0)); 15],
            };
            let end = (b.sweep() + b.takes()) as i64 + 1;
            assert!(end < 1700, "{end}");
            assert_eq!((b.angle(0), b.shown(0)), (angle, 254_000));
            assert_eq!((b.angle(end), b.shown(end)), (to, 0));
        }
    }

    #[test]
    fn the_tail_never_reaches_behind_where_the_drop_started() {
        for n in 0..400 {
            let way = n as f32 * 0.01;
            let tail = trail(way);
            assert!(tail <= way && tail < TAIL + 1e-4, "{way} {tail}");
            // Started again with some of it left, it goes on from there.
            assert!((trail(untrail(tail)) - tail).abs() < 1e-3, "{way} {tail}");
        }
        for angle in [0.5, 3.0, 4.0, 6.0] {
            let b = Back {
                at: 0,
                angle,
                time: 0,
                rows: Vec::new(),
            };
            for at in 0..900 {
                assert!(
                    b.tail(at).abs() <= (b.angle(at) - angle).abs() + 1e-5,
                    "{angle} {at}"
                );
            }
        }
    }

    #[test]
    fn a_drop_falls_from_the_rim_into_the_first_row() {
        let p = Place::of((1120.0, 800.0), 0.0, 1.0);
        assert_eq!(p.falling(2.0, 0.0), p.on_rim(2.0, RIM));
        let (x, y) = p.falling(2.0, 1.0);
        assert!((x - p.list[0] - SEED).abs() < 0.01 && (y - p.first() - ROW * 0.5).abs() < 0.01);
    }
}
