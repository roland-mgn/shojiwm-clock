//! What the buttons are made of.

use crate::material::{Flow, mix, step};
use crate::theme;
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
    s.outline(3.0_f32)
        .outline_offset(1.0_f32)
        .outline_color(ui.pal.get().accent.with_alpha(0.75))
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
}

/// How much of what is behind it milky glass covers.
const SOLID: f32 = 0.88;

static WATER: Shader<WaterParams> = Shader::new("water", include_str!("shaders/water.wgsl"));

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

/// Water glass over whatever the window has drawn before it.
pub fn water(ui: Ui, f: impl Fn() -> Drops + 'static) -> Div {
    div().pointer_events_none().fill(move || {
        let m = ui.mats.get().water;
        let p = ui.pal.get();
        let drops = f();
        let mut inks = [[0.0; 4]; PIECES];
        for (n, i) in inks.iter_mut().enumerate() {
            *i = [drops.inks[n], drops.reach[n], drops.corner[n], drops.milk[n]];
        }
        let sheet = p.ground.mix(p.card, 0.45);
        let back = Image::backdrop();
        WATER
            .params(WaterParams {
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
            })
            .inputs([
                back.clone(),
                back.clone().blur(m.sigma().max(0.3)),
                back.blur(14.0),
            ])
            .reach(m.bend() * 60.0 + m.split() + 2.0)
    })
}

/// How a piece of water glass answers the pointer: it swells a little under it, gives when it is
/// pressed and springs back. The less flow, the less of that.
pub fn swell(ui: Ui, i: Interaction) -> Animated<f32> {
    let spring = ui.home();
    follow(
        move || {
            let loose = Flow::of(ui.mats.get().water.flow).loose();
            match (i.pressed(), i.hovered()) {
                (true, _) => -0.5 - 2.0 * loose,
                (_, true) => 1.5 * loose,
                _ => 0.0,
            }
        },
        spring,
    )
}

/// The colour of a button's glass, by what the button does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tint {
    Plain,
    /// It starts something, or goes on with it.
    Go,
    /// It stops something, or throws it away.
    Stop,
}

/// Those that are not plain, and what they look like.
const TINTS: [(Tint, u32); 2] = [(Tint::Go, 0x30b453), (Tint::Stop, 0xf0453d)];

/// The colour of the glass as `what` changes, for `Drops::tint`. One clears before the next one comes
/// in, as green and red are brown together.
fn tinted(ui: Ui, what: impl Fn() -> Tint + Copy + 'static) -> impl Fn() -> [f32; 4] + Copy {
    let parts = TINTS.map(|(t, _)| {
        follow(move || if what() == t { 1.0_f32 } else { 0.0 }, Transition::ms(260).ease_in_out())
    });
    move || {
        // Words on it stay those of the theme.
        let most = mix(0.34, 0.44, ui.pal.get().dark);
        let mut sum = [0.0; 4];
        for (part, (_, colour)) in parts.iter().zip(TINTS) {
            let c = rgb(colour).with_alpha(most * part.get().clamp(0.0, 1.0).powi(3)).premultiplied();
            sum = std::array::from_fn(|i| sum[i] + c[i]);
        }
        sum
    }
}

/// How high the buttons of `split_button` are, and how far apart they end up.
const TALL: f32 = 48.0;
pub const APART_GAP: f32 = 12.0;
/// Half the width of the one button that both are in.
const ONE: f32 = 74.0;
/// The second one comes out as a drop of this size, opens from this time on, and is all there at
/// `APART`, in milliseconds: as Delete does out of Edit.
const SEED: f32 = 32.0;
const OUT: f32 = 300.0;
const OPENS: f32 = 170.0;
pub const APART: f32 = OPENS + 320.0;
/// How much faster it goes back.
const BACK: f32 = 1.3;
/// Room for the shadow around the glass.
const ROOM: f32 = 40.0;

/// Has the second button drop out of the first, or go back into it. `apart` is what `split_button`
/// shows.
pub fn drop_out(apart: Animated<f32>, on: bool) {
    let to = if on { APART } else { 0.0 };
    let way = (to - apart.get_untracked()).abs() / if on { 1.0 } else { BACK };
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

fn split(t: f32, half: f32) -> Split {
    const PUSH: Easing = Easing::CubicBezier(0.35, 0.0, 0.2, 1.0);
    const GROW: Easing = Easing::CubicBezier(0.3, 0.1, 0.15, 1.0);
    let (out, open) = (
        PUSH.apply(t / OUT),
        GROW.apply((t - OPENS) / (APART - OPENS)),
    );
    let first = (
        -out * (half + APART_GAP * 0.5),
        mix(ONE.min(2.0 * half), half, out),
    );
    let (w, h) = (mix(SEED * 0.5, half, open), mix(SEED, TALL, open) * 0.5);
    let end = first.0 + first.1;
    let second = mix(end - TALL * 0.5, end + APART_GAP + w, out);
    let gap = second - w - end;
    let neck = step(-20.0, -4.0, gap) * (1.0 - step(APART_GAP * 0.45, APART_GAP * 0.95, gap));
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

/// The big button of a section, in water glass: one at rest, which another drops out of. `at` is the
/// middle of them and half the width of each when they are apart, and `apart` how long they have been
/// parting, which `drop_out` moves. Of each: what is written on it and its colour, and what it does.
pub fn split_button(
    ui: Ui,
    at: impl Fn() -> (f32, f32, f32) + Copy + 'static,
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
    let now = memo(move || split(apart.get(), at().2));
    let hands: [Interaction; 2] = std::array::from_fn(|_| Interaction::new());
    let swells = hands.map(|i| swell(ui, i));
    let ((word, act), (other_word, other_act)) = (first, second);
    let (said, other_said) = (gives_way(move || word().0), gives_way(move || other_word().0));
    let (tint, other_tint) = (tinted(ui, move || word().1), tinted(ui, move || other_word().1));
    let glass = water(ui, move || {
        let ((x, _, _), s, line) = (at(), now.get(), ROOM + TALL * 0.5);
        let mut d = Drops {
            line,
            ..Drops::default()
        };
        let (a, b) = (swells[0].get(), swells[1].get());
        d.pieces[2] = [x + s.first.0, line, s.first.1 + a, TALL * 0.5 + a];
        if apart.get() > 0.0 {
            let (off, w, h) = s.second;
            d.pieces[3] = [x + off, line, w + b, h + b];
            d.reach[3] = ui.mats.get().water.merge_distance * 2.2 * s.neck;
        }
        d.inks = [ui.pal.get().dark; PIECES];
        d.tint[2] = tint();
        // It comes out in the colour of the first one, and takes its own as it opens.
        let own = other_tint();
        d.tint[3] = std::array::from_fn(|i| mix(d.tint[2][i], own[i], s.open));
        d
    })
    .absolute()
    .left(0.0)
    .right(0.0)
    .h(TALL + 2.0 * ROOM)
    .dyn_style(move |s| s.top(at().1 - TALL * 0.5 - ROOM));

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
            .h(TALL)
            .rounded(TALL * 0.5)
            .flex()
            .items_center()
            .justify_center()
            .whitespace_nowrap()
            .overflow_hidden()
            .text_size(17.0_f32)
            .font_weight(FontWeight::SEMIBOLD)
            .font_axis(b"wdth", 106.0)
            .interaction(i)
            .on_pointer_down(move |e| {
                ui.tabbed.set(false);
                e.stop_propagation();
            })
            .dyn_style(move |s| {
                let ((x, y, _), l) = (at(), now.get());
                let (off, w) = if n == 0 {
                    l.first
                } else {
                    (l.second.0, l.second.1)
                };
                let words = theme::ink(ui.pal.get().dark);
                let s = s
                    .left(x + off - w)
                    .w(2.0 * w)
                    .top(y - TALL * 0.5)
                    .text_color(words)
                    .bg(words.with_alpha(hover.get()));
                if n == 1 && l.open <= 0.0 {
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
        .child(glass)
        .child(one.pointer_events_auto())
        .child(other.pointer_events_auto())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_button_drops_out_of_the_first() {
        for half in [40.0, 62.0] {
            let rest = split(0.0, half);
            // At rest it is inside the first one, which is in the middle.
            assert_eq!(rest.first.0, 0.0);
            assert!(rest.second.0 + rest.second.1 <= rest.first.1, "{rest:?}");
            // Apart, both are as wide and as far from the middle.
            let done = split(APART, half);
            assert_eq!((done.first.1, done.second.1, done.neck), (half, half, 0.0));
            assert!((done.first.0 + done.second.0).abs() < 0.01, "{done:?}");
            // On the way they hold on to each other for a while.
            assert!((0..50).any(|n| split(n as f32 * 10.0, half).neck > 0.9));
        }
    }
}

#[cfg(test)]
#[test]
fn the_shaders_are_valid() {
    anti_webui::wgpu::check_shader(&WATER).unwrap();
}
