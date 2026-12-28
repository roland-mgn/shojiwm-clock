//! The timers: flat cards, each with the soft dial of a kitchen timer, which clicks back to zero. In the
//! first one a time is set. How they count is in `timers.rs`.

use crate::bar::{EDIT, Edits, FIRST, HEIGHT, STRIP, TOP, edit_buttons, edit_drops, layout};
use crate::cards::{ABOVE, Grid, MARK, fit, margin, mark, name_text, undoing};
use crate::controls::{Drops, Made, Pair, Tint, drop_out, icon, press, ringed, split_button, swell, water};
use crate::edges::{Melt, melting};
use crate::material::{Flow, hex, mix, step};
use crate::metrics::{GAP, INSET};
use crate::tabs::move_window;
use crate::stopwatch::numbers;
use crate::theme::colour;
use crate::timers::{self, COLOURS, MOST, State, Timer, clock, says};
use crate::ui::{CONTROLS, NUMERALS, Section, Ui, corner};
use anti_webui::core::animation::Timeout;
use anti_webui::core::svg::measure_text;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;
use std::cell::{Cell, RefCell};
use std::f32::consts::TAU;
use std::time::Duration;

/// How long a dial winds up when it is started, in milliseconds.
const WINDS: f32 = 800.0;
/// How it goes on by a second or a click: quickly, with a little give.
const TICK: (f32, f32) = (1100.0, 0.42);
/// The colour of a timer that is over spreads this long, and draws back.
const SPREADS: (u64, u64) = (500, 300);

/// A low card, the first one of those, and what is between them.
const LOW: f32 = 84.0;
const LOW_FIRST: f32 = 250.0;
const LOW_GAP: f32 = 10.0;
/// From the bottom of a tall card to the buttons, and from the right of a low one.
const UNDER: f32 = 12.0;
/// The size of an arrow, and how far the numbers of a wheel are apart.
const ARROW: (f32, f32) = (52.0, 34.0);
const PITCH: f32 = 34.0;
/// How high a preset is, and how far they are apart.
const CHIP: f32 = 28.0;
const CHIP_GAP: f32 = 6.0;
/// The band behind the numbers that are set, and its corners: those of the card less what is between
/// them, so that both have the same middle.
const BAND: f32 = 38.0;
const INNER: f32 = 8.0;
/// The dot that shows the colour, those to pick from, and what can be pressed of them.
const DOT: f32 = 12.0;
const PICK: f32 = 18.0;
const TOUCH: f32 = 28.0;

/// One of the three wheels that a time is set with.
#[derive(Clone, Copy)]
struct Wheel {
    name: &'static str,
    unit: &'static str,
    count: i32,
    /// Where it stands and where it goes. It turns on and on, so both go over the count.
    at: Animated<f32>,
    to: Signal<i32>,
}

impl Wheel {
    fn new(name: &'static str, unit: &'static str, count: i32, at: i32) -> Self {
        Self { name, unit, count, at: animated(at as f32), to: signal(at) }
    }
    fn value(&self) -> i64 {
        i64::from(self.to.get().rem_euclid(self.count))
    }
    fn go(&self, to: i32) {
        self.to.set(to);
        self.at.spring_to(to as f32, Spring::from_ratio(420.0, 1.0));
    }
    fn by(&self, n: i32) {
        self.go(self.to.get_untracked() + n);
    }
    /// The short way to a value.
    fn set(&self, value: i32) {
        let at = self.to.get_untracked();
        let half = self.count / 2;
        self.go(at + (value - at + half).rem_euclid(self.count) - half);
    }
}

/// What the section knows. Everything in it is a handle, so it is copied around.
#[derive(Clone, Copy)]
pub struct Timers {
    list: Signal<Vec<Timer>>,
    /// The moment that is shown. It moves on when a second of one of them is over.
    now: Signal<i64>,
    next: Signal<Option<Timeout>>,
    /// The timer that was started last, and when. It winds up.
    wound: Signal<(u64, i64)>,
    wheels: [Wheel; 3],
    scrolled: Signal<f32>,
    picked: Signal<Vec<u64>>,
    /// What there was before some were deleted, until it can no longer be brought back.
    removed: Signal<Option<Vec<Timer>>>,
    /// The timer whose colour is being picked.
    picking: Signal<Option<u64>>,
    /// The lengths that are used most, in seconds.
    presets: Signal<[i64; 4]>,
}

impl Timers {
    pub fn new() -> Self {
        Self {
            list: signal(timers::load()),
            now: signal(timers::now()),
            next: signal(None),
            wound: signal((0, 0)),
            wheels: [
                Wheel::new("hours", "h", 24, 0),
                Wheel::new("minutes", "min", 60, 5),
                Wheel::new("seconds", "s", 60, 0),
            ],
            scrolled: signal(0.0),
            picked: signal(Vec::new()),
            removed: signal(None),
            picking: signal(None),
            presets: signal(timers::presets()),
        }
    }

    fn keep(&self) {
        self.list.with_untracked(|l| timers::save(l));
    }

    /// The seconds that the wheels are set to.
    fn set(&self) -> i64 {
        let [h, m, s] = self.wheels.map(|w| w.value());
        h * 3600 + m * 60 + s
    }

    fn change(&self, ui: Ui, id: u64, f: impl FnOnce(&mut Timer, i64)) {
        let now = timers::now();
        batch(|| {
            self.list.update(|l| {
                if let Some(t) = l.iter_mut().find(|t| t.id == id) {
                    f(t, now);
                }
            });
            beat(ui);
        });
        self.keep();
    }

    fn start(&self, ui: Ui, length: i64) {
        let now = timers::now();
        if length == 0 {
            return;
        }
        timers::used(length);
        self.presets.set_if_changed(timers::presets());
        let id = self.list.with_untracked(|l| l.iter().map(|t| t.id).max().unwrap_or(0) + 1);
        batch(|| {
            self.wound.set((id, now));
            self.list.update(|l| l.insert(0, Timer::new(id, length.min(MOST), now)));
            beat(ui);
        });
        self.keep();
    }

    fn remove(&self, ids: &[u64]) {
        let now = self.list.get_untracked();
        // Several in a row come back together.
        let before = self.removed.get_untracked().unwrap_or_else(|| now.clone());
        let before = brought_back(before, now);
        batch(|| {
            self.list.update(|l| l.retain(|t| !ids.contains(&t.id)));
            self.picked.set(Vec::new());
            self.removed.set(Some(before));
        });
        self.keep();
    }

    fn pick(&self, id: u64) {
        self.picked.update(|l| match l.iter().position(|p| *p == id) {
            Some(n) => {
                l.remove(n);
            }
            None => l.push(id),
        });
    }

    fn undo(&self, ui: Ui) {
        let Some(before) = self.removed.get_untracked() else {
            return;
        };
        let before = brought_back(before, self.list.get_untracked());
        batch(|| {
            self.list.set(before);
            self.removed.set(None);
            beat(ui);
        });
        self.keep();
    }

    /// Escape: ends what is open. Whether something was.
    pub fn escape(&self) -> bool {
        let picks = self.picking.get_untracked().is_some();
        self.picking.set_if_changed(None);
        picks
    }
}

/// Looks at the time, has those ring that are over, and does so again when there is something new.
fn beat(ui: Ui) {
    let t = ui.timers;
    if let Some(next) = t.next.update_untracked(Option::take) {
        next.cancel();
    }
    let now = timers::now();
    if t.list.with_untracked(|l| l.iter().any(|t| t.is_due(now))) {
        t.list.update(|l| l.iter_mut().filter(|t| t.is_due(now)).for_each(Timer::ring));
        t.keep();
    }
    t.now.set(now);
    let seen = ui.section.get_untracked() == Section::Timer;
    let next = t.list.with_untracked(|l| l.iter().filter_map(|t| t.next(now, seen)).min());
    if let Some(ms) = next {
        let next = set_timeout(Duration::from_millis(ms.max(1) as u64), move || beat(ui));
        t.next.update_untracked(|n| *n = Some(next));
    }
}

/// What the file says, where the helper changed it.
pub fn reload(ui: Ui) {
    let (t, list) = (ui.timers, timers::load());
    if t.list.with_untracked(|l| *l != list) {
        t.list.set(list);
        t.presets.set_if_changed(timers::presets());
        beat(ui);
    }
}

/// Goes on counting where the window was closed, and follows whether the section is open.
pub fn follow_it(ui: Ui) {
    let t = ui.timers;
    effect(move || {
        ui.section.get();
        untrack(|| {
            t.picking.set(None);
            beat(ui);
        });
    });
    effect(move || {
        if ui.editing.get() {
            t.picking.set(None);
        } else {
            t.picked.set(Vec::new());
        }
    });
    // After the computer slept the wait for the next one is too long.
    effect(move || {
        ui.now.get();
        let now = timers::now();
        if t.list.with_untracked(|l| l.iter().any(|t| t.is_due(now - 100))) {
            untrack(|| beat(ui));
        }
    });
    effect(move || {
        if t.removed.get().is_some() {
            set_timeout(Duration::from_secs(8), move || t.removed.set(None));
        }
    });
}

/// Where a card is and how big.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// The tall cards of a grid like that of the cities, and the low ones, with the first one higher.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Places {
    room: f32,
    grid: Grid,
    low: f32,
}

impl Places {
    fn now(ui: Ui) -> Self {
        let room = ui.main().0;
        Self { room, grid: Grid::tall(room), low: ui.low.get().clamp(0.0, 1.0) }
    }

    fn at(&self, n: usize) -> Place {
        let (g, t) = (&self.grid, self.low);
        let (x, y) = g.at(n);
        let margin = margin(self.room);
        let (top, high) = match n {
            0 => (0.0, LOW_FIRST),
            _ => (LOW_FIRST + LOW_GAP + (n - 1) as f32 * (LOW + LOW_GAP), LOW),
        };
        Place {
            x: mix(x, margin, t),
            y: mix(y, top, t) + ABOVE,
            w: mix(g.width, (self.room - 2.0 * margin).max(120.0), t),
            h: mix(g.height, high, t),
        }
    }

    /// Which of so many timers belongs where a card is held.
    fn place(&self, (x, y): (f32, f32), count: usize) -> usize {
        let y = y - ABOVE;
        let n = if self.low > 0.5 {
            ((y + LOW * 0.5 - LOW_FIRST - LOW_GAP) / (LOW + LOW_GAP)).max(0.0) as usize
        } else {
            // The first place is that of the card where a time is set.
            self.grid.place((x, y), count + 1).saturating_sub(1)
        };
        n.min(count.saturating_sub(1))
    }

    /// How high this many cards are together.
    fn all(&self, count: usize) -> f32 {
        let low = LOW_FIRST + (count - 1) as f32 * (LOW + LOW_GAP);
        mix(self.grid.all(count), low, self.low)
    }
}

/// The dial in a card: its middle, how far out it goes, the groove, the knob, and how much it is the
/// one of a tall card.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dial {
    x: f32,
    y: f32,
    out: f32,
    groove: (f32, f32),
    knob: f32,
    big: f32,
}

impl Dial {
    fn of(w: f32, h: f32, low: f32) -> Self {
        let out = ((w - 26.0) * 0.5).min((h - 59.0) * 0.5).clamp(60.0, 131.0);
        let m = |a: f32, b: f32| mix(a, b, low);
        Self {
            x: m(w * 0.5, 45.0),
            y: m(7.0 + out, h * 0.5),
            out: m(out, 33.0),
            groove: (m(out - 29.0, 24.0), m(out - 17.0, 32.0)),
            knob: m(out - 34.0, 19.0),
            big: 1.0 - low,
        }
    }
    /// Where the numbers are, `turn` of the way round.
    fn number(&self, turn: f32) -> (f32, f32) {
        let (sin, cos) = (turn * TAU).sin_cos();
        let r = self.out - 7.0;
        (self.x + sin * r, self.y - cos * r)
    }
}

/// Where the buttons of a card are. In a low one they are at the right.
fn pair(w: f32, h: f32, low: f32, there: f32) -> Pair {
    // Where there is little room they are a little less wide.
    let small = if w < 340.0 { 30.0 } else { 36.0 };
    let half = mix(46.0, small, low);
    let mut p = Pair::small(0.0, mix(h - UNDER - 18.0, h * 0.5, low), half);
    p.x = mix(w * 0.5, w - UNDER - 2.0 * half - p.gap * 0.5, low);
    p.aside = (half + p.gap * 0.5) * low;
    p.there = there;
    p
}

#[derive(ShaderParams, Clone, Copy, PartialEq)]
struct Params {
    /// The middle of the ring, and where it is from inside to outside.
    dial: [f32; 4],
    /// How far it is filled, in radians, and how visibly, and how far the colour has spread.
    run: [f32; 4],
    base: [f32; 4],
    track: [f32; 4],
    hue: [f32; 4],
}

static CARD: Shader<Params> = Shader::new("timer", include_str!("shaders/timer.wgsl"));

pub fn preload() {
    CARD.preload();
    POUR.preload();
}

/// The empty part of a ring, in the light theme and in the dark one.
const TRACK: (u32, u32) = (0xe5e5ea, 0x3a3a3c);
/// What is written on the colour of a timer.
const ON: (u32, u32) = (0xffffff, 0x17131f);

fn two(ui: Ui, (light, dark): (u32, u32)) -> Color {
    colour(hex(light), 1.0).mix(colour(hex(dark), 1.0), ui.pal.get().dark)
}

/// The colour that one of the list has now.
fn hue(ui: Ui, n: usize) -> Color {
    match COLOURS[n] {
        _ if n == 0 => ui.pal.get().accent,
        (_, light, dark) => two(ui, (light, dark)),
    }
}

fn flat(c: Color) -> [f32; 4] {
    [c.r, c.g, c.b, 1.0]
}

/// A line of words with its middle at `y`.
fn line(s: Style, y: f32, size: f32) -> Style {
    let high = (size * 1.4).round();
    s.top(y - high * 0.5).h(high).text_size(size).line_height(LineHeight::Px(high))
}

/// The name of a timer and what is under it.
const NAME: f32 = 14.0;
const NOTE: f32 = 13.0;

/// The biggest numbers that have room, at most as big as `most`.
fn number_size(words: &str, room: f32, most: f32) -> f32 {
    let wide = measure_text(words, &numbers(100.0)).0.max(1.0);
    (room / wide * 100.0).min(most).max(8.0)
}

/// A card of a timer.
fn card(ui: Ui, first: Timer, places: Memo<Places>) -> Div {
    let all = ui.timers;
    let id = first.id;
    let index = memo(move || all.list.with(|l| l.iter().position(|t| t.id == id)));
    // It stays what it was while it goes away.
    let last = RefCell::new(first);
    let timer = memo(move || {
        all.list.with(|l| {
            if let Some(t) = l.iter().find(|t| t.id == id) {
                last.replace(t.clone());
            }
        });
        last.borrow().clone()
    });
    let left = memo(move || timer.with(|t| t.shown(all.now.get())));
    let over = memo(move || timer.with(|t| matches!(t.state, State::Over(_))));

    // It slides out from under the first one when it is started, and to its place on a spring. With
    // the window it moves at once.
    let started = move || {
        let (who, at) = all.wound.get();
        who == id && timers::now() - at < 400
    };
    let slot = move || places.get().at(index.get().unwrap_or(0) + 1);
    let from = untrack(|| if started() { places.get().at(0) } else { slot() });
    let at = animated((from.x, from.y));
    let seen_at = Cell::new(untrack(|| places.get()));
    let held = signal(false);
    let lift = follow(
        move || if held.get() { 1.0 } else { 0.0 },
        Flow::of(ui.mats.get_untracked().flat.flow).held(),
    );
    let picked = memo(move || all.picked.with(|p| p.contains(&id)));
    let lighter = follow(
        move || if picked.get() || held.get() { 1.0 } else { 0.0 },
        Transition::ms(140).ease_out(),
    );
    effect(move || {
        let p = places.get();
        let resized = seen_at.replace(p) != p;
        if index.get().is_none() || held.get() {
            return;
        }
        let to = slot();
        if resized {
            at.set((to.x, to.y));
        } else {
            at.spring_to((to.x, to.y), Spring::from_ratio(220.0, 0.96));
        }
    });
    let low = move || places.get().low;
    let size = memo(move || {
        let p = places.get().at(1);
        (p.w, p.h)
    });
    let dial = memo(move || {
        let (w, h) = size.get();
        Dial::of(w, h, low())
    });

    // How far round the time that is left goes, which clicks on once a second, and all of it again
    // while it winds up.
    let share = move || timer.with(|t| left.get() as f32 / t.turn as f32);
    let turned = animated(untrack(share));
    effect(move || turned.spring_to(share(), Spring::from_ratio(TICK.0, TICK.1)));
    let wind = animated(1.0_f32);
    effect(move || {
        if started() {
            wind.set(0.0);
            wind.to(1.0, Transition::ms(WINDS as u64).linear());
        }
    });
    let turn = move || {
        let t = wind.get();
        if t >= 1.0 {
            return turned.get();
        }
        let s = timer.with(Timer::scale);
        let to = left.get() as f32 * (1.0 - (1.0 - t).powf(2.4));
        (to / s.click as f32).round() * s.click as f32 / s.turn as f32
    };

    let spread = follow(
        move || if over.get() { 1.0 } else { 0.0 },
        Transition::ms(untrack(|| if over.get() { SPREADS.1 } else { SPREADS.0 })).ease_in_out(),
    );
    let bright = follow(
        move || if timer.with(Timer::runs) { 1.0 } else { 0.5 },
        Transition::ms(200).ease_out(),
    );
    let mine = follow(
        move || hue(ui, timer.with(|t| t.colour)),
        Transition::ms(200).ease_out(),
    );
    // What is written on the card, of the theme or on its colour.
    let words = move |c: Color| c.mix(two(ui, ON), step(0.25, 0.6, spread.get()));

    let picking = memo(move || all.picking.get() == Some(id));
    let open = animated(0.0_f32);
    effect(move || {
        let on = picking.get();
        let ms = if on { POURS } else { POURS / BACK };
        open.to(if on { 1.0 } else { 0.0 }, Transition::ms(ms as u64).linear());
    });
    // In a low card the colours take the place of all but the dial.
    let clear = move || 1.0 - low() * step(0.0, 0.4, open.get());

    let paint = move || {
        let ((w, h), d, p) = (size.get(), dial.get(), ui.pal.get());
        CARD.params(Params {
            dial: [d.x, d.y, d.groove.0, d.groove.1],
            run: [turn().clamp(0.0, 1.0) * TAU, bright.get(), spread.get() * w.hypot(h), 0.0],
            base: flat(p.card.mix(p.raised, lighter.get())),
            track: flat(two(ui, TRACK)),
            hue: flat(mine.get()),
        })
    };

    let digits = memo(move || clock(left.get()));
    let digit_size = move || {
        let ((w, _), d, words) = (size.get(), dial.get(), digits.get());
        let most = match words.len() {
            ..=4 => 41.0,
            5 => 32.0,
            _ => 28.0,
        };
        let buttons = pair(w, 0.0, 1.0, 1.0);
        let room = buttons.x - 2.0 * buttons.half - buttons.gap * 0.5 - 12.0 - 90.0;
        let cap = if words.len() > 5 { 24.0 } else { 28.0 };
        (most * d.out / 102.0, number_size(&words, room, cap), room)
    };
    let number = text(move || digits.get())
        .absolute()
        .whitespace_nowrap()
        .pointer_events_none()
        .font_family(NUMERALS)
        .font_weight(FontWeight::BOLD)
        .dyn_style(move |s| {
            let ((w, _), d, (big, small, _)) = (size.get(), dial.get(), digit_size());
            let s = s.text_color(words(ui.pal.get().ink)).opacity(clear());
            // It is in the middle of a big dial, and starts beside a small one.
            if low() > 0.45 {
                line(s, d.y - 11.0, small).left(90.0)
            } else {
                line(s, d.y - 11.0, big).left(0.0).w(w).text_align(TextAlign::Center)
            }
        });

    let naming = signal(false);
    let name_room = move || {
        if low() > 0.45 { (digit_size().2 - 19.0).max(24.0) } else { dial.get().knob * 1.42 }
    };
    // Where the name is: its left edge, its width and its middle.
    let name_at = move || {
        let (d, room) = (dial.get(), name_room());
        if low() > 0.45 { (109.0, room, d.y + 15.0) } else { (d.x - room * 0.5, room, d.y + 21.0 * d.out / 101.0) }
    };
    let name = press(ui, div())
        .absolute()
        .rounded(12.0_f32)
        .flex()
        .items_center()
        .whitespace_nowrap()
        .cursor(CursorIcon::Text)
        .style(&name_text(NAME))
        .dyn_style(move |s| {
            let (x, w, y) = name_at();
            let s = s.left(x).w(w).top(y - 12.0).h(24.0).text_color(words(ui.pal.get().ink));
            let s = if low() > 0.45 { s } else { s.justify_center() };
            if naming.get() || clear() <= 0.0 { s.hidden() } else { s.opacity(clear()) }
        })
        .child(text(move || fit(&timer.with(Timer::named), name_room(), &name_text(NAME))))
        .access(move |a| a.role(Role::Button).label(format!("Rename {}", timer.with(Timer::named))))
        .disabled(move || ui.editing.get())
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| naming.set(true));
    let field = show(
        move || naming.get(),
        move || {
            let (typed, field) = (signal(untrack(|| timer.get()).name), node_ref());
            let done = move |keeps: bool| {
                if !naming.get_untracked() {
                    return;
                }
                naming.set(false);
                if keeps {
                    let new = typed.get_untracked().trim().chars().take(24).collect();
                    all.change(ui, id, |t, _| t.name = new);
                }
            };
            set_timeout(Duration::from_millis(1), move || {
                let old = typed.get_untracked();
                field.focus();
                // Typing takes the place of the old name.
                field.set_text(&old, (0, old.len()));
            });
            text_input()
                .node_ref(field)
                .value(typed)
                .placeholder(says(untrack(|| timer.get()).length))
                .absolute()
                .style(&name_text(NAME))
                .px(6.0_f32)
                .py(0.0_f32)
                .border(0.0_f32)
                .rounded(12.0_f32)
                .dyn_style(move |s| {
                    let ((x, w, y), p) = (name_at(), ui.pal.get());
                    let s = s
                        .left(x - 6.0)
                        .w(w + 12.0)
                        .top(y - 12.0)
                        .h(24.0)
                        .bg(p.ground)
                        .text_color(p.ink)
                        .caret_color(p.accent)
                        .selection_color(p.accent.with_alpha(0.35));
                    ringed(s, ui)
                })
                .access(|a| a.label("Name of the timer"))
                .on_focus_change(move |on| {
                    if !on {
                        done(true);
                    }
                })
                .on_key_down(move |e| {
                    match e.key {
                        Key::Named(NamedKey::Enter) => done(true),
                        Key::Named(NamedKey::Escape) => done(false),
                        _ => return,
                    }
                    e.prevent_default();
                    e.stop_propagation();
                })
        },
    );
    let note = text(move || {
        timer.with(|t| match t.state {
            State::Over(_) => String::from("Done"),
            State::Waits(_) => String::from("Paused"),
            _ if t.name.is_empty() => String::new(),
            _ => says(t.length),
        })
    })
    .absolute()
    .left(0.0)
    .whitespace_nowrap()
    .pointer_events_none()
    .text_align(TextAlign::Center)
    .font_weight(FontWeight::MEDIUM)
    .dyn_style(move |s| {
        let ((w, _), d, t) = (size.get(), dial.get(), low());
        // What is written can't be hidden, only see-through.
        line(s, d.y + 39.0 * d.out / 101.0, NOTE).w(w)
            .text_color(words(ui.pal.get().muted))
            .opacity(if naming.get() { 0.0 } else { (1.0 - t / 0.45).max(0.0) })
    });

    let from = Cell::new((0.0, 0.0));
    let ring = signal(false);
    div()
        .absolute()
        .overflow_hidden()
        .on_focus_visible(move |v| ring.set(v))
        .dyn_style(move |s| {
            let ((x, y), (w, h), t) = (at.get(), size.get(), lift.get());
            let s = s.left(x).top(y).w(w).h(h).rounded(ui.mats.get().flat.radius());
            let s = if ui.editing.get() { s.cursor(CursorIcon::Pointer) } else { s };
            let s = if ring.get() { ringed(s, ui) } else { s };
            if !held.get() && t <= 0.01 {
                return s;
            }
            // As a city that is held. It goes over the first card too.
            s.scale(1.0 + 0.025 * t).z_index(2).shadows(vec![BoxShadow {
                offset_x: 0.0,
                offset_y: 14.0 * t,
                blur: 34.0 * t,
                spread: 0.0,
                color: Color::BLACK.with_alpha(0.3 * t),
                inset: false,
            }])
        })
        .fill(paint)
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| {
            if ui.editing.get_untracked() {
                all.pick(id);
            }
        })
        .on_grab(move |e| match e.phase {
            GrabPhase::Start => {
                from.set(at.get_untracked());
                held.set(true);
            }
            GrabPhase::Move => {
                let (x, y) = from.get();
                let to = (x + e.total.x, y + e.total.y);
                // Right under the pointer: a spring here trails behind it.
                at.set(to);
                let n = untrack(|| places.get()).place(to, all.list.with_untracked(Vec::len));
                if let Some(now) = untrack(|| index.get()).filter(|now| *now != n) {
                    all.list.update(|l| {
                        let t = l.remove(now);
                        l.insert(n, t);
                    });
                }
            }
            GrabPhase::End | GrabPhase::Cancel => {
                held.set(false);
                all.keep();
            }
        })
        .child(knob(ui, id, timer, left, dial))
        .child(scale(timer, dial, move || words(ui.pal.get().muted), move || 1.0 - step(0.0, 0.5, open.get())))
        .child(number)
        .child(name)
        .child(field)
        .child(note)
        .child(buttons(ui, id, timer, size, places, clear).disabled(move || ui.editing.get()))
        .child(colours(ui, id, timer, size, places, (mine, open), words))
        .child(mark(
            ui,
            picked,
            move || {
                let (h, low) = (size.get().1, low());
                (mix(12.0, (h - MARK) * 0.5, low), mix(12.0, 18.0, low))
            },
            move || {
                let p = ui.pal.get();
                (words(p.ink), words(p.accent), if spread.get() > 0.5 { mine.get() } else { p.ground })
            },
        ))
        .access(move |a| {
            let t = timer.get();
            let a = a.label(format!("{}, {} left", t.named(), says(left.get())));
            if ui.editing.get() { a.role(Role::Checkbox).checked(picked.get()) } else { a.role(Role::Group) }
        })
        .focusable()
}

/// What a dial is turned with: by its edge like that of a kitchen timer, or with the arrow keys.
fn knob(ui: Ui, id: u64, timer: Memo<Timer>, left: Memo<i64>, dial: Memo<Dial>) -> Div {
    let all = ui.timers;
    let ring = signal(false);
    // Where the pointer was, and what it turned since the last click, in turns.
    let (was, sum) = (Cell::new(0.0_f32), Cell::new(0.0_f32));
    div()
        .absolute()
        .cursor(CursorIcon::Grab)
        .focusable()
        .on_focus_visible(move |v| ring.set(v))
        .dyn_style(move |s| {
            let d = dial.get();
            let r = mix(d.out - 7.0, d.out, 1.0 - d.big);
            let s = s.left(d.x - r).top(d.y - r).size(2.0 * r).rounded(r);
            if ring.get() { ringed(s, ui) } else { s }
        })
        .access(move |a| {
            a.role(Role::Slider)
                .label(format!("{}, time left", timer.with(Timer::named)))
                .value(left.get() as f64, 0.0, timer.with(|t| t.turn) as f64)
                .value_text(says(left.get()))
        })
        .disabled(move || ui.editing.get())
        .on_pointer_down(|e| e.stop_propagation())
        .grab_threshold(0.0)
        .on_grab(move |e| {
            let (x, y) = (
                e.local.x - e.rect.width as f32 * 0.5,
                e.local.y - e.rect.height as f32 * 0.5,
            );
            let at = x.atan2(-y) / TAU;
            match e.phase {
                GrabPhase::Start => {
                    was.set(at);
                    sum.set(0.0);
                }
                GrabPhase::Move => {
                    let by = (at - was.replace(at) + 0.5).rem_euclid(1.0) - 0.5;
                    // Around the middle a little is a lot.
                    if x.hypot(y) < e.rect.width as f32 * 0.08 {
                        return;
                    }
                    let s = untrack(|| timer.get()).scale();
                    let one = s.click as f32 / s.turn as f32;
                    let clicks = ((sum.get() + by) / one).trunc();
                    sum.set(sum.get() + by - clicks * one);
                    if clicks != 0.0 {
                        all.change(ui, id, |t, now| {
                            // What it was turned past an end by doesn't have to be turned back.
                            if !t.twist(clicks as i64, now) {
                                sum.set(0.0);
                            }
                        });
                    }
                }
                GrabPhase::End | GrabPhase::Cancel => all.change(ui, id, Timer::let_go),
            }
        })
        .on_key_down(move |e| {
            let by = match e.key {
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowRight) => 1,
                Key::Named(NamedKey::ArrowDown | NamedKey::ArrowLeft) => -1,
                _ => return,
            };
            all.change(ui, id, |t, now| {
                if !t.twist(by, now) && by > 0 {
                    t.let_go(now);
                    t.twist(by, now);
                }
            });
            e.prevent_default();
            e.stop_propagation();
        })
}

/// The numbers around a big dial. They stand still, so they are upright.
fn scale(
    timer: Memo<Timer>,
    dial: Memo<Dial>,
    ink: impl Fn() -> Color + Copy + 'static,
    seen: impl Fn() -> f32 + Copy + 'static,
) -> Div {
    let scale = memo(move || timer.with(Timer::scale));
    div().absolute().inset(0.0).pointer_events_none().child(
        for_each(
            move || {
                let s = scale.get();
                (0..s.turn / s.number).map(|n| (s.turn, n * s.number)).collect()
            },
            |n: &(i64, i64)| *n,
            move |(turn, at)| {
                text(timers::Scale::of(turn).word(at))
                    .absolute()
                    .w(40.0)
                    .whitespace_nowrap()
                    .text_align(TextAlign::Center)
                    .font_weight(FontWeight(650))
                    .dyn_style(move |s| {
                        let d = dial.get();
                        let much = step(0.5, 1.0, d.big) * seen();
                        let (x, y) = d.number(at as f32 / turn as f32);
                        let s = line(s, y, 12.0).left(x - 20.0).text_color(ink());
                        s.opacity(much)
                    })
            },
        )
        .enter(|s| s.opacity(0.0_f32))
        .exit(|s| s.opacity(0.0_f32))
        .transition(Transition::ms(160).ease_out()),
    )
}

/// Start, which Pause and another one come out of.
fn buttons(
    ui: Ui,
    id: u64,
    timer: Memo<Timer>,
    size: Memo<(f32, f32)>,
    places: Memo<Places>,
    clear: impl Fn() -> f32 + Copy + 'static,
) -> Div {
    let all = ui.timers;
    let state = memo(move || timer.with(|t| t.state));
    let two = memo(move || state.get() != State::Ready);
    let new = untrack(|| all.wound.get().0 == id && timers::now() - all.wound.get().1 < 400);
    let apart = animated(if untrack(|| two.get()) && !new { crate::controls::APART } else { 0.0 });
    effect(move || drop_out(apart, two.get()));
    split_button(
        ui,
        Made::Flat,
        move || {
            let ((w, h), low) = (size.get(), places.get().low);
            // A low card has no room for them beside the mark.
            pair(w, h, low, clear() * (1.0 - low * ui.split.get().clamp(0.0, 1.0)))
        },
        apart,
        (
            move || match state.get() {
                State::Ready => ("Start", Tint::Go),
                State::Runs(_) => ("Pause", Tint::Wait),
                State::Waits(_) => ("Resume", Tint::Go),
                State::Over(_) => ("Stop", Tint::Stop),
            },
            move || all.change(ui, id, Timer::press),
        ),
        (
            move || match state.get() {
                State::Ready | State::Runs(_) => ("+1 min", Tint::Plain),
                State::Waits(_) => ("Reset", Tint::Stop),
                State::Over(_) => ("Repeat", Tint::Go),
            },
            move || {
                if matches!(untrack(|| state.get()), State::Over(_)) {
                    all.wound.set((id, timers::now()));
                }
                all.change(ui, id, Timer::press_other);
            },
        ),
    )
}

/// The colours come out of the dot and out of each other: so long after the one before, each takes this
/// long, and all together. Back they go `BACK` times as fast.
const AFTER: f32 = 40.0;
const FALLS: f32 = 200.0;
const POURS: f32 = AFTER * COLOURS.len() as f32 + FALLS;
const BACK: f32 = 1.3;
/// The dot and all the colours.
const POURED: usize = COLOURS.len() + 1;

/// The dot in a card, and where the colours end up: in a line down from it, or in a row where the card
/// is low. How far those are apart is what can be pressed of them.
fn line_of(w: f32, h: f32, low: bool) -> ([(f32, f32); POURED], f32) {
    if low {
        let apart = ((w - 108.0 - 22.0) / (COLOURS.len() - 1) as f32).min(36.0);
        let mut all = [(96.0, h * 0.5 + 15.0); POURED];
        (1..POURED).for_each(|n| all[n] = (108.0 + (n - 1) as f32 * apart, h * 0.5));
        return (all, apart);
    }
    // Down to the buttons, with room for the ring around the one that is picked.
    let room = h - UNDER - 36.0 - PICK * 0.5 - 4.0 - 22.0;
    let apart = (room / COLOURS.len() as f32).min(TOUCH);
    (std::array::from_fn(|n| (w - 22.0, 22.0 + n as f32 * apart)), apart)
}

/// Where they are `open` of the way out, and how big, 0 to 1.
fn poured(line: &[(f32, f32); POURED], open: f32) -> [(f32, f32, f32); POURED] {
    let mut all = [(line[0].0, line[0].1, 1.0); POURED];
    for n in 1..POURED {
        let t = ((open * POURS - n as f32 * AFTER) / FALLS).clamp(0.0, 1.0);
        let out = Easing::CubicBezier(0.35, 0.0, 0.2, 1.0).apply(t);
        let (x, y, _) = all[n - 1];
        all[n] = (
            x + (line[n].0 - line[n - 1].0) * out,
            y + (line[n].1 - line[n - 1].1) * out,
            step(0.0, 0.6, t),
        );
    }
    all
}

#[derive(ShaderParams, Clone, Copy, PartialEq)]
struct Pour {
    /// The middle of each drop, how big it is, and how far it reaches for the one that it came out of.
    drops: [[f32; 4]; POURED],
    inks: [[f32; 4]; POURED],
}

static POUR: Shader<Pour> = Shader::new("pour", include_str!("shaders/pick.wgsl"));

/// The dot in the colour of a timer, and those to pick another one, which pour out of it.
#[allow(clippy::too_many_arguments)]
fn colours(
    ui: Ui,
    id: u64,
    timer: Memo<Timer>,
    size: Memo<(f32, f32)>,
    places: Memo<Places>,
    (mine, open): (Animated<Color>, Animated<f32>),
    words: impl Fn(Color) -> Color + Copy + 'static,
) -> Div {
    let all = ui.timers;
    let low = memo(move || places.get().low > 0.45);
    let line = memo(move || {
        let (w, h) = size.get();
        line_of(w, h, low.get())
    });
    let at = memo(move || poured(&line.get().0, open.get()));
    let hands: [Interaction; POURED] = std::array::from_fn(|_| Interaction::new());
    let bigger = hands.map(|i| {
        follow(move || if i.hovered() { 1.0 } else { 0.0 }, Transition::ms(120).ease_out())
    });
    // The mark of a picked card takes the place of the dot in a tall one. In a low one the colours do.
    let there = move || {
        if low.get() { 1.0 - step(0.0, 0.4, open.get()) } else { 1.0 - step(0.0, 0.6, ui.split.get()) }
    };
    let drops = shader(move || {
        let (at, apart) = (at.get(), line.get().1);
        POUR.params(Pour {
            drops: std::array::from_fn(|n| {
                let (x, y, much) = at[n];
                if n == 0 {
                    return [x, y, (DOT * 0.5 + bigger[0].get() * 1.5) * there(), 0.0];
                }
                let far = (x - at[n - 1].0).hypot(y - at[n - 1].1);
                // It holds on to the one before until it is nearly there.
                let neck = 12.0 * (1.0 - step(apart * 0.7, apart * 0.98, far));
                [x, y, (PICK * 0.5 + bigger[n].get()) * much, neck]
            }),
            // On a card that is over the dot is written on its colour. The others show what they are.
            inks: std::array::from_fn(|n| flat(if n == 0 { words(mine.get()) } else { hue(ui, n - 1) })),
        })
    })
    .absolute()
    .inset(0.0)
    .pointer_events_none();
    let touch = move |n: usize| {
        press(ui, div().interaction(hands[n]))
            .absolute()
            .rounded(TOUCH * 0.5)
            .flex()
            .items_center()
            .justify_center()
            .pointer_events_auto()
            .dyn_style(move |s| {
                let ((x, y, _), apart) = (at.get()[n], line.get().1.min(TOUCH));
                let (w, h) = match (n, low.get()) {
                    (0, _) => (TOUCH, TOUCH),
                    (_, true) => (apart, TOUCH),
                    _ => (TOUCH, apart),
                };
                s.left(x - w * 0.5).top(y - h * 0.5).w(w).h(h)
            })
            .on_pointer_down(|e| e.stop_propagation())
    };
    let dot = touch(0)
        .dyn_style(move |s| if there() <= 0.0 { s.hidden() } else { s })
        .disabled(move || ui.editing.get())
        .access(move |a| {
            a.role(Role::Button)
                .label(format!("Colour: {}", COLOURS[timer.with(|t| t.colour)].0))
                .expanded(open.get() > 0.5)
        })
        .on_click(move |_| {
            let on = all.picking.get_untracked() != Some(id);
            all.picking.set(on.then_some(id));
        });
    let one = move |n: usize| {
        let picked = memo(move || timer.with(|t| t.colour) == n);
        touch(n + 1)
            .dyn_style(move |s| if at.get()[n + 1].2 <= 0.0 { s.hidden() } else { s })
            .child(div().flex_none().dyn_style(move |s| {
                let (r, much) = (PICK * 0.5 + bigger[n + 1].get(), at.get()[n + 1].2);
                let s = s.size(2.0 * r).rounded(r);
                if picked.get() {
                    s.outline(1.5_f32).outline_offset(1.0_f32).outline_color(words(ui.pal.get().ink).with_alpha(much))
                } else {
                    s
                }
            }))
            .access(move |a| {
                let name = if n == 0 { "System colour" } else { COLOURS[n].0 };
                a.role(Role::Radio).label(name).checked(picked.get())
            })
            .disabled(move || all.picking.get() != Some(id))
            .on_click(move |_| {
                all.change(ui, id, |t, _| t.colour = n);
                all.picking.set(None);
            })
    };
    (0..COLOURS.len())
        .fold(div().absolute().inset(0.0).pointer_events_none().child(drops), |all, n| all.child(one(n)))
        .child(dot)
}

/// Does something when it is pressed, and again and again while it is held.
fn hold(d: Div, f: impl Fn() + Copy + 'static) -> Div {
    let held = signal(None::<Timeout>);
    let stop = move || {
        if let Some(t) = held.update_untracked(Option::take) {
            t.cancel();
        }
    };
    fn again(held: Signal<Option<Timeout>>, wait: f32, f: impl Fn() + Copy + 'static) {
        let next = set_timeout(Duration::from_millis(wait as u64), move || {
            f();
            // Slowly at first, then faster and faster.
            again(held, (wait * 0.86).clamp(45.0, 190.0), f);
        });
        held.update_untracked(|h| *h = Some(next));
    }
    d.on_pointer_down(move |e| {
        e.stop_propagation();
        if e.button == Some(PointerButton::Primary) {
            stop();
            f();
            again(held, 380.0, f);
        }
    })
    .on_active(move |on| {
        if !on {
            stop();
        }
    })
    // From the keyboard there is no button.
    .on_click(move |e| {
        if e.button.is_none() {
            f();
        }
    })
}

/// Where the wheels are in the first card: the left edge of the first one, the width of each, where
/// the arrows start and end, and where the button is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Setting {
    left: f32,
    wide: f32,
    top: f32,
    end: f32,
    /// The top of the presets.
    chips: f32,
    button: Pair,
}

impl Setting {
    fn of(p: Place, low: f32) -> Self {
        let button = Pair::small(p.w * 0.5, p.h - UNDER - 18.0, 46.0);
        let wide = ((p.w - 24.0) / 3.0).min(74.0);
        let chips = button.y - button.tall * 0.5 - 10.0 - CHIP;
        Self {
            left: (p.w - 3.0 * wide) * 0.5,
            wide,
            top: mix(12.0, 8.0, low),
            end: chips - 4.0,
            chips,
            button,
        }
    }
    fn middle(&self) -> f32 {
        (self.top + self.end) * 0.5
    }
}

/// The first card, which a time is set in.
fn blank(ui: Ui, places: Memo<Places>) -> Div {
    let all = ui.timers;
    let place = memo(move || places.get().at(0));
    let set = memo(move || Setting::of(place.get(), places.get().low));
    let mut card = div()
        .absolute()
        // New ones come out from under it.
        .z_index(1)
        .dyn_style(move |s| {
            let p = place.get();
            s.left(p.x)
                .top(p.y)
                .w(p.w)
                .h(p.h)
                .rounded(ui.mats.get().flat.radius())
                .bg(ui.pal.get().card)
        })
        .child(div().absolute().h(BAND).rounded(INNER).dyn_style(move |s| {
            let (l, p) = (set.get(), ui.pal.get());
            s.left(l.left)
                .w(3.0 * l.wide)
                .top(l.middle() - BAND * 0.5)
                .bg(p.ground)
        }))
        .access(|a| a.role(Role::Group).label("New timer"));
    for (n, w) in all.wheels.into_iter().enumerate() {
        card = card.child(wheel(ui, n, w, set));
        for up in [true, false] {
            card = card.child(arrow(ui, n, w, up, set));
        }
    }
    for n in 0..4 {
        card = card.child(chip(ui, n, place, set));
    }
    let nothing = memo(move || all.set() == 0);
    let rest = animated(0.0);
    card.child(split_button(
        ui,
        Made::Flat,
        move || set.get().button,
        rest,
        (
            // Without a time there is nothing to start.
            move || ("Start", if nothing.get() { Tint::Plain } else { Tint::Go }),
            move || all.start(ui, untrack(|| all.set())),
        ),
        (|| ("", Tint::Plain), || ()),
    ))
}

/// One of the times that are used most, which starts at once.
fn chip(ui: Ui, n: usize, place: Memo<Place>, set: Memo<Setting>) -> Div {
    let all = ui.timers;
    let hand = Interaction::new();
    let length = move || all.presets.get()[n];
    let b = div()
        .interaction(hand)
        .absolute()
        .h(CHIP)
        .rounded(CHIP * 0.5)
        .flex()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .text_size(12.0_f32)
        .font_weight(FontWeight::SEMIBOLD)
        .child(text(move || timers::brief(length())))
        .dyn_style(move |s| {
            let (room, ink) = (place.get().w.min(360.0) - 24.0, ui.pal.get().ink);
            let w = (room - 3.0 * CHIP_GAP) / 4.0;
            let much = if hand.pressed() { 0.24 } else if hand.hovered() { 0.17 } else { 0.08 };
            s.left((place.get().w - room) * 0.5 + n as f32 * (w + CHIP_GAP))
                .w(w)
                .top(set.get().chips)
                .bg(ink.with_alpha(much))
        })
        .access(move |a| a.role(Role::Button).label(format!("Start {}", says(length()))))
        .on_click(move |_| all.start(ui, untrack(length)));
    press(ui, b)
}

fn arrow(ui: Ui, n: usize, w: Wheel, up: bool, set: Memo<Setting>) -> Div {
    let i = Interaction::new();
    let b = div()
        .interaction(i)
        .absolute()
        .w(ARROW.0)
        .h(ARROW.1)
        .rounded(ARROW.1 * 0.5)
        .flex()
        .items_center()
        .justify_center()
        .child(icon(if up { icons::KEYBOARD_ARROW_UP } else { icons::KEYBOARD_ARROW_DOWN }, 26.0))
        .dyn_style(move |s| {
            let (l, ink) = (set.get(), ui.pal.get().ink);
            let much = if i.pressed() { 0.16 } else if i.hovered() { 0.08 } else { 0.0 };
            s.left(l.left + (n as f32 + 0.5) * l.wide - ARROW.0 * 0.5)
                .top(if up { l.top } else { l.end - ARROW.1 })
                .bg(ink.with_alpha(much))
        })
        .access(move |a| {
            a.role(Role::Button).label(format!("{} {}", if up { "More" } else { "Fewer" }, w.name))
        });
    hold(press(ui, b), move || w.by(if up { 1 } else { -1 }))
}

/// How many numbers of a wheel there are at once.
const ROWS: i32 = 7;

fn wheel(ui: Ui, n: usize, w: Wheel, set: Memo<Setting>) -> Div {
    let all = ui.timers;
    let ring = signal(false);
    let near = memo(move || w.at.get().round() as i32);
    let high = move || set.get().end - set.get().top - 2.0 * ARROW.1;
    let (rest, typed, from) = (Cell::new(0.0_f32), signal(0), Cell::new(0.0_f32));
    let row = move |j: i32| {
        // The higher ones are above.
        let value = move || near.get() + ROWS / 2 - j;
        text(move || value().rem_euclid(w.count).to_string())
            .absolute()
            .left(0.0)
            .w(36.0)
            .whitespace_nowrap()
            .text_align(TextAlign::Right)
            .font_family(NUMERALS)
            .font_weight(FontWeight::BOLD)
            .dyn_style(move |s| {
                let off = w.at.get() - value() as f32;
                let (far, half) = (off.abs() * PITCH, high() * 0.5);
                let much = mix(1.0, 0.62 - 0.12 * off.abs(), step(0.3, 0.7, off.abs()));
                // They fade out towards the arrows.
                let much = much * (1.0 - step(half - PITCH * 0.75, half, far));
                let s = line(s, half + off * PITCH, 24.0).text_color(ui.pal.get().ink);
                s.opacity(much.max(0.0))
            })
    };
    let mut d = div()
        .absolute()
        .overflow_hidden()
        .cursor(CursorIcon::NsResize)
        .focusable()
        .on_focus_visible(move |v| ring.set(v))
        .dyn_style(move |s| {
            let l = set.get();
            let s = s
                .left(l.left + n as f32 * l.wide)
                .w(l.wide)
                .top(l.top + ARROW.1)
                .h(high())
                .rounded(INNER);
            if ring.get() { ringed(s, ui).outline_offset(-3.0_f32) } else { s }
        });
    for j in 0..ROWS {
        d = d.child(row(j));
    }
    d.child(
        text(w.unit)
            .absolute()
            .left(41.0)
            .whitespace_nowrap()
            .font_weight(FontWeight::MEDIUM)
            .dyn_style(move |s| line(s, high() * 0.5 + 2.0, NOTE).text_color(ui.pal.get().muted)),
    )
    .access(move |a| {
        a.role(Role::Slider).label(w.name).value(w.value() as f64, 0.0, f64::from(w.count - 1))
    })
    .on_scroll(move |e| {
        e.stop_propagation();
        let by = window_scale().to_logical(e.delta_y);
        // A notch of a mouse wheel is one, however far that would scroll.
        if e.source == ScrollSource::Wheel && by.abs() > 20.0 {
            w.by(if by > 0.0 { -1 } else { 1 });
            return;
        }
        let far = rest.get() + by / 30.0;
        rest.set(far.fract());
        if far.trunc() != 0.0 {
            w.by(-far.trunc() as i32);
        }
    })
    .on_pointer_down(|e| e.stop_propagation())
    .on_grab(move |e| match e.phase {
        GrabPhase::Start => from.set(w.at.get_untracked()),
        GrabPhase::Move => {
            let at = from.get() + e.total.y / PITCH;
            w.at.set(at);
            w.to.set_if_changed(at.round() as i32);
        }
        GrabPhase::End | GrabPhase::Cancel => {
            // It runs on a little when it is thrown.
            let on = e.velocity.y / PITCH * 0.16;
            w.go((w.at.get_untracked() + on).round() as i32);
        }
    })
    // One that is pressed comes to the middle.
    .on_click(move |e| {
        if e.button.is_some() {
            let off = window_scale().to_logical(e.local.y) - untrack(high) * 0.5;
            w.by(-(off / PITCH).round() as i32);
        }
    })
    .on_key_down(move |e| {
        match &e.key {
            Key::Named(NamedKey::ArrowUp) => w.by(1),
            Key::Named(NamedKey::ArrowDown) => w.by(-1),
            Key::Named(NamedKey::PageUp) => w.by(5),
            Key::Named(NamedKey::PageDown) => w.by(-5),
            Key::Named(NamedKey::Enter) => all.start(ui, untrack(|| all.set())),
            Key::Character(c) => {
                let Some(digit) = c.chars().next().and_then(|c| c.to_digit(10)) else {
                    return;
                };
                // Two digits in a row are one number, where there is one like that.
                let both = typed.get_untracked() * 10 + digit as i32;
                let value = if both < w.count { both } else { digit as i32 };
                typed.set(if value < 10 { value } else { 0 });
                w.set(value);
            }
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    })
    .on_focus_change(move |_| typed.set(0))
}

/// The cards, which scroll under the controls.
fn list(ui: Ui) -> Div {
    let all = ui.timers;
    let places = memo(move || Places::now(ui));
    let tall = memo(move || {
        ABOVE + places.get().all(all.list.with(Vec::len) + 1) + 24.0 + ui.floor()
    });
    let list = div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .bottom(0.0)
        .overflow_y_scroll()
        .on_scrolled(move |at| all.scrolled.set_if_changed(at.y))
        .scrollbar_color(Color::TRANSPARENT)
        .dyn_style(move |s| s.rounded(corner(ui)).w(ui.main().0))
        .child(
            div()
                .relative()
                .dyn_style(move |s| s.w(ui.main().0).h(tall.get()))
                .child(
                    for_each(
                        move || all.list.get(),
                        |t| t.id,
                        move |t| card(ui, t, places),
                    )
                    .exit(|s| s.opacity(0.0_f32).scale(0.86_f32))
                    .transition(Transition::ms(220).cubic_bezier(0.1, 0.9, 0.2, 1.0)),
                )
                .child(blank(ui, places)),
        );
    melting(list, move || Melt::of(ui, all.scrolled.get(), tall.get(), 0.0))
}

/// The section.
pub fn panel(ui: Ui) -> Div {
    ui.timers.scrolled.set(0.0);
    div()
        .absolute()
        .inset(0.0)
        .overflow_hidden()
        .dyn_style(move |s| s.rounded(corner(ui)))
        .on_pointer_down(move_window)
        .child(list(ui))
}

/// Edit, and what drops out of it, as over the cities.
pub fn edit(ui: Ui) -> Show {
    show(
        move || ui.section.get() == Section::Timer,
        move || {
            let all = ui.timers;
            // There is nothing else in the bar, so all up to the window buttons is free for them.
            let at = memo(move || {
                layout(ui.main().0, FIRST - 2.0 * (HEIGHT + GAP), ui.apart.get(), 0.0, 0.0, 1.0)
            });
            let hands: [Interaction; 3] = std::array::from_fn(|_| Interaction::new());
            let swells = hands.map(|i| swell(ui, i));
            // All that glass covers is drawn again with any change in it, so it only gets wide for what
            // drops out of Edit.
            let left = memo(move || {
                if ui.apart.get() > 0.0 { 0.0 } else { (ui.main().0 - INSET - EDIT - 30.0).max(0.0) }
            });
            let glass = water(ui, move || {
                let mut drops = Drops {
                    line: TOP + HEIGHT * 0.5,
                    inks: [ui.pal.get().dark; 6],
                    ..Drops::default()
                };
                edit_drops(ui, &at.get(), swells, 1.0, &mut drops);
                for piece in &mut drops.pieces {
                    piece[0] -= left.get();
                }
                drops.from = (left.get(), 0.0);
                drops
            })
            .absolute()
            .top(0.0)
            .right(0.0)
            .h(STRIP)
            .dyn_style(move |s| s.left(left.get()));
            let dark = follow(move || ui.pal.get().dark, Transition::ms(1));
            let edits = Edits {
                empty: memo(move || all.list.with(Vec::is_empty)),
                picked: memo(move || all.picked.with(Vec::len)),
                all_picked: memo(move || {
                    all.list.with(|l| !l.is_empty() && l.len() == all.picked.with(Vec::len))
                }),
                pick_all: |ui| {
                    let all = ui.timers;
                    let ids: Vec<u64> =
                        all.list.with_untracked(|l| l.iter().map(|t| t.id).collect());
                    let every = all.picked.with_untracked(|p| p.len() == ids.len());
                    all.picked.set(if every { Vec::new() } else { ids });
                },
                delete: |ui| {
                    let all = ui.timers;
                    all.remove(&all.picked.get_untracked());
                    if all.list.with_untracked(Vec::is_empty) {
                        ui.edit(false);
                    }
                },
            };
            div()
                .absolute()
                .inset(0.0)
                .pointer_events_none()
                .plane(CONTROLS)
                .child(glass)
                .children(edit_buttons(ui, edits, hands, [dark; 3], at, animated(0.0)))
        },
    )
}

/// The timers in the order they had before some were removed, each as it is now. New ones are first.
fn brought_back(mut before: Vec<Timer>, now: Vec<Timer>) -> Vec<Timer> {
    for t in now {
        match before.iter_mut().find(|b| b.id == t.id) {
            Some(b) => *b = t,
            None => before.insert(0, t),
        }
    }
    before
}

/// Brings back what was just deleted.
pub fn undo(ui: Ui) -> Show {
    let all = ui.timers;
    undoing(
        ui,
        move || ui.section.get() == Section::Timer && all.removed.get().is_some(),
        move || {
            let before = all.removed.get().unwrap_or_default();
            let gone = |l: &Vec<Timer>| {
                before.iter().filter(|b| !l.iter().any(|t| t.id == b.id)).count()
            };
            match all.list.with(gone) {
                1 => String::from("1 timer removed"),
                n => format!("{n} timers removed"),
            }
        },
        move || all.undo(ui),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::NARROW;

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&CARD).unwrap();
        anti_webui::wgpu::check_shader(&POUR).unwrap();
    }

    #[test]
    fn several_removed_come_back_in_their_order() {
        let all = [3, 2, 1, 4].map(|id| Timer::new(id, 600, 0)).to_vec();
        let ids = |l: &[Timer]| l.iter().map(|t| t.id).collect::<Vec<_>>();
        let mut left: Vec<Timer> = all.iter().filter(|t| t.id == 2 || t.id == 4).cloned().collect();
        left[1].length = 700;
        left.insert(0, Timer::new(5, 600, 0));
        let back = brought_back(all, left);
        assert_eq!(ids(&back), [5, 3, 2, 1, 4]);
        assert_eq!(back[4].length, 700);
    }

    #[test]
    fn a_held_card_belongs_where_it_is() {
        for room in [320, 375, 420, 600, 640, 760, 900, 1120, 1700] {
            let all = places(room as f32);
            for n in 0..8 {
                let p = all.at(n + 1);
                assert_eq!(all.place((p.x, p.y), 8), n, "{room}");
                assert_eq!(all.place((p.x, p.y - 20.0), 8), n, "{room}");
            }
            let first = all.at(0);
            assert_eq!(all.place((first.x, first.y), 8), 0);
            assert_eq!(all.place((9000.0, 9000.0), 8), 7);
        }
    }

    #[test]
    fn the_colours_stay_in_the_card_and_off_the_buttons() {
        for room in [320, 375, 420, 600, 640, 700, 760, 900, 1120, 1700] {
            let all = places(room as f32);
            let (p, low) = (all.at(1), all.low > 0.0);
            let (line, apart) = line_of(p.w, p.h, low);
            assert!(apart >= PICK, "{room} {apart}");
            // All are out at the end, and none before.
            for (a, b) in poured(&line, 1.0).iter().zip(line) {
                assert!((a.0 - b.0).abs() < 0.1 && (a.1 - b.1).abs() < 0.1 && a.2 == 1.0);
            }
            assert!(poured(&line, 0.0)[1..].iter().all(|d| d.2 == 0.0));
            let b = pair(p.w, p.h, all.low, 1.0);
            for (x, y) in &line[1..] {
                assert!(x + PICK * 0.5 + 3.0 <= p.w && y + PICK * 0.5 + 3.0 <= p.h, "{room}");
                assert!(low || y + PICK * 0.5 + 3.0 <= b.y - b.tall * 0.5, "{room} {y} {b:?}");
            }
        }
    }

    fn places(room: f32) -> Places {
        let low = if room < NARROW { 1.0 } else { 0.0 };
        Places { room, grid: Grid::tall(room), low }
    }

    #[test]
    fn cards_are_apart_and_in_the_window() {
        for room in [320, 375, 420, 600, 640, 760, 900, 1120, 1700] {
            let all = places(room as f32);
            for n in 0..9 {
                let p = all.at(n);
                assert!(p.x >= if all.low > 0.0 { 12.0 } else { 20.0 } && p.x + p.w < room as f32);
                assert!(p.y + p.h <= ABOVE + all.all(9) + 0.1, "{room} {n}");
                for m in 0..n {
                    let q = all.at(m);
                    let beside = p.x >= q.x + q.w || q.x >= p.x + p.w;
                    assert!(beside || p.y >= q.y + q.h + LOW_GAP - 0.1, "{room} {n} {m}");
                }
            }
        }
    }

    #[test]
    fn what_is_in_a_card_has_its_own_room() {
        for room in [320, 375, 420, 600, 640, 700, 760, 900, 1120, 1700] {
            let all = places(room as f32);
            let p = all.at(1);
            let (d, b) = (Dial::of(p.w, p.h, all.low), pair(p.w, p.h, all.low, 1.0));
            assert!(d.x - d.out >= 6.0 && d.y - d.out >= 6.0, "{room} {d:?}");
            assert!(b.x + 2.0 * b.half + b.gap * 0.5 <= p.w - 6.0, "{room} {b:?}");
            if all.low > 0.0 {
                // The longest time still has room to be read beside the dial.
                let room = b.x - 2.0 * b.half - b.gap * 0.5 - 12.0 - 90.0;
                assert!(number_size("0:00", room, 28.0) >= 18.0, "{room}");
            } else {
                assert!(d.y + d.out <= b.y - b.tall * 0.5 + 2.0, "{room} {d:?} {b:?}");
                assert!(d.groove.0 > d.knob && d.out - 7.0 > d.groove.1);
            }
            let s = Setting::of(all.at(0), all.low);
            assert!(s.end - s.top - 2.0 * ARROW.1 >= PITCH * 2.0, "{room} {s:?}");
        }
    }

    #[test]
    fn every_colour_can_be_read_from_and_seen() {
        let light = |c: u32| {
            let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            let [r, g, b] = hex(c);
            0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
        };
        let apart = |a: u32, b: u32| {
            let (a, b) = (light(a) + 0.05, light(b) + 0.05);
            a.max(b) / a.min(b)
        };
        let violet = ("Violet", 0x6750a4, 0xd0bcff);
        for (name, l, d) in COLOURS.into_iter().skip(1).chain([violet]) {
            assert!(apart(l, ON.0) >= 4.5 && apart(d, ON.1) >= 4.5, "words on {name}");
            assert!(apart(l, 0xe9e9ec) >= 3.0 && apart(d, 0x2a2d36) >= 3.0, "{name} on a card");
        }
    }
}
