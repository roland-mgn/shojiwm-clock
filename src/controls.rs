//! What the buttons are made of.

use crate::material::{Flow, mix, step};
use crate::theme::{self, Palette};
use crate::ui::Ui;
use anti_webui::core::animation::set_timeout;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::Symbol;
use std::cell::RefCell;
use std::collections::HashSet;
use std::time::Duration;

/// An icon in the colour of the text around it.
pub fn icon(symbol: &'static Symbol, size: f32) -> Div {
    thread_local! {
        static KNOWN: RefCell<HashSet<&'static str>> = RefCell::default();
    }
    if KNOWN.with(|k| k.borrow_mut().insert(symbol.family)) {
        register_font_as(symbol.font, symbol.family).expect("the icons are fonts");
    }
    div()
        .size(size)
        .flex_none()
        .font_family(symbol.family)
        .text_size(size)
        .line_height(LineHeight::Relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .text_align(TextAlign::Center)
        .child(symbol.ch.to_string())
}

/// Something to press: reachable from the keyboard, with a ring when it was reached that way.
pub fn press(ui: Ui, d: Div) -> Div {
    let ring = signal(false);
    d.focusable()
        .cursor(CursorIcon::Pointer)
        .on_focus_visible(move |v| ring.set(v))
        .dyn_style(move |s| {
            if ring.get() {
                ringed(s, ui)
            } else {
                s
            }
        })
}

/// The ring around what the keyboard is at.
pub fn ringed(s: Style, ui: Ui) -> Style {
    outlined(s, &ui.pal.get())
}

pub fn outlined(s: Style, p: &Palette) -> Style {
    s.outline(3.0_f32)
        .outline_offset(1.0_f32)
        .outline_color(p.accent.with_alpha(0.75))
}

pub const PIECES: usize = 6;

#[derive(ShaderParams, Clone, Copy)]
struct WaterParams {
    /// The middle and half the size of each piece. One without a height isn't there.
    pieces: [[f32; 4]; PIECES],
    /// Whether what is written on each is light, how far it reaches for those before it, its
    /// corners where they aren't those of the material, and how milky it is.
    inks: [[f32; 4]; PIECES],
    /// The colour of each, times how much of it there is, and that.
    tints: [[f32; 4]; PIECES],
    lens: [f32; 4],
    look: [f32; 4],
    shape: [f32; 4],
    deep: [f32; 3],
    pale: [f32; 3],
    /// What milky glass is filled with, and how solid that is.
    sheet: [f32; 4],
    ground: [f32; 3],
}

/// How much of what is behind it milky glass covers.
const SOLID: f32 = 0.88;

/// Clear glass. The light around it, which says how much it is filled in, comes from a small blur, as
/// every blur has all that it reads drawn again when something moves there.
static CLEAR: Shader<WaterParams> = Shader::new(
    "clear water",
    concat!(
        include_str!("shaders/water.wgsl"),
        "fn sharp(at: vec2<f32>) -> vec3<f32> { return filled(read0(at)); }
        fn soft(at: vec2<f32>) -> vec3<f32> { return filled(read1(at)); }
        fn paint(f: Frag) -> vec4<f32> { return glass(f); }"
    ),
);
/// The same where some of it is milky, or frosted enough to see.
static WATER: Shader<WaterParams> = Shader::new(
    "water",
    concat!(
        include_str!("shaders/water.wgsl"),
        "fn sharp(at: vec2<f32>) -> vec3<f32> {
            return mix(filled(read0(at)), filled(read1(at)), clamp(params.look.y / 0.05, 0.0, 1.0));
        }
        fn soft(at: vec2<f32>) -> vec3<f32> { return filled(read2(at)); }
        fn paint(f: Frag) -> vec4<f32> { return glass(f); }"
    ),
);
/// The blur of clear glass, and the least of frost that can be seen.
const LIGHT: f32 = 4.0;
const FROST: f32 = 1.0;

#[derive(ShaderParams, Clone, Copy)]
struct PairParams {
    /// The middle and half the size of each, and how far they reach for each other.
    first: [f32; 4],
    second: [f32; 4],
    own: Color,
    other: Color,
    reach: f32,
}

static PAIR: Shader<PairParams> = Shader::new("pair", include_str!("shaders/pair.wgsl"));

pub fn preload() {
    PAIR.preload();
    CLEAR.preload();
    WATER.preload();
}

/// Pieces of water glass.
#[derive(Clone, Copy, Default)]
pub struct Drops {
    /// The middle and half the size of each.
    pub pieces: [[f32; 4]; PIECES],
    /// Whether what is written on each is light, and so the glass dark.
    pub inks: [f32; PIECES],
    /// How far each reaches for the ones before it, of which the first two are no part. At rest
    /// none does and all are crisp.
    pub reach: [f32; PIECES],
    /// The corners of those that don't have the ones of the material.
    pub corner: [f32; PIECES],
    /// How far each has turned from clear glass into a sheet to read from, 0 to 1.
    pub milk: [f32; PIECES],
    /// What each is coloured with, times how much of that, and how much of it.
    pub tint: [[f32; 4]; PIECES],
    /// How much each is pressed, 0 to 1.
    pub press: [f32; PIECES],
    /// Where the box that they are in is in the window.
    pub from: (f32, f32),
    /// The line that the pieces that reach for each other have in common: the height of their
    /// middle.
    pub line: f32,
}

impl Drops {
    pub fn one(piece: [f32; 4], ink: f32) -> Self {
        let mut d = Self::default();
        d.pieces[0] = piece;
        d.inks[0] = ink;
        d
    }
}

impl Drops {
    /// The same as glass that ShojiWM draws. One that turns milky has the frosted glass come in over it.
    fn glass(&self, ui: Ui) -> Vec<Glass> {
        let m = ui.mats.get().water;
        let there = |n: &usize| self.pieces[*n][3] > 0.5;
        let piece = |n: usize| {
            let [x, y, w, h] = self.pieces[n];
            let own = if self.corner[n] > 0.0 { self.corner[n] } else { m.radius() };
            let [r, g, b, a] = self.tint[n];
            let press = self.press[n];
            // Only one that is pressed has to know where.
            let (tx, ty) = if press.abs() > 0.001 { ui.touch.get() } else { (0.0, 0.0) };
            GlassPiece {
                rect: [x - w, y - h, 2.0 * w, 2.0 * h],
                radius: own.min(w).min(h),
                ink: self.inks[n],
                tint: if a > 0.0 { [r / a, g / a, b / a, a] } else { [0.0; 4] },
                reach: self.reach[n],
                in_line: true,
                press: [tx - self.from.0, ty - self.from.1, press],
                ..GlassPiece::default()
            }
        };
        let look = if self.tint.iter().any(|t| t[3] > 0.0) { "tinted" } else { "regular" };
        let clear: Vec<GlassPiece> = (0..PIECES).filter(there).filter(|n| self.milk[*n] < 1.0).map(piece).collect();
        let milky: Vec<GlassPiece> = (0..PIECES)
            .filter(there)
            .filter(|n| self.milk[*n] > 0.0)
            .map(|n| GlassPiece { opacity: self.milk[n].min(1.0), ..piece(n) })
            .collect();
        [(look, clear), ("frosted", milky)]
            .into_iter()
            .filter(|(_, pieces)| !pieces.is_empty())
            .map(|(look, pieces)| Glass::new(look, pieces))
            .collect()
    }
}

/// Water glass over whatever is below it. ShojiWM draws it where it can, under the plane that this is
/// on, and otherwise the clock does, over what the window has drawn before it.
pub fn water(ui: Ui, f: impl Fn() -> Drops + 'static) -> Div {
    let drops = std::rc::Rc::new(f);
    let own = drops.clone();
    let glass = move || if glass_available() { drops().glass(ui) } else { Vec::new() };
    div().pointer_events_none().glass(glass).fill(move || {
        if glass_available() {
            return None;
        }
        let f = &own;
        let m = ui.mats.get().water;
        let p = ui.pal.get();
        let drops = f();
        let mut inks = [[0.0; 4]; PIECES];
        for (n, i) in inks.iter_mut().enumerate() {
            *i = [drops.inks[n], drops.reach[n], drops.corner[n], drops.milk[n]];
        }
        let (sheet, ground) = (p.card, p.ground);
        let back = Image::backdrop();
        let params = WaterParams {
                pieces: drops.pieces,
                inks,
                tints: drops.tint,
                lens: [m.bend(), m.rim(), m.split(), m.softness_px()],
                look: [
                    m.highlight / 100.0,
                    m.frost / 100.0,
                    m.hint(),
                    m.border / 100.0,
                ],
                shape: [m.radius(), drops.line, 0.0, 0.0],
                deep: p.deep,
                pale: p.pale,
                sheet: [sheet.r, sheet.g, sheet.b, SOLID],
                ground: [ground.r, ground.g, ground.b],
        };
        let clear = m.sigma() < FROST && drops.milk.iter().all(|m| *m <= 0.0);
        let paint = if clear {
            CLEAR.params(params).inputs([back.clone(), back.blur(LIGHT)])
        } else {
            let little = back.clone().blur(m.sigma().max(0.3));
            WATER.params(params).inputs([back.clone(), little, back.blur(14.0)])
        };
        Some(paint.reach(m.bend() * 60.0 + m.split() + 2.0))
    })
}

/// How a piece of water glass answers the pointer.
#[derive(Clone, Copy)]
pub struct Feel {
    by: Animated<f32>,
    press: Animated<f32>,
}

impl Feel {
    /// How much bigger it is on each side.
    pub fn get(&self) -> f32 {
        self.by.get()
    }
    /// How much it is pressed, for `Drops::press`. It wobbles on the way back.
    pub fn press(&self) -> f32 {
        self.press.get()
    }
}

/// It swells a little under the pointer, gives when it is pressed and springs back. The less flow, the
/// less of that. Glass of ShojiWM also swells and lights up where it is pressed.
pub fn swell(ui: Ui, i: Interaction) -> Feel {
    let spring = ui.home();
    let press = animated(0.0_f32);
    effect(move || {
        let on = i.pressed();
        let (to, way) = if on { (1.0, Spring::from_ratio(900.0, 0.8)) } else { (0.0, Spring::from_ratio(320.0, 0.42)) };
        if on || press.get_untracked() != 0.0 {
            press.spring_to(to, way);
        }
    });
    let by = follow(
        move || {
            let loose = Flow::of(ui.mats.get().water.flow).loose();
            match (i.pressed(), i.hovered()) {
                (true, _) => -0.5 - 2.0 * loose,
                (_, true) => 1.5 * loose,
                _ => 0.0,
            }
        },
        spring,
    );
    Feel { by, press }
}

/// The colour of a button's glass, by what the button does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tint {
    Plain,
    /// It starts something, or goes on with it.
    Go,
    /// It has something wait.
    Wait,
    /// It stops something, or throws it away.
    Stop,
}

/// Those that are not plain: the glass and the words on it, in the light theme and in the dark one.
/// The dark glass is Apple's system green, orange and red at 20% on black, and the light one the same on
/// white.
const TINTS: [(Tint, [u32; 2], [u32; 2]); 3] = [
    (Tint::Go, [0xd6f4de, 0x092911], [0x0b7337, 0x30d158]),
    (Tint::Wait, [0xffe8d4, 0x331d0a], [0xa34400, 0xff9230]),
    (Tint::Stop, [0xffd7d8, 0x330d0e], [0xc80014, 0xff4245]),
];

/// How solid the coloured glass is.
const FULL: f32 = 0.92;

/// What the buttons of `split_button` are made of.
#[derive(Clone, Copy, PartialEq)]
pub enum Made {
    Glass,
    Flat,
}

/// The colour of the glass as `what` changes, for `Drops::tint`, and of the words on it. One clears
/// before the next one comes in, as green and red are brown together.
fn tinted(ui: Ui, what: impl Fn() -> Tint + Copy + 'static) -> impl Fn() -> ([f32; 4], Color) + Copy {
    let parts = TINTS.map(|(t, ..)| {
        follow(move || if what() == t { 1.0_f32 } else { 0.0 }, Transition::ms(260).ease_in_out())
    });
    move || {
        let dark = ui.pal.get().dark;
        let two = |c: [u32; 2]| rgb(c[0]).mix(rgb(c[1]), dark);
        let (mut sum, mut words) = ([0.0; 4], theme::ink(dark));
        for (part, (_, glass, word)) in parts.iter().zip(TINTS) {
            let much = part.get().clamp(0.0, 1.0).powi(3);
            let c = two(glass).with_alpha(FULL * much).premultiplied();
            sum = std::array::from_fn(|i| sum[i] + c[i]);
            words = words.mix(two(word), much);
        }
        (sum, words)
    }
}

/// Between the big buttons.
pub const APART_GAP: f32 = 12.0;

/// Where the buttons of `split_button` are and how big.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    /// The middle of both when they are apart, and half the width of each.
    pub x: f32,
    pub y: f32,
    pub half: f32,
    /// Half the width of the one that both are in at rest, and how far to the right of the middle
    /// that is.
    pub one: f32,
    pub aside: f32,
    pub tall: f32,
    pub gap: f32,
    /// The size of the drop that the second one comes out as.
    pub seed: f32,
    /// The size of the words.
    pub text: f32,
    /// How far they are there at all, 0 to 1.
    pub there: f32,
}

impl Pair {
    /// The big ones under a dial.
    pub fn big(x: f32, y: f32, half: f32) -> Self {
        Self {
            x,
            y,
            half,
            one: 74.0,
            aside: 0.0,
            tall: 48.0,
            gap: APART_GAP,
            seed: 32.0,
            text: 17.0,
            there: 1.0,
        }
    }
    /// Those in a card, as high as the controls at the top.
    pub fn small(x: f32, y: f32, half: f32) -> Self {
        Self {
            one: half,
            tall: 36.0,
            gap: 8.0,
            seed: 26.0,
            text: 13.0,
            ..Self::big(x, y, half)
        }
    }
}

/// The second one comes out as a drop, opens from this time on, and is all there at `APART`, in
/// milliseconds: as Delete does out of Edit.
const OUT: f32 = 300.0;
const OPENS: f32 = 170.0;
pub const APART: f32 = OPENS + 320.0;
/// How long all of that takes when it is played, as it is quicker than it was drawn up.
const TAKES: f32 = 240.0;
/// How much faster it goes back.
const BACK: f32 = 1.3;
/// Room for the shadow around the glass.
const ROOM: f32 = 30.0;

/// Has the second button drop out of the first, or go back into it. `apart` is what `split_button`
/// shows.
pub fn drop_out(apart: Animated<f32>, on: bool) {
    let to = if on { APART } else { 0.0 };
    let way = (to - apart.get_untracked()).abs() / APART * TAKES / if on { 1.0 } else { BACK };
    apart.to(to, Transition::ms(way as u64).linear());
}

/// Where the two are around their middle, `t` milliseconds after they started to part: how far to the
/// side and half the size of each, and how far they reach for each other.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Split {
    first: (f32, f32),
    second: (f32, f32, f32),
    neck: f32,
    /// How far the second one has opened.
    open: f32,
}

/// Half the width of the box that their glass is in.
fn wide(p: &Pair) -> f32 {
    ((2.0 * p.half + p.gap * 0.5).max(p.one + p.aside.abs()) + ROOM).ceil()
}

fn split(t: f32, p: &Pair) -> Split {
    const PUSH: Easing = Easing::CubicBezier(0.35, 0.0, 0.2, 1.0);
    const GROW: Easing = Easing::CubicBezier(0.3, 0.1, 0.15, 1.0);
    let (out, open) = (
        PUSH.apply(t / OUT),
        GROW.apply((t - OPENS) / (APART - OPENS)),
    );
    let half = p.half;
    let first = (
        mix(p.aside, -(half + p.gap * 0.5), out),
        mix(p.one.min(2.0 * half), half, out),
    );
    let (w, h) = (
        mix(p.seed * 0.5, half, open),
        mix(p.seed, p.tall, open) * 0.5,
    );
    let end = first.0 + first.1;
    let second = mix(end - p.tall * 0.5, end + p.gap + w, out);
    let gap = second - w - end;
    let neck = step(-20.0, -4.0, gap) * (1.0 - step(p.gap * 0.45, p.gap * 0.95, gap));
    Split {
        first,
        second: (second, w, h),
        neck,
        open,
    }
}

/// A word that fades out for the next one: what it is now, and how visible.
fn gives_way(word: impl Fn() -> &'static str + 'static) -> (Signal<&'static str>, Animated<f32>) {
    let (said, seen) = (signal(untrack(&word)), animated(1.0));
    effect(move || {
        let word = word();
        if word == said.get_untracked() {
            seen.to(1.0, Transition::ms(170).ease_out());
            return;
        }
        seen.to(0.0, Transition::ms(90).ease_in());
        // Another one before that stops this.
        set_timeout(Duration::from_millis(90), move || {
            said.set(word);
            seen.to(1.0, Transition::ms(170).ease_out());
        });
    });
    (said, seen)
}

/// The button that something is started with, in water glass or flat: one at rest, which another drops
/// out of. `apart` is how long they have been parting, which `drop_out` moves. Of each: what is written on
/// it and its colour, and what it does.
pub fn split_button(
    ui: Ui,
    made: Made,
    at: impl Fn() -> Pair + Copy + 'static,
    apart: Animated<f32>,
    first: (
        impl Fn() -> (&'static str, Tint) + Copy + 'static,
        impl Fn() + 'static,
    ),
    second: (
        impl Fn() -> (&'static str, Tint) + Copy + 'static,
        impl Fn() + 'static,
    ),
) -> Div {
    let pair = memo(at);
    let now = memo(move || split(apart.get(), &pair.get()));
    let hands: [Interaction; 2] = std::array::from_fn(|_| Interaction::new());
    let swells = hands.map(|i| swell(ui, i));
    let ((word, act), (other_word, other_act)) = (first, second);
    let (said, other_said) = (gives_way(move || word().0), gives_way(move || other_word().0));
    let (tint, other_tint) = (
        tinted(ui, move || word().1),
        tinted(ui, move || other_word().1),
    );
    let drops = move || {
        let (p, s) = (pair.get(), now.get());
        let (x, line, half) = (wide(&p), ROOM + p.tall * 0.5, p.tall * 0.5);
        let mut d = Drops {
            line,
            ..Drops::default()
        };
        let (a, b) = (swells[0].get(), swells[1].get());
        let much = p.there;
        d.pieces[2] = [x + s.first.0, line, (s.first.1 + a) * much, (half + a) * much];
        if apart.get() > 0.0 {
            let (off, w, h) = s.second;
            d.pieces[3] = [x + off, line, (w + b) * much, (h + b) * much];
            d.reach[3] = ui.mats.get().water.merge_distance * 2.2 * s.neck;
        }
        d.inks = [ui.pal.get().dark; PIECES];
        (d.press[2], d.press[3]) = (swells[0].press(), swells[1].press());
        d.from = (p.x - x, p.y - p.tall * 0.5 - ROOM);
        d.tint[2] = tint().0;
        // It comes out in the colour of the first one, and takes its own as it opens.
        let own = other_tint().0;
        d.tint[3] = std::array::from_fn(|i| mix(d.tint[2][i], own[i], s.open));
        d
    };
    let ground = match made {
        Made::Glass => water(ui, drops),
        Made::Flat => div().pointer_events_none().fill(move || {
            let d = drops();
            // As solid as they come, over the grey of one that is plain.
            let plain = ui.pal.get().raised;
            let solid = |t: [f32; 4]| {
                let k = (t[3] / FULL).clamp(0.0, 1.0);
                let of = |c: f32, i: usize| c * (1.0 - k) + t[i] / FULL;
                Color { r: of(plain.r, 0), g: of(plain.g, 1), b: of(plain.b, 2), a: 1.0 }
            };
            PAIR.params(PairParams {
                first: d.pieces[2],
                second: d.pieces[3],
                own: solid(d.tint[2]),
                other: solid(d.tint[3]),
                reach: d.reach[3],
            })
        }),
    }
    .absolute()
    .dyn_style(move |s| {
        let p = pair.get();
        let s = s.left(p.x - wide(&p)).w(2.0 * wide(&p)).top(p.y - p.tall * 0.5 - ROOM).h(p.tall + 2.0 * ROOM);
        if p.there <= 0.0 { s.hidden() } else { s }
    });

    let button = move |n: usize| {
        let i = hands[n];
        // It would show where one ends while they are still in one piece.
        let hover = follow(
            move || {
                let t = apart.get();
                if (t <= 0.0 || t >= APART) && i.hovered() {
                    0.08
                } else {
                    0.0
                }
            },
            Transition::ms(120).ease_out(),
        );
        let b = div()
            .absolute()
            .flex()
            .items_center()
            .justify_center()
            .whitespace_nowrap()
            .overflow_hidden()
            .font_weight(FontWeight::SEMIBOLD)
            .font_axis(b"wdth", 106.0)
            .interaction(i)
            .on_pointer_down(move |e| {
                ui.tabbed.set(false);
                e.stop_propagation();
            })
            .dyn_style(move |s| {
                let (p, l) = (pair.get(), now.get());
                let (off, w) = if n == 0 {
                    l.first
                } else {
                    (l.second.0, l.second.1)
                };
                let words = if n == 0 { tint().1 } else { other_tint().1 };
                let s = s
                    .left(p.x + off - w)
                    .w(2.0 * w)
                    .top(p.y - p.tall * 0.5)
                    .h(p.tall)
                    .rounded(p.tall * 0.5)
                    .text_size(p.text)
                    .opacity(p.there)
                    .text_color(words)
                    .bg(words.with_alpha(hover.get()));
                if n == 1 && l.open <= 0.0 || p.there <= 0.0 {
                    s.hidden()
                } else {
                    s
                }
            });
        press(ui, b)
    };
    let one = button(0)
        .child(text(move || said.0.get()).dyn_style(move |s| s.opacity(said.1.get())))
        .access(move |a| a.role(Role::Button).label(word().0))
        .on_click(move |_| act());
    let other =
        button(1)
            .child(text(move || other_said.0.get()).dyn_style(move |s| {
                s.opacity(step(0.55, 0.95, now.get().open) * other_said.1.get())
            }))
            .access(move |a| a.role(Role::Button).label(other_word().0))
            .disabled(move || now.get().open < 0.5)
            .on_click(move |_| other_act());
    div()
        .absolute()
        .inset(0.0)
        .pointer_events_none()
        .child(ground)
        .child(one.pointer_events_auto())
        .child(other.pointer_events_auto())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_button_drops_out_of_the_first() {
        for p in [
            Pair::big(0.0, 0.0, 40.0),
            Pair::big(0.0, 0.0, 62.0),
            Pair::small(0.0, 0.0, 46.0),
        ] {
            let half = p.half;
            let rest = split(0.0, &p);
            // At rest it is inside the first one, which is in the middle.
            assert_eq!(rest.first.0, 0.0);
            assert!(rest.second.0 + rest.second.1 <= rest.first.1, "{rest:?}");
            // Apart, both are as wide and as far from the middle.
            let done = split(APART, &p);
            assert_eq!((done.first.1, done.second.1, done.neck), (half, half, 0.0));
            assert!((done.first.0 + done.second.0).abs() < 0.01, "{done:?}");
            // On the way they hold on to each other for a while.
            assert!((0..50).any(|n| split(n as f32 * 10.0, &p).neck > 0.9));
        }
    }
}

#[cfg(test)]
#[test]
fn the_shaders_are_valid() {
    anti_webui::wgpu::check_shader(&PAIR).unwrap();
    anti_webui::wgpu::check_shader(&CLEAR).unwrap();
    anti_webui::wgpu::check_shader(&WATER).unwrap();
}
