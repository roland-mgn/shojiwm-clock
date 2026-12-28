//! A toggle and a slider that are held by a drop of water: white at rest, and a clear lens over its
//! track while it is held or on its way. It gets longer with speed and shorter as it arrives.
//!
//! AntiWebUI does what a switch and a slider do. This is what they look like, and what it doesn't have:
//! dragging the toggle, pulling past an end and the wheel. The values are L38 in `notes.md`.
//!
//! Nothing here knows the window it is in, so that it can move to where the bar can use it as well.

use crate::controls::outlined;
use crate::material::{mix, step};
use crate::theme::Palette;
use crate::ui::FACES;
use anti_webui::core::animation::set_timeout;
use anti_webui::prelude::*;
use std::time::Duration;

/// How big: every length is times this.
pub const REGULAR: f32 = 1.0;
pub const COMPACT: f32 = 0.8;

/// The track of the toggle, and how thick that of the slider is.
const TOGGLE: (f32, f32) = (63.0, 28.0);
const TRACK: f32 = 6.0;
/// Half the size of the drop at rest and held.
const REST: (f32, f32) = (18.5, 12.0);
const HELD: (f32, f32) = (29.0, 19.17);
/// Around the control, for what the drop is bigger by, and its shadow.
const ROOM: f32 = 32.0;
/// How far the rim bends, and how wide it is.
const BEND: f32 = 16.0;
const RIM: f32 = 9.0;
/// How big the track of the toggle looks in the drop.
const SHRINK: f32 = 0.8;
/// The most it gets longer and shorter by.
const STRETCH: f32 = 0.38;
const BULGE: f32 = 0.18;
/// The most it is squashed by when it is pushed against an end.
const PUSH: f32 = 0.14;
/// How long it stays clear after a click, and after a key or the wheel, in milliseconds.
const CLICK: u64 = 300;
const NUDGE: u64 = 350;
/// What a notch of the wheel moves a slider without marks by.
const NOTCH: f32 = 0.05;

#[derive(ShaderParams, Clone, Copy)]
struct LensParams {
    /// The left, the right, the middle and half the thickness of the track.
    bar: [f32; 4],
    /// The colours of the track, times how solid they are.
    on: [f32; 4],
    off: [f32; 4],
    /// The colour of the marks on the part that is off, the same way.
    dots: [f32; 4],
    /// The middle and half the size of the drop.
    piece: [f32; 4],
    /// How clear it is, how big the track looks in it, how far its rim bends and how wide that is.
    look: [f32; 4],
    /// Where the filled part ends, how many marks there are, the theme, and from an end of the track to
    /// the first mark.
    more: [f32; 4],
    /// Where the box starts, and the shadow at rest and held.
    room: [f32; 4],
}

static LENS: Shader<LensParams> = Shader::new("lens", include_str!("shaders/lens.wgsl"));

/// How far the drop gives when it is pulled this far past an end.
fn give(by: f32) -> f32 {
    by.signum() * ((by.abs() + 0.25).sqrt() - 0.5)
}

/// Half the size of the drop, by how far it has swelled and how much longer it is.
fn shape(swell: f32, long: f32) -> (f32, f32) {
    let (s, much) = (swell.max(-0.15), (1.0 + long).max(0.6));
    (mix(REST.0, HELD.0, s) * much, mix(REST.1, HELD.1, s) / much)
}

/// How much longer it gets at this speed, having been this fast just before, on its way by itself. Both
/// are how far it is ahead of what follows it.
fn glides(speed: f32, before: f32) -> f32 {
    STRETCH * (speed / 36.0).tanh() - BULGE * ((before - speed).max(0.0) / 5.0).tanh()
}

/// The same in a hand, and when it is pushed this far past an end. It only answers what the hand does: a
/// small move shows next to nothing, and a hard stop or push a lot.
fn answers(speed: f32, before: f32, push: f32) -> f32 {
    let stop = (before - speed).max(0.0) / 28.0;
    STRETCH * (speed / 60.0).tanh() - BULGE * (stop * stop).tanh() - PUSH * (push / 4.0).tanh()
}

/// Whole notches of the wheel, and what is left of them. One can come as a hair less than one.
fn notches(sum: f32) -> (f32, f32) {
    let whole = (sum + sum.signum() * 0.01).trunc();
    (whole, sum - whole)
}

/// Where the drop is and how it moves. The value changes at once, and the drop comes after it.
#[derive(Clone, Copy)]
struct Bead {
    /// How far it still is from where it goes: `glide` minus `goal`. Two of them, so that a new goal
    /// takes nothing of its speed.
    glide: Animated<f32>,
    goal: Signal<f32>,
    /// It stays clear for a while, and which time that is.
    busy: Signal<bool>,
    times: Signal<u32>,
    /// It goes by itself, after a click, a key or the wheel. Otherwise it is in a hand.
    alone: Signal<bool>,
    /// The keyboard is at it. A pointer that takes hold of it ends that.
    keyed: Signal<bool>,
}

impl Bead {
    fn new() -> Self {
        Self { glide: animated(0.0), goal: signal(0.0), busy: signal(false), times: signal(0), alone: signal(false), keyed: signal(false) }
    }

    fn gap(&self) -> f32 {
        self.glide.get() - self.goal.get()
    }

    /// Has it glide in from this much further away.
    fn from(&self, by: f32) {
        self.goal.set(self.goal.get_untracked() - by);
        self.glide.spring_to(self.goal.get_untracked(), Spring::from_ratio(340.0, 1.0));
    }

    /// Clear for this many milliseconds from now on.
    fn stir(&self, ms: u64) {
        let (b, time) = (*self, self.times.get_untracked().wrapping_add(1));
        b.times.set(time);
        b.alone.set(true);
        b.busy.set(true);
        set_timeout(Duration::from_millis(ms), move || {
            if b.times.get_untracked() == time {
                b.busy.set(false);
            }
        });
    }

    /// The ring is for the keyboard only: a mouse, a touchpad or a finger never brings it up.
    fn ringed(self, d: Div, pal: Memo<Palette>) -> Div {
        d.on_focus_visible(move |v| self.keyed.set(v))
            .on_pointer_down(move |_| {
                self.keyed.set(false);
                self.alone.set(false);
            })
            .on_key_down(move |e| {
                use NamedKey::{Alt, CapsLock, Control, Shift, Super};
                if !matches!(e.key, Key::Named(Shift | Control | Alt | Super | CapsLock)) {
                    self.keyed.set(true);
                }
            })
            .dyn_style(move |s| if self.keyed.get() { outlined(s, &pal.get()) } else { s })
    }

    /// How far it has swelled and how much longer it is, when its middle is `at`, it goes no further than
    /// `ends` without being pushed, and `held` says whether something holds it.
    fn moves(
        self,
        k: f32,
        at: impl Fn() -> f32 + Copy + 'static,
        ends: impl Fn() -> (f32, f32) + 'static,
        held: impl Fn() -> bool + 'static,
    ) -> (Animated<f32>, Animated<f32>) {
        let up = memo(move || held() || self.busy.get());
        let swell = animated(0.0_f32);
        effect(move || {
            // In a hand it doesn't bounce.
            let alone = self.alone.get_untracked();
            let ratio = |own: f32| if alone { own } else { 1.0 };
            if up.get() {
                swell.spring_to(1.0, Spring::from_ratio(830.0, ratio(0.6)));
            } else if swell.get_untracked() != 0.0 {
                swell.spring_to(0.0, Spring::from_ratio(270.0, ratio(0.7)));
            }
        });
        let tail = follow(at, Spring::from_ratio(900.0, 1.0));
        let speed = move || (at() - tail.get()).abs() / k;
        let before = follow(speed, Spring::from_ratio(380.0, 1.0));
        let shaped = memo(move || {
            let (speed, before) = (speed(), before.get());
            if self.alone.get() {
                return glides(speed, before);
            }
            let (low, high) = ends();
            answers(speed, before, (at() - high).max(low - at()).max(0.0) / k)
        });
        let long = animated(0.0_f32);
        effect(move || {
            let ratio = if self.alone.get_untracked() { 0.75 } else { 1.0 };
            long.spring_to(shaped.get(), Spring::from_ratio(900.0, ratio));
        });
        (swell, long)
    }

    /// The track and the drop on it. `at` is the middle of the drop and `wide` the length of the track,
    /// `held` whether something holds it.
    fn draw(
        self,
        pal: Memo<Palette>,
        k: f32,
        kind: Kind,
        wide: Memo<f32>,
        at: impl Fn() -> f32 + Copy + 'static,
        held: impl Fn() -> bool + 'static,
    ) -> Div {
        let (swell, long) = self.moves(k, at, move || kind.ends(wide.get(), k), held);
        // ShojiWM draws the drop while it is clear: over the track, and over what is behind that.
        let own = memo(move || glass_available() && step(0.05, 0.75, swell.get()) > 0.0);
        let shaped = move || {
            let swell = swell.get();
            let (w, h) = shape(swell, long.get() * swell.clamp(0.0, 1.0));
            ([ROOM + at(), ROOM + TOGGLE.1 * k * 0.5, w * k, h * k], step(0.05, 0.75, swell))
        };
        let drop = div().absolute().inset(0.0).pointer_events_none().plane(FACES);
        let drop = drop.glass(move || {
            if !own.get() {
                return Vec::new();
            }
            let ([x, y, w, h], clear) = shaped();
            let zoom = if matches!(kind, Kind::Toggle) { SHRINK } else { 1.0 };
            let piece = GlassPiece {
                rect: [x - w, y - h, 2.0 * w, 2.0 * h],
                radius: w.min(h),
                ink: pal.get().dark,
                opacity: clear,
                view: [zoom, zoom, 0.0],
                ..GlassPiece::default()
            };
            vec![Glass::new("clear", [piece])]
        });
        let drop = drop.fill(move || {
            let (piece, clear) = shaped();
            (own.get() && clear < 1.0).then(|| crate::tabs::flat(piece, Color::WHITE.with_alpha(1.0 - clear)))
        });
        div().absolute().inset(-ROOM).pointer_events_none().child(drop).fill(move || {
            let (p, x, swell) = (pal.get(), at(), swell.get());
            // The white one at rest keeps its shape, also when its track changes under it.
            let (w, h) = shape(swell, long.get() * swell.clamp(0.0, 1.0));
            // A drop that is pressed flat bends less.
            let thin = (h / HELD.1).min(1.0);
            let (tall, faint, shadow, zoom) = match kind {
                Kind::Toggle => (TOGGLE.1, mix(0.30, 0.28, p.dark), 0.07, SHRINK),
                Kind::Slider { .. } => (TRACK, mix(0.17, 0.16, p.dark), 0.18, 1.0),
            };
            let (mut on, mut off) = (p.track.premultiplied(), p.ink.with_alpha(faint).premultiplied());
            if matches!(kind, Kind::Toggle) {
                let t = (x / k - ENDS.0) / (ENDS.1 - ENDS.0);
                on = std::array::from_fn(|i| mix(off[i], on[i], t.clamp(0.0, 1.0)));
                off = on;
            }
            LENS.params(LensParams {
                bar: [0.0, wide.get(), 0.0, tall * 0.5 * k],
                on,
                off,
                dots: p.ink.with_alpha(0.5).premultiplied(),
                // Out of the way while it isn't drawn here.
                piece: [if own.get() { -1e4 } else { x }, 0.0, w * k, h * k],
                look: [step(0.05, 0.75, swell), zoom, BEND * k * thin * thin, RIM * k * thin],
                more: [x, kind.marks() as f32, p.dark, REST.0 * k],
                room: [-ROOM, -(TOGGLE.1 * k * 0.5 + ROOM), shadow, mix(0.17, 0.22, p.dark)],
            })
        })
    }
}

#[derive(ShaderParams, Clone, Copy)]
struct DropParams {
    /// The middle and half the size of the drop.
    piece: [f32; 4],
    /// How far from the middle nothing gets thinner, half the thickness of the bar, and how thick it
    /// looks in the drop.
    bar: [f32; 3],
    /// How clear it is, the theme, how far it bends and how wide its rim is.
    look: [f32; 4],
    ground: [f32; 3],
}

static DROP: Shader<DropParams> = Shader::new("drop", include_str!("shaders/drop.wgsl"));

pub fn preload() {
    LENS.preload();
    DROP.preload();
}

/// How much bigger than the pill at rest the drop of a `Picker` is on each side.
const GROWS: f32 = 6.0;
/// How far it sticks out over the bar.
const OUT: f32 = 4.0;
/// How thick the bar looks in it, and how far from its middle the words are.
const THIN: f32 = 0.867;
const WORDS: f32 = 8.0;
/// How much wider the bar gets while it is held, and the most it leans to a side.
const WIDER: f32 = 0.03;
const LEAN: f32 = 4.0;

/// One of several in a bar, picked by a drop: a pill behind the one that is picked, which turns into
/// clear glass on its way to another one or in a hand. Everything is measured in the box of the bar.
/// The look is that of the clock of iPadOS 26, measured in `notes.md` as L42.
#[derive(Clone, Copy)]
pub struct Picker {
    bead: Bead,
    /// The one it is at or on its way to.
    shown: Signal<usize>,
    /// Where it is held, if it is dragged, and where it was taken from.
    drag: Signal<Option<f32>>,
    from: Signal<f32>,
    count: usize,
    /// Its middle, which of them that is at, also between two, and the middle and half the size of the
    /// pill there.
    at: Memo<f32>,
    n: Memo<f32>,
    pill: Memo<[f32; 4]>,
    /// The middles of the first and the last one.
    ends: Memo<(f32, f32)>,
    swell: Animated<f32>,
    long: Animated<f32>,
}

/// Which place a middle is at, also between two of them.
fn nearest(x: f32, count: usize, middle: impl Fn(f32) -> f32) -> f32 {
    for n in 1..count {
        let (a, b) = (middle(n as f32 - 1.0), middle(n as f32));
        if x < b || n == count - 1 {
            return (n as f32 - 1.0 + (x - a) / (b - a).max(0.01)).clamp(0.0, count as f32 - 1.0);
        }
    }
    0.0
}

impl Picker {
    /// `chosen` is the one that is picked, and `place` says where the pill of each is, the middle and
    /// half the size, also between two of them. `held` is whether the bar is pressed.
    pub fn new(
        count: usize,
        chosen: impl Fn() -> usize + 'static,
        place: impl Fn(f32) -> [f32; 4] + Copy + 'static,
        held: impl Fn() -> bool + 'static,
    ) -> Self {
        let bead = Bead::new();
        let shown = signal(untrack(&chosen));
        let drag = signal(None::<f32>);
        let base = move |n: usize| place(n as f32)[0];
        let at = memo(move || drag.get().unwrap_or_else(|| base(shown.get())) + bead.gap());
        // Whatever picks another one, it goes there by itself.
        effect(move || {
            let (to, was) = (chosen(), shown.get_untracked());
            if to != was {
                bead.from(untrack(|| base(was) - base(to)));
                shown.set(to);
                bead.stir(CLICK);
            }
        });
        let n = memo(move || nearest(at.get(), count, |n| place(n)[0]));
        let ends = memo(move || (base(0), base(count - 1)));
        let (swell, long) = bead.moves(1.0, move || at.get(), move || ends.get(), move || held() || drag.get().is_some());
        let pill = memo(move || {
            let [_, y, w, h] = place(n.get());
            [at.get(), y, w, h]
        });
        Self { bead, shown, drag, from: signal(0.0), count, at, n, pill, ends, swell, long }
    }

    /// How much of the pill or the drop is over the one at `n`, 0 to 1.
    pub fn over(&self, n: usize) -> f32 {
        (1.0 - (self.n.get() - n as f32).abs()).clamp(0.0, 1.0)
    }

    /// How much wider the bar is, and how far to the side it leans.
    pub fn pulls(&self) -> (f32, f32) {
        let (low, high) = self.ends.get();
        let (x, swell) = (self.at.get(), self.swell.get().clamp(0.0, 1.2));
        let past = (x - high).max(0.0) + (x - low).min(0.0);
        let side = (x - (low + high) * 0.5) / ((high - low) * 0.5).max(1.0);
        (1.0 + WIDER * swell, swell * (LEAN * 0.5 * side.clamp(-1.0, 1.0) + past).clamp(-LEAN, LEAN))
    }

    fn clear(&self) -> f32 {
        step(0.05, 0.75, self.swell.get())
    }

    /// What is behind the names, and the drop over them, for a bar that is `tall`. `room` is how far
    /// around the bar the drop may go.
    pub fn drawn(self, pal: Memo<Palette>, tall: f32, light: impl Fn() -> f32 + Copy + 'static, room: f32) -> (Div, Div) {
        let size = move || {
            let [x, y, w, h] = self.pill.get();
            let swell = self.swell.get().max(-0.15);
            let long = self.long.get() * swell.clamp(0.0, 1.0);
            let (w, h) = (w + GROWS * swell + HELD.0 * long, mix(h, tall * 0.5 + OUT, swell) / (1.0 + 0.6 * long));
            [x + self.pulls().1, y, w, h]
        };
        let pill = div().absolute().inset(0.0).pointer_events_none().fill(move || {
            let at = size();
            let much = (1.0 - self.clear()) * mix(0.10, 0.69, light());
            crate::tabs::flat(at, Color::BLACK.with_alpha(much))
        });
        let drop = div().absolute().inset(-room).pointer_events_none().dyn_style(move |s| {
            // Reading the window costs a little, and at rest there is nothing to see of it.
            if self.clear() <= 0.0 { s.hidden() } else { s }
        });
        let drop = drop.glass(move || {
            if !glass_available() || self.clear() <= 0.0 {
                return Vec::new();
            }
            let [x, y, w, h] = size();
            let piece = GlassPiece {
                rect: [x + room - w, y + room - h, 2.0 * w, 2.0 * h],
                radius: h,
                ink: light(),
                opacity: self.clear(),
                view: [1.0, THIN, WORDS],
                ..GlassPiece::default()
            };
            vec![Glass::new("clear", [piece])]
        });
        let drop = drop.fill(move || {
            if glass_available() {
                return None;
            }
            let ([x, y, w, h], ground) = (size(), pal.get().ground);
            let paint = DROP.params(DropParams {
                piece: [x + room, y + room, w, h],
                bar: [WORDS, tall * 0.5, THIN],
                look: [self.clear(), light(), 6.0, 10.0],
                ground: [ground.r, ground.g, ground.b],
            })
            .inputs([Image::backdrop()])
            .reach(12.0);
            Some(paint)
        });
        (pill, drop)
    }

    /// Has it dragged across the bar `d`, and what it is let go over picked.
    pub fn grabbed(self, d: Div, pick: impl Fn(usize) + 'static) -> Div {
        d.on_grab(move |e| match e.phase {
            GrabPhase::Start => {
                self.bead.alone.set(false);
                let (x, [_, _, w, _]) = (untrack(|| self.at.get()), untrack(|| self.pill.get()));
                let hand = e.local.x / untrack(window_scale).as_f64() as f32 - e.total.x;
                // Held anywhere else, it comes there.
                let to = if (hand - x).abs() <= w + GROWS { x } else { hand };
                self.from.set(to);
                self.drag.set(Some(to));
                self.bead.from(x - untrack(|| self.at.get()));
            }
            GrabPhase::Move => {
                let x = self.from.get_untracked() + e.total.x;
                let (low, high) = untrack(|| self.ends.get());
                let c = x.clamp(low, high);
                self.drag.set(Some(c + give(x - c)));
            }
            GrabPhase::End | GrabPhase::Cancel => {
                let x = untrack(|| self.at.get());
                let n = match e.phase {
                    GrabPhase::End => untrack(|| self.n.get()).round() as usize,
                    _ => self.shown.get_untracked(),
                };
                self.shown.set(n.min(self.count - 1));
                self.drag.set(None);
                self.bead.from(x - untrack(|| self.at.get()));
                pick(n);
            }
        })
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Toggle,
    Slider { marks: u32 },
}

impl Kind {
    /// How far the middle of the drop goes without being pushed.
    fn ends(self, wide: f32, k: f32) -> (f32, f32) {
        match self {
            Kind::Toggle => (ENDS.0 * k, ENDS.1 * k),
            Kind::Slider { .. } => (REST.0 * k, (wide - REST.0 * k).max(REST.0 * k)),
        }
    }
    fn marks(self) -> u32 {
        match self {
            Kind::Toggle => 0,
            Kind::Slider { marks } => marks,
        }
    }
}

/// The middle of the drop of a toggle that is off, and of one that is on.
const ENDS: (f32, f32) = (20.5, 42.5);

/// Something to turn on and off, `k` times as big as `REGULAR`.
pub fn toggle(pal: Memo<Palette>, k: f32, on: impl Into<Binding<bool>>) -> Div {
    let on = on.into();
    let bead = Bead::new();
    let (low, high) = (ENDS.0 * k, ENDS.1 * k);
    let base = move |on: bool| if on { high } else { low };
    // Where it is held, if it is dragged, and where it was taken from.
    let drag = signal(None::<f32>);
    let from = signal(0.0_f32);
    let at = move || drag.get().unwrap_or_else(|| base(on.get()) + bead.gap());
    let clicked = Binding::new(
        move || on.get(),
        move |v| {
            bead.from(base(!v) - base(v));
            bead.stir(CLICK);
            on.set(v);
        },
    );
    switch_with(clicked, move |s| {
        let d = div()
            .relative()
            .flex_none()
            .w(TOGGLE.0 * k)
            .h(TOGGLE.1 * k)
            .rounded(TOGGLE.1 * k * 0.5)
            .cursor(CursorIcon::Pointer)
            .child(bead.draw(pal, k, Kind::Toggle, memo(move || TOGGLE.0 * k), at, move || {
                s.pressed() || drag.get().is_some()
            }))
            // Less than 4 pixels is a click. The setting changes when it is let go, by the side it is on.
            .on_grab(move |e| match e.phase {
                GrabPhase::Start => {
                    bead.alone.set(false);
                    let x = untrack(at);
                    from.set(x - e.total.x);
                    drag.set(Some(x));
                }
                GrabPhase::Move => {
                    let x = from.get_untracked() + e.total.x;
                    let c = x.clamp(low, high);
                    drag.set(Some(c + give((x - c) / k) * k));
                }
                GrabPhase::End | GrabPhase::Cancel => {
                    let x = untrack(at);
                    if e.phase == GrabPhase::End {
                        let v = x > (low + high) * 0.5;
                        if v != on.get_untracked() {
                            on.set(v);
                        }
                    }
                    drag.set(None);
                    bead.from(x - untrack(at));
                }
            });
        bead.ringed(d, pal)
    })
}

/// A slider from 0 to 1 that is as wide as its place, `k` times as big as `REGULAR`. With 2 `marks` or
/// more it only stops at those.
pub fn slider(pal: Memo<Palette>, k: f32, value: impl Into<Binding<f32>>, marks: u32) -> Div {
    let value = value.into();
    let bead = Bead::new();
    let wide = signal(0.0_f32);
    let inset = REST.0 * k;
    let base = move |v: f32| inset + v.clamp(0.0, 1.0) * (wide.get() - 2.0 * inset).max(0.0);
    // How far past an end it is held, and whether it is right under the pointer, not on its way there.
    let (pull, under) = (signal(0.0_f32), signal(false));
    let at = move || base(value.get()) + bead.gap() + pull.get();
    let one = if marks > 1 { 1.0 / (marks - 1) as f32 } else { NOTCH };
    let put = Binding::new(
        move || value.get(),
        move |v: f32| {
            if !under.get_untracked() || marks > 1 {
                bead.from(untrack(|| base(value.get()) - base(v)));
                bead.stir(NUDGE);
            }
            value.set(v);
        },
    );
    let options = SliderOptions::new().inset(inset);
    let options = if marks > 1 { options.step(one) } else { options };
    let wheel = signal(0.0_f32);
    slider_with(put, 0.0, 1.0, options, move |s| {
        let d = div()
            .relative()
            .h(TOGGLE.1 * k)
            .rounded(TOGGLE.1 * k * 0.5)
            .cursor(CursorIcon::Pointer)
            .on_resized(move |w, _| wide.set(w))
            .child(bead.draw(pal, k, Kind::Slider { marks }, memo(move || wide.get()), at, move || s.dragging()))
            // This comes before the slider sets the value.
            .on_grab(move |e| {
                under.set(e.phase == GrabPhase::Move);
                if e.phase == GrabPhase::Move {
                    bead.alone.set(false);
                    let x = e.local.x / untrack(window_scale).as_f64() as f32;
                    let c = x.clamp(inset, (wide.get_untracked() - inset).max(inset));
                    pull.set(give((x - c) / k) * k);
                } else {
                    // Held for longer than a press of the track takes, it is let go by a hand.
                    if e.phase != GrabPhase::Start && !bead.busy.get_untracked() {
                        bead.alone.set(false);
                    }
                    bead.from(pull.get_untracked());
                    pull.set(0.0);
                }
            })
            .on_scroll(move |e| {
                e.stop_propagation();
                let notch = settings().scroll.wheel_step * untrack(window_scale).as_f64() as f32;
                let (whole, rest) = match (marks > 1, wheel.get_untracked() - e.delta_y / notch) {
                    (true, sum) => notches(sum),
                    (false, sum) => (sum, 0.0),
                };
                wheel.set(rest);
                let now = value.get_untracked();
                let next = (now + whole * one).clamp(0.0, 1.0);
                if next != now {
                    put.set(next);
                }
            });
        bead.ringed(d, pal)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&LENS).unwrap();
        anti_webui::wgpu::check_shader(&DROP).unwrap();
    }

    #[test]
    fn a_place_between_two_is_between_their_numbers() {
        // As wide as the names at the top.
        let middle = |n: f32| [49.0, 124.0, 199.0, 274.0][n as usize];
        for (x, n) in [(-20.0, 0.0), (49.0, 0.0), (86.5, 0.5), (124.0, 1.0), (236.5, 2.5), (274.0, 3.0), (400.0, 3.0)] {
            assert!((nearest(x, 4, middle) - n).abs() < 0.01, "{x}");
        }
    }

    use anti_webui::core::Ui;
    use anti_webui::core::event::{Modifiers, PointerButton, ScrollPhase, ScrollSource, WindowEvent};
    use anti_webui::core::geometry::{PointF, Scale, SizeI};
    use std::time::Instant;

    /// A control at the top left of a window, 300 wide, and a hand to try it with.
    struct Hand(Ui);

    impl Hand {
        fn new(control: impl Fn(Memo<Palette>) -> Div + 'static) -> Self {
            let mut ui = Ui::new(move || {
                let pal = memo(|| Palette::new(&Default::default(), &Default::default(), 1.0));
                div().w(300.0).flex().flex_col().child(control(pal))
            });
            ui.handle_event(WindowEvent::Resized { size: SizeI::new(450, 150), scale: Scale::from_f64(1.5) });
            ui.handle_event(WindowEvent::Focused(true));
            let mut hand = Hand(ui);
            hand.wait(20);
            hand
        }
        fn wait(&mut self, ms: u64) {
            let end = Instant::now() + Duration::from_millis(ms);
            while Instant::now() < end {
                let now = Instant::now();
                self.0.tick(now);
                self.0.animate(now);
                self.0.update();
                self.0.paint(now);
                std::thread::sleep(Duration::from_millis(4));
            }
        }
        fn to(&mut self, x: f32) {
            let position = PointF::new(x * 1.5, 15.0);
            self.0.handle_event(WindowEvent::PointerMoved { position, modifiers: Modifiers::default() });
            self.0.update();
        }
        fn press(&mut self, x: f32, pressed: bool) {
            self.to(x);
            self.0.handle_event(WindowEvent::PointerButton {
                position: PointF::new(x * 1.5, 15.0),
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::default(),
                time: 0,
            });
            self.0.update();
        }
        fn drag(&mut self, from: f32, to: f32) {
            self.press(from, true);
            for n in 1..=10 {
                self.to(from + (to - from) * n as f32 / 10.0);
            }
            self.press(to, false);
        }
        fn scroll(&mut self, x: f32, by: f32) {
            self.0.handle_event(WindowEvent::Scroll {
                position: PointF::new(x * 1.5, 15.0),
                delta_x: 0.0,
                delta_y: by,
                modifiers: Modifiers::default(),
                source: ScrollSource::Wheel,
                phase: ScrollPhase::Single,
                time: 0,
            });
            self.0.update();
        }
    }

    #[test]
    fn a_toggle_turns_on_a_click_and_by_the_side_it_is_let_go_on() {
        let on = std::rc::Rc::new(std::cell::Cell::new(false));
        let told = on.clone();
        let mut hand = Hand::new(move |pal| {
            let on = signal(false);
            let told = told.clone();
            effect(move || told.set(on.get()));
            toggle(pal, REGULAR, on)
        });
        hand.press(20.0, true);
        hand.press(20.0, false);
        assert!(on.get(), "a click");
        // It can be caught on its way over, and is where it is seen then.
        hand.wait(700);
        hand.drag(42.0, 36.0);
        assert!(on.get(), "short of the middle");
        hand.press(42.0, true);
        hand.to(25.0);
        hand.to(5.0);
        assert!(on.get(), "not before it is let go");
        hand.press(5.0, false);
        assert!(!on.get(), "past the middle");
        hand.drag(20.0, 200.0);
        assert!(on.get(), "far past the end");
    }

    #[test]
    fn a_slider_goes_where_it_is_pressed_pulled_and_scrolled_to() {
        for (marks, middle) in [(0, 0.5), (5, 0.5)] {
            let value = std::rc::Rc::new(std::cell::Cell::new(0.0_f32));
            let told = value.clone();
            let mut hand = Hand::new(move |pal| {
                let value = signal(0.0_f32);
                let told = told.clone();
                effect(move || told.set(value.get()));
                slider(pal, REGULAR, value, marks)
            });
            let is = |v: f32, why: &str| assert!((value.get() - v).abs() < 0.01, "{marks} {why}: {}", value.get());
            hand.press(150.0, true);
            is(middle, "pressed");
            hand.to(400.0);
            is(1.0, "past the end");
            hand.press(400.0, false);
            is(1.0, "let go");
            hand.scroll(150.0, 1.0);
            is(if marks > 1 { 0.75 } else { 0.95 }, "a notch down");
            hand.scroll(150.0, -1.0);
            hand.scroll(150.0, -1.0);
            is(1.0, "two notches up");
        }
    }

    #[test]
    fn the_drop_keeps_its_size_while_it_changes_shape() {
        for swell in [0.0, 0.5, 1.0] {
            let (w, h) = shape(swell, 0.0);
            for long in [-BULGE, 0.1, STRETCH] {
                let (a, b) = shape(swell, long);
                assert!((a * b - w * h).abs() < 0.01 * w * h, "{swell} {long}");
            }
        }
        assert_eq!(shape(0.0, 0.0), REST);
        assert_eq!(shape(1.0, 0.0), HELD);
    }

    #[test]
    fn it_gets_longer_with_speed_and_shorter_as_it_arrives() {
        assert_eq!(glides(0.0, 0.0), 0.0);
        assert!(glides(40.0, 40.0) > 0.25);
        assert!(glides(0.0, 10.0) < -0.15);
        assert!(glides(1000.0, 0.0) <= STRETCH && glides(0.0, 1000.0) >= -BULGE);
    }

    #[test]
    fn in_a_hand_it_answers_as_hard_as_it_is_moved() {
        assert_eq!(answers(0.0, 0.0, 0.0), 0.0);
        // Stopped after a small move, and after a flick.
        assert!(answers(0.0, 6.0, 0.0).abs() < 0.01);
        assert!(answers(0.0, 50.0, 0.0) < -0.15);
        // The harder the push, the flatter.
        assert!(answers(0.0, 0.0, 4.0) < answers(0.0, 0.0, 1.0));
        assert!(answers(0.0, 1000.0, 1000.0) >= -BULGE - PUSH);
    }

    #[test]
    fn it_gives_less_and_less_past_an_end() {
        assert_eq!(give(0.0), 0.0);
        assert!((give(16.0) - 3.53).abs() < 0.01);
        let mut last = (0.0, 1.01);
        for n in 1..400 {
            let x = give(n as f32 * 0.5);
            let by = (x - last.0) / 0.5;
            assert!(by > 0.0 && by < last.1, "{n}: {by}");
            assert_eq!(give(n as f32 * -0.5), -x);
            last = (x, by);
        }
    }

    #[test]
    fn a_notch_that_comes_a_hair_short_is_one() {
        assert_eq!(notches(0.9999).0, 1.0);
        assert_eq!(notches(-0.9999).0, -1.0);
        assert_eq!(notches(0.4), (0.0, 0.4));
    }
}
