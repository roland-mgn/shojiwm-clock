//! What is seen of an alarm or a timer that rings, whether the window is open or not: a drop falls out of
//! the bar and hangs under it in front of everything, with the sky of its hour inside, and its buttons
//! are pushed out of it. This is a program of its own, `shojiwm-clock --ring`, which the helper starts.
//! It goes by the files that the window writes and answers in them, so it is gone as soon as the alarm
//! was answered in the window.

use crate::alarm::Spot;
use crate::alarms::{self, LATE, Sound, clock};
use crate::cards::{fit, name_text};
use crate::material::hex;
use crate::shoji;
use crate::sky::{Sky, here};
use crate::sound::{self, Playing};
use crate::stopwatch::numbers;
use crate::theme;
use crate::timers::{self, State};
use crate::ui::FONT;
use crate::{store, time};
use anti_webui::core::animation::request_frame;
use anti_webui::core::geometry::RectI;
use anti_webui::prelude::*;
use anti_webui::shell::prelude::*;
use jiff::Timestamp;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

/// How big the part of the screen is that it is drawn on, and how far that goes up over the edge of the
/// bar.
const SIZE: (i32, i32) = (380, 350);
const OVER: i32 = 3;
const X: f32 = SIZE.0 as f32 * 0.5;
/// Where the drop hangs and how big it is, and the same while it is in the bar.
const REST: (f32, f32) = (156.0, 92.0);
const AWAY: (f32, f32) = (-8.0, 8.0);
/// Half as thick as the thread is.
const THREAD: f32 = 1.8;
/// The buttons: how big, how far under the middle of the drop, and how far to the side when there are two.
const BUTTON: (f32, f32) = (112.0, 44.0);
const UNDER: f32 = 116.0;
const ASIDE: f32 = 60.0;
/// They come out this long after the drop started to fall, in milliseconds, and the sound starts then.
const OUT: [i64; 2] = [430, 520];
const SOUND: u64 = 380;
/// What each sound gives the drop to swell by, in pixels a second.
const SWELL: f32 = 46.0;
/// It is quiet after this many milliseconds, and hangs there until it is answered.
const QUIET: i64 = 5 * 60_000;
/// The colour of the bar's islands, and of the second button.
const BAR: u32 = 0x0d1017;
const DARK: u32 = 0x2a2d36;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    Alarm(u64),
    Timer(u64),
}

/// Something that rings, or should have.
#[derive(Clone, Debug, PartialEq)]
struct Due {
    which: Which,
    at: i64,
    name: String,
    /// The big words.
    time: String,
    sound: Sound,
    /// How long it snoozes, where it does.
    nap: Option<i64>,
}

/// All that ring or should have by now.
fn due(now: i64) -> Vec<Due> {
    let zone = time::here();
    let alarms = alarms::load().into_iter().filter_map(|a| {
        Some(Due {
            which: Which::Alarm(a.id),
            at: a.due(now, &zone)?,
            name: a.named(),
            time: clock(a.time),
            nap: a.snooze.then_some(a.nap),
            sound: a.sound,
        })
    });
    let timers = timers::load().into_iter().filter_map(|t| match t.state {
        State::Runs(at) | State::Over(at) if at <= now => Some(Due {
            which: Which::Timer(t.id),
            at,
            name: t.named(),
            time: String::from("0:00"),
            sound: sound::TIMER,
            nap: None,
        }),
        _ => None,
    });
    alarms.chain(timers).collect()
}

/// The one to show: what is there stays while it still sounds. Then come those that still sound, the
/// first one first, and then those that don't, the last one first.
fn front(all: &[Due], there: Option<Which>, now: i64) -> Option<Due> {
    let sounds = |d: &&Due| now - d.at < QUIET;
    let there = all.iter().find(|d| Some(d.which) == there);
    (there.filter(sounds))
        .or_else(|| all.iter().filter(sounds).min_by_key(|d| d.at))
        .or(there)
        .or_else(|| all.iter().max_by_key(|d| d.at))
        .cloned()
}

/// Stops it, or has it snooze or run again.
fn answer(which: Which, other: bool) {
    match which {
        Which::Alarm(id) => {
            let mut list = alarms::load();
            if let Some(a) = list.iter_mut().find(|a| a.id == id) {
                let now = timers::now();
                if other { a.snooze(now) } else { a.stop(now) }
                alarms::save(&list);
            }
        }
        Which::Timer(id) => {
            let mut list = timers::load();
            if let Some(t) = list.iter_mut().find(|t| t.id == id) {
                t.ring();
                if other { t.press_other(timers::now()) } else { t.press(timers::now()) }
                timers::save(&list);
            }
        }
    }
}

/// How long ago that was, in words, from a minute on.
fn ago(ms: i64) -> Option<String> {
    let minutes = ms / 60_000;
    Some(match (minutes / 1440, minutes / 60, minutes) {
        (0, 0, 0) => return None,
        (0, 0, m) => format!("{m} min ago"),
        (0, h, _) => format!("{h} h ago"),
        (1, ..) => String::from("yesterday"),
        (d, ..) => format!("{d} days ago"),
    })
}

/// What moves.
#[derive(Clone, Copy, Debug)]
struct Drop {
    y: Spot,
    r: Spot,
    buttons: [Spot; 2],
    /// It has fallen, or is on its way back.
    on: bool,
    since: i64,
    last: i64,
    runs: bool,
}

impl Drop {
    fn new() -> Self {
        Self {
            y: Spot::new(AWAY.0),
            r: Spot::new(AWAY.1),
            buttons: [Spot::new(0.0); 2],
            on: false,
            since: 0,
            last: 0,
            runs: false,
        }
    }

    /// Whether it still moves.
    fn step(&mut self, now: i64) -> bool {
        let ms = (now - self.last).clamp(1, 34) as f32;
        self.last = now;
        let mut moves = self.on && now - self.since <= OUT[1];
        for (b, after) in self.buttons.iter_mut().zip(OUT) {
            b.to = if self.on && now - self.since > after { 1.0 } else { 0.0 };
            moves |= b.step_fine(ms, if self.on { 190.0 } else { 520.0 }, 0.86);
        }
        // The buttons go back first.
        let down = self.on || self.buttons.iter().any(|b| b.at > 0.12);
        (self.y.to, self.r.to) = if down { REST } else { AWAY };
        let (y, r) = if self.on { ((120.0, 0.8), (130.0, 0.86)) } else { ((210.0, 1.0), (210.0, 1.0)) };
        moves |= self.y.step(ms, y.0, y.1);
        moves |= self.r.step(ms, r.0, r.1);
        moves
    }

    /// Where a button is: it starts inside the drop and grows as it is pushed out.
    fn button(&self, n: usize, aside: f32) -> [f32; 4] {
        let v = self.buttons[n].at.max(0.0);
        let sag = if v < 1.0 { 30.0 * v * (1.0 - v) } else { 0.0 };
        [
            X + aside * v,
            self.y.at + UNDER * v + sag,
            BUTTON.0 * 0.5 * v,
            BUTTON.1 * 0.5 * (v * 1.2).min(1.0),
        ]
    }
}

#[derive(ShaderParams, Clone, Copy, PartialEq)]
struct Params {
    /// The middle of the drop, how big it is, and the faintest star in it.
    drop: [f32; 4],
    one: [f32; 4],
    two: [f32; 4],
    sky: [[f32; 4]; 6],
    bar: [f32; 3],
    dark: [f32; 3],
    pale: [f32; 3],
    thread: f32,
}

static FALL: Shader<Params> = Shader::new("fall", include_str!("shaders/fall.wgsl"));

#[derive(Clone)]
struct Fall {
    there: Signal<Option<Due>>,
    /// It was missed: it came while the computer slept, and is only shown.
    missed: Signal<bool>,
    now: Signal<i64>,
    drop: Signal<Drop>,
    playing: Rc<RefCell<Option<Playing>>>,
    /// The sound that comes next.
    beat: Rc<RefCell<Option<Timeout>>>,
}

fn moment() -> i64 {
    time::now().as_millisecond()
}

impl Fall {
    fn new() -> Self {
        Self {
            there: signal(None),
            missed: signal(false),
            now: signal(moment()),
            drop: signal(Drop::new()),
            playing: Rc::default(),
            beat: Rc::default(),
        }
    }

    /// Shows what is to be shown now, or goes.
    fn look(&self) {
        let now = moment();
        self.now.set_if_changed(now - now.rem_euclid(1000));
        if !self.drop.with_untracked(|d| d.on) && self.there.with_untracked(Option::is_some) {
            // It is on its way back, and looks again when it is there.
            return;
        }
        let there = self.there.with_untracked(|t| t.as_ref().map(|t| (t.which, t.at)));
        let next = front(&due(now), there.map(|t| t.0), now);
        match (next, there) {
            (Some(next), Some(there)) if (next.which, next.at) == there => self.there.set_if_changed(Some(next)),
            (Some(next), None) => {
                self.missed.set(now - next.at > LATE);
                self.there.set(Some(next));
                self.drop.update_untracked(|d| (d.on, d.since) = (true, timers::now()));
                self.wake();
                if !self.missed.get_untracked() {
                    self.after(SOUND);
                }
            }
            (_, Some(_)) => self.leave(),
            (None, None) => quit(),
        }
    }

    fn leave(&self) {
        self.hush();
        self.drop.update_untracked(|d| d.on = false);
        self.wake();
    }

    fn hush(&self) {
        if let Some(beat) = self.beat.take() {
            beat.cancel();
        }
        self.playing.take();
    }

    fn after(&self, ms: u64) {
        let me = self.clone();
        let next = set_timeout(Duration::from_millis(ms), move || me.sound());
        self.beat.replace(Some(next));
    }

    /// Plays its sound once more, and it swells with that.
    fn sound(&self) {
        let Some(due) = self.there.get_untracked() else {
            return;
        };
        if moment() - due.at >= QUIET {
            self.hush();
            return;
        }
        // A file is played to its end before it starts again.
        let still = matches!(due.sound, Sound::File(_))
            && self.playing.borrow_mut().as_mut().is_some_and(|p| !p.is_over());
        if !still {
            self.playing.take();
            self.playing.replace(Playing::start(&due.sound));
        }
        self.drop.update_untracked(|d| d.r.push(SWELL));
        self.wake();
        self.after(sound::EVERY);
    }

    fn wake(&self) {
        let sleeps = self.drop.update_untracked(|d| {
            let sleeps = !d.runs;
            if sleeps {
                (d.runs, d.last) = (true, timers::now());
            }
            sleeps
        });
        if sleeps {
            let me = self.clone();
            request_frame(move |_| me.frame());
        }
    }

    fn frame(&self) {
        let (moves, on) = self.drop.update(|d| {
            d.runs = d.step(timers::now());
            (d.runs, d.on)
        });
        if moves {
            let me = self.clone();
            request_frame(move |_| me.frame());
        } else if !on {
            self.there.set(None);
            self.look();
        }
    }

    fn press(&self, other: bool) {
        if let Some(due) = self.there.get_untracked() {
            answer(due.which, other);
            self.leave();
        }
    }
}

/// What is on the part of the screen under the bar.
pub fn root() -> Div {
    crate::font();
    let fall = Fall::new();
    let (there, missed, drop, now) = (fall.there, fall.missed, fall.drop, fall.now);
    let me = fall.clone();
    let changed = ui_channel(move |()| me.look());
    store::follow(move |file| {
        if file.ends_with(".json") {
            changed.send(());
        }
    });
    // Another one may come while this one hangs there.
    fn each_second(fall: Fall) {
        set_timeout(Duration::from_secs(1), move || {
            fall.look();
            each_second(fall);
        });
    }
    each_second(fall.clone());
    let me = fall.clone();
    set_timeout(Duration::ZERO, move || me.look());
    on_cleanup({
        let me = fall.clone();
        move || me.hush()
    });

    let scheme = shoji::kept();
    let two = memo(move || {
        let snoozes = |d: &Due| d.nap.is_some() || matches!(d.which, Which::Timer(_));
        !missed.get() && there.with(|t| t.as_ref().is_some_and(snoozes))
    });
    let sky = memo(move || {
        let at = there.with(|t| t.as_ref().map(|t| t.at));
        let at = at.and_then(|at| Timestamp::from_millisecond(at).ok()).unwrap_or_else(time::now);
        // Words are white, so it is that of the dark theme.
        Sky::new(at, here(), 1.0)
    });
    let paint = move || {
        let (d, sky) = (drop.get(), sky.get());
        let (rows, faintest) = sky.rows();
        let aside = if two.get() { ASIDE } else { 0.0 };
        FALL.params(Params {
            drop: [X, d.y.at, d.r.at.max(0.0), faintest],
            one: d.button(0, -aside),
            two: if two.get() { d.button(1, ASIDE) } else { [0.0; 4] },
            sky: rows,
            bar: hex(BAR),
            dark: hex(DARK),
            pale: scheme.pale,
            thread: THREAD,
        })
    };
    // What is written moves with the drop.
    let line = move |s: Style, at: f32, high: f32| {
        let d = drop.get();
        let seen = ((d.r.at - 66.0) / 22.0).clamp(0.0, 1.0);
        let s = s.absolute().left(X - 80.0).w(160.0).top(d.y.at + at).h(high).line_height(LineHeight::Px(high));
        s.text_align(TextAlign::Center).whitespace_nowrap().text_color(Color::WHITE).opacity(seen)
    };
    let of = move |f: fn(&Due) -> String| there.with(|t| t.as_ref().map(f).unwrap_or_default());
    let name = text(move || fit(&of(|d| d.name.clone()), 142.0, &name_text(15.0)))
        .style(&name_text(15.0))
        .dyn_style(move |s| line(s, -60.0, 20.0));
    let big = text(move || of(|d| d.time.clone())).style(&numbers(46.0)).dyn_style(move |s| line(s, -37.0, 54.0));
    let note = text(move || {
        let ago = there.with(|t| t.as_ref().and_then(|t| ago(now.get() - t.at)));
        match ago {
            Some(ago) if missed.get() => format!("Missed, {ago}"),
            Some(ago) => ago,
            None => String::new(),
        }
    })
    .font_family(FONT)
    .text_size(13.0_f32)
    .font_weight(FontWeight::MEDIUM)
    .dyn_style(move |s| line(s, 20.0, 18.0));

    let says = move |n: usize| match (n, there.with(|t| t.as_ref().map(|t| (t.which, t.nap)))) {
        (0, _) if missed.get() => String::from("OK"),
        (0, _) => String::from("Stop"),
        (_, Some((Which::Timer(_), _))) => String::from("Repeat"),
        (_, Some((_, Some(nap)))) => format!("Snooze {nap} min"),
        _ => String::new(),
    };
    let button = move |n: usize| {
        let hand = Interaction::new();
        let me = fall.clone();
        let over = follow(move || if hand.hovered() { 0.12_f32 } else { 0.0 }, Transition::ms(120).ease_out());
        div()
            .absolute()
            .w(BUTTON.0)
            .h(BUTTON.1)
            .rounded(BUTTON.1 * 0.5)
            .flex()
            .items_center()
            .justify_center()
            .whitespace_nowrap()
            .font_family(FONT)
            .text_size(14.0_f32)
            .font_weight(FontWeight(650))
            .cursor(CursorIcon::Pointer)
            .interaction(hand)
            .dyn_style(move |s| {
                let d = drop.get();
                let aside = if two.get() { ASIDE } else { 0.0 };
                let [x, y, ..] = d.button(n, if n == 0 { -aside } else { ASIDE });
                let seen = (d.buttons[n].at * 3.0 - 2.0).clamp(0.0, 1.0);
                let ink = if n == 0 { theme::ink(0.0) } else { Color::WHITE };
                let s = s.left(x - BUTTON.0 * 0.5).top(y - BUTTON.1 * 0.5).opacity(seen);
                let s = s.text_color(ink).bg(ink.with_alpha(over.get()));
                if seen <= 0.0 || n == 1 && !two.get() { s.hidden() } else { s }
            })
            .child(text(move || says(n)))
            .access(move |a| a.role(Role::Button).label(says(n)))
            .on_click(move |_| me.press(n == 1))
    };
    div()
        .relative()
        .size_full()
        .select_none()
        .access(move |a| a.role(Role::AlertDialog).label(of(|d| format!("{} {}", d.name, d.time))))
        .child(shader(paint).absolute().inset(0.0).pointer_events_none())
        .child(name)
        .child(big)
        .child(note)
        .child(button(0))
        .child(button(1))
}

/// Shows what rings now until it is answered.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    if due(moment()).is_empty() {
        return Ok(());
    }
    let (w, h) = (BUTTON.0 + 2.0 * ASIDE, BUTTON.1);
    let buttons = RectI::new((X - w * 0.5) as i32, (REST.0 + UNDER - h * 0.5) as i32, w as i32, h as i32);
    let layer = LayerOptions::new()
        .layer(Layer::Overlay)
        .anchor(Anchor::TOP)
        .size(SIZE.0, SIZE.1)
        .margin(Margin { top: -OVER, ..Margin::default() })
        .input_region(InputRegion::Rects(vec![buttons]));
    Shell::new().namespace("shojiwm-clock-ring").run(move || {
        open_layer(layer, root);
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&FALL).unwrap();
    }

    fn at(id: u64, at: i64) -> Due {
        let time = String::from("14:40");
        Due { which: Which::Alarm(id), at, name: "Tea".into(), time, sound: Sound::Made(0), nap: Some(9) }
    }

    #[test]
    fn one_after_the_other() {
        let now = 100 * 60_000;
        let ago = |id: u64, minutes: i64| at(id, now - minutes * 60_000);
        let first = |all: &[Due], there: Option<u64>| front(all, there.map(Which::Alarm), now).map(|d| d.which);
        assert_eq!(first(&[], Some(1)), None);
        // Two that ring together: the one that is there stays, and the other one is next.
        let both = [ago(1, 1), ago(2, 1)];
        assert_eq!(first(&both, None), Some(Which::Alarm(1)));
        assert_eq!(first(&both, Some(2)), Some(Which::Alarm(2)));
        assert_eq!(first(&both[1..], Some(1)), Some(Which::Alarm(2)));
        // One that rings goes before those that only hang there.
        let old = [ago(1, 50), ago(2, 0), ago(3, 20)];
        assert_eq!(first(&old, Some(1)), Some(Which::Alarm(2)));
        assert_eq!(first(&[ago(1, 50), ago(3, 20)], None), Some(Which::Alarm(3)));
        assert_eq!(first(&[ago(1, 50), ago(3, 20)], Some(1)), Some(Which::Alarm(1)));
    }

    #[test]
    fn falls_and_goes_back() {
        let mut d = Drop::new();
        d.on = true;
        let mut now = 0;
        let mut go = |d: &mut Drop| {
            let start = now;
            loop {
                now += 16;
                if !d.step(now) {
                    return now - start;
                }
                assert!(now - start < 5000);
            }
        };
        let took = go(&mut d);
        assert!((600..2500).contains(&took), "{took} ms");
        assert_eq!((d.y.at, d.r.at, d.buttons[1].at), (REST.0, REST.1, 1.0));
        d.on = false;
        let took = go(&mut d);
        assert!(took < 1500, "{took} ms");
        assert_eq!((d.y.at, d.r.at, d.buttons[0].at), (AWAY.0, AWAY.1, 0.0));
    }

    #[test]
    fn says_how_long_ago() {
        assert_eq!(ago(59_000), None);
        assert_eq!(ago(12 * 60_000).unwrap(), "12 min ago");
        assert_eq!(ago(125 * 60_000).unwrap(), "2 h ago");
        assert_eq!(ago(1500 * 60_000).unwrap(), "yesterday");
    }
}
