//! The sections: a droplet rail at the left edge, a capsule of water glass with their icons in the
//! middle of the height, which swells open with their names while it is pointed at. In a narrow
//! window it comes down and lies along the bottom, a bar of the same glass. Also the window
//! buttons, and what moves the window.

use crate::controls::{Drops, icon, press, ringed, water};
use crate::material::{Flow, hex, mix};
use crate::metrics::{
    BESIDE_RAIL, CONTROL, GLYPH, INSET, LIGHT, LIGHT_GAP, LIGHT_INSET, RAIL, RAIL_IN, RAIL_LEAST,
    RAIL_OPEN, RAIL_PAD, RAIL_PITCH, RAIL_TEXT, TAB, TAB_GLYPH, TAB_INSET, TABS, TOOLBAR,
};
use crate::theme::{self, Palette, colour};
use crate::ui::{Section, Ui};
use crate::world::ink;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::{self as icons, Symbol};

/// The number of sections.
const COUNT: f32 = Section::ALL.len() as f32;

fn symbol(s: Section) -> &'static Symbol {
    match s {
        Section::Timezones => icons::SCHEDULE,
        Section::Alarm => icons::ALARM,
        Section::Stopwatch => icons::TIMER,
        Section::Timer => icons::HOURGLASS_BOTTOM,
    }
}

#[derive(ShaderParams, Clone, Copy)]
struct FlatParams {
    /// The middle and half the size of the selected part and of what it leaves behind.
    head: [f32; 4],
    tail: [f32; 4],
    /// Its corner, and how far the two reach for each other.
    shape: [f32; 2],
    feather: f32,
    color: Color,
}

static FLAT: Shader<FlatParams> = Shader::new("flat", include_str!("shaders/flat.wgsl"));

pub fn preload() {
    FLAT.preload();
}

/// The selected section, in the flat colour, with round ends. On its way to another it stretches a
/// little: its front at `head`, what it leaves behind at `tail`, counted in sections. `at` says
/// where a section is, the middle and half the size, also between two of them.
fn selected(
    ui: Ui,
    (head, tail): (Animated<f32>, Animated<f32>),
    shade: impl Fn() -> Color + 'static,
    at: impl Fn(f32) -> [f32; 4] + 'static,
) -> Div {
    shader(move || {
        let flat = ui.mats.get().flat;
        // The tail stays within a section and a half, and gets thinner the longer it is.
        let far = (tail.get() - head.get()).clamp(-1.5, 1.5);
        let thin = 1.0 - 0.35 * far.abs().min(1.0);
        let [x, y, w, h] = at(head.get() + far);
        FLAT.params(FlatParams {
            head: at(head.get()),
            tail: [x, y, w * thin, h * thin],
            // At rest the two are one, and exactly as big as the section. The corner is cut down
            // to what the part has room for, which makes its ends round.
            shape: [TABS, flat.merge_distance * 0.45 * far.abs().min(1.0)],
            feather: flat.feather(),
            color: shade(),
        })
    })
    .absolute()
    .pointer_events_none()
}

/// How far apart the sections are in the rail of a window this high.
fn pitch(height: f32) -> f32 {
    // Below the window buttons and above the switch of the world view, where that goes.
    let room = height - (TOOLBAR + RAIL_PAD) - (CONTROL + 2.0 * INSET) - 2.0 * RAIL_PAD;
    (room / COUNT).floor().clamp(RAIL_LEAST, RAIL_PITCH)
}

/// The rail of a window this high, open from 0 to 1: its left edge, its top, its width and its
/// height.
fn standing(height: f32, open: f32) -> [f32; 4] {
    let tall = COUNT * pitch(height) + 2.0 * RAIL_PAD;
    let top = ((height - tall) * 0.5).round().max(TOOLBAR + RAIL_PAD);
    [INSET, top, mix(RAIL, RAIL_OPEN, open), tall]
}

/// How wide a section is in the bar at the bottom of a window this wide.
fn tab_width(window: f32) -> f32 {
    let room = window - 2.0 * (INSET + TAB_INSET);
    (room / COUNT).clamp(1.0, TAB)
}

/// The bar at the bottom of a window of this size, in the same way.
fn lying((width, height): (f32, f32)) -> [f32; 4] {
    let wide = tab_width(width) * COUNT + 2.0 * TAB_INSET;
    [(width - wide) * 0.5, height - INSET - TABS, wide, TABS]
}

fn between(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

/// The glass of the sections, which is the rail at `low` 0 and the bar at the bottom at 1.
fn capsule(size: (f32, f32), open: f32, low: f32) -> [f32; 4] {
    between(standing(size.1, open), lying(size), low)
}

/// What is pressed for the section `n`, within the glass: left, top, width and height.
fn row(size: (f32, f32), open: f32, low: f32, n: f32) -> [f32; 4] {
    let p = pitch(size.1);
    let wide = mix(RAIL, RAIL_OPEN, open);
    let tab = tab_width(size.0);
    between(
        [RAIL_PAD, RAIL_PAD + n * p, wide - 2.0 * RAIL_PAD, p],
        [TAB_INSET + n * tab, TAB_INSET, tab, TABS - 2.0 * TAB_INSET],
        low,
    )
}

/// The filled part behind the section `n`, within the glass: its middle and half its size.
fn filled(size: (f32, f32), open: f32, low: f32, n: f32) -> [f32; 4] {
    let p = pitch(size.1);
    let wide = mix(RAIL, RAIL_OPEN, open);
    let tab = tab_width(size.0);
    between(
        [
            wide * 0.5,
            RAIL_PAD + (n + 0.5) * p,
            wide * 0.5 - RAIL_IN,
            (p - RAIL_PAD).min(TABS - 3.0 * TAB_INSET) * 0.5,
        ],
        [
            TAB_INSET + (n + 0.5) * tab,
            TABS * 0.5,
            tab * 0.5,
            TABS * 0.5 - TAB_INSET,
        ],
        low,
    )
}

/// How far from the left the switch of the world view is. In a window so low that the rail reaches
/// down to it, it stands next to the rail.
pub fn beside(size: (f32, f32), floor: f32) -> f32 {
    let [_, top, _, tall] = standing(size.1, 0.0);
    let switch = size.1 - floor - INSET - CONTROL;
    if floor < 1.0 && top + tall + INSET > switch {
        BESIDE_RAIL
    } else {
        INSET
    }
}

/// What the parts of the rail share.
#[derive(Clone, Copy)]
struct Rail {
    ui: Ui,
    /// How far it has swollen open, 0 to 1.
    open: Animated<f32>,
    /// How visible the names are.
    names: Animated<f32>,
    /// The section that the keyboard is at.
    focus: Signal<Option<Section>>,
    over: Animated<f32>,
    /// Where the filled part is on its way to the selected section, and what it leaves behind.
    head: Animated<f32>,
    tail: Animated<f32>,
}

impl Rail {
    fn low(&self) -> f32 {
        self.ui.low.get().clamp(0.0, 1.0)
    }

    /// Whether what is written on the glass is light, from 0 to 1. Only Timezones has a map behind
    /// the rail, which may be dark in the light theme. Open, the glass is a sheet to read from and
    /// goes by the theme again.
    fn light(&self) -> f32 {
        let p = self.ui.pal.get();
        let under = if self.ui.section.get() == Section::Timezones {
            self.over.get()
        } else {
            p.dark
        };
        mix(under, p.dark, self.milk())
    }

    /// How milky the glass is: as far as the rail is open.
    fn milk(&self) -> f32 {
        self.open.get().clamp(0.0, 1.0) * (1.0 - self.low())
    }

    fn capsule(&self) -> [f32; 4] {
        capsule(self.ui.size.get(), self.open.get(), self.low())
    }

    /// The colour of what is written on the glass.
    fn ink(&self) -> Color {
        theme::ink(self.light())
    }
}

/// What is written on the filled part of the rail.
fn on_accent(p: &Palette) -> Color {
    colour([1.0; 3], 1.0).mix(colour(hex(0x1c1e24), 1.0), p.dark)
}

/// The bar is over the main section, so in the dark the shade of that would hardly show on it.
fn on_bar(p: &Palette) -> Color {
    p.ground.mix(p.raised, p.dark)
}

/// The sections: the rail, or the bar it turns into.
pub fn rail(ui: Ui) -> Div {
    let hovered = signal(false);
    let focus = signal(None::<Section>);
    // Pointed at with the pointer or with the keyboard. The bar at the bottom doesn't swell.
    let wanted = memo(move || !ui.narrow.get() && (hovered.get() || focus.get().is_some()));
    let much = move || if wanted.get() { 1.0 } else { 0.0 };
    let open = follow(much, Transition::ms(500).cubic_bezier(0.2, 1.15, 0.3, 1.0));
    let names = follow(much, Transition::ms(250).ease_out());
    // What is behind the glass where it is when shut, standing or lying.
    let over = ink(ui, move || {
        capsule(ui.size.get(), 0.0, ui.low.get().clamp(0.0, 1.0))
    });
    let chosen = move || {
        let at = Section::ALL.iter().position(|s| *s == ui.section.get());
        at.unwrap_or(0) as f32
    };
    let flow = Flow::of(ui.mats.get_untracked().flat.flow);
    let r = Rail {
        ui,
        open,
        names,
        focus,
        over,
        head: follow(chosen, flow.home()),
        tail: follow(chosen, flow.tail()),
    };

    // Room for the shadow, which is wider around the milky glass of the open rail.
    let pad = memo(move || if r.milk() > 0.0 { 60.0 } else { 30.0 });
    let water = water(ui, move || {
        let pad = pad.get();
        let [_, _, w, h] = r.capsule();
        let (w, h) = (w * 0.5, h * 0.5);
        let mut drops = Drops::one([pad + w, pad + h, w, h], r.light());
        drops.corner[0] = RAIL * 0.5;
        drops.milk[0] = r.milk();
        drops
    })
    .absolute()
    .dyn_style(move |s| s.inset(-pad.get()));

    let mut glass = div()
        .absolute()
        .dyn_style(move |s| {
            if ui.size.get().0 < 1.0 {
                return s.hidden();
            }
            let [x, y, w, h] = r.capsule();
            s.left(x).top(y).w(w).h(h)
        })
        .on_hover(move |h| hovered.set(h))
        .on_pointer_down(|e| e.stop_propagation())
        .access(|a| a.role(Role::TabList).label("Sections"))
        .child(water)
        .child(
            selected(
                ui,
                (r.head, r.tail),
                move || {
                    let p = ui.pal.get();
                    p.accent.mix(on_bar(&p), r.low())
                },
                move |n| filled(ui.size.get(), r.open.get(), r.low(), n),
            )
            .inset(0.0),
        );
    for (n, s) in Section::ALL.into_iter().enumerate() {
        glass = glass.child(section(r, s, n as f32));
    }
    glass
}

/// A section: its icon, filled while it is the selected one, and its name while the rail is open.
fn section(r: Rail, s: Section, n: f32) -> Div {
    let ui = r.ui;
    let i = Interaction::new();
    let ring = signal(false);
    let on = memo(move || ui.section.get() == s);
    let fill = follow(
        move || if on.get() { 1.0 } else { 0.0 },
        Transition::ms(200),
    );
    let place = move || row(ui.size.get(), r.open.get(), r.low(), n);
    // The icon is where the window has it in the rail, and in the middle in the bar.
    let glyph = move || mix(GLYPH, TAB_GLYPH, r.low());
    let icon_at = move || {
        let [_, _, w, h] = place();
        let size = glyph();
        let x = mix(RAIL * 0.5 - RAIL_PAD - GLYPH * 0.5, (w - size) * 0.5, r.low());
        (x, (h - size) * 0.5)
    };
    div()
        .absolute()
        // The name doesn't stick out of the glass while there is no room for it yet.
        .overflow_hidden()
        .interaction(i)
        .focusable()
        .cursor(CursorIcon::Pointer)
        .on_focus_visible(move |v| {
            ring.set(v);
            if v {
                r.focus.set(Some(s));
            } else if r.focus.get_untracked() == Some(s) {
                r.focus.set(None);
            }
        })
        .dyn_style(move |st| {
            let [x, y, w, h] = place();
            let hover = i.hovered() && !on.get();
            let p = ui.pal.get();
            // It takes the other colour as the filled part gets under it.
            let under = (1.0 - (r.head.get() - n).abs()).clamp(0.0, 1.0);
            let written = r.ink().mix(on_accent(&p).mix(p.accent, r.low()), under);
            let st = st
                .left(x)
                .top(y)
                .w(w)
                .h(h)
                .rounded(h * 0.5)
                .text_color(written)
                .bg(r.ink().with_alpha(if hover { 0.08 } else { 0.0 }));
            if ring.get() { ringed(st, ui) } else { st }
        })
        .child(
            div()
                .absolute()
                .dyn_style(move |st| {
                    let (x, y) = icon_at();
                    st.left(x).top(y)
                })
                .child(icon(symbol(s), GLYPH).dyn_style(move |st| {
                    let size = glyph();
                    st.w(size)
                        .h(size)
                        .text_size(size)
                        .font_axis(b"FILL", fill.get())
                })),
        )
        .child(
            div()
                .absolute()
                // As far from the icon as the rail has it from its edge.
                .left(RAIL - RAIL_PAD - 4.0)
                .top(0.0)
                .bottom(0.0)
                .flex()
                .items_center()
                .whitespace_nowrap()
                .text_size(RAIL_TEXT)
                .font_weight(FontWeight::SEMIBOLD)
                .dyn_style(move |st| {
                    st.opacity(r.names.get().clamp(0.0, 1.0) * (1.0 - r.low()))
                })
                .child(s.name()),
        )
        .child(show(
            move || s == Section::Stopwatch,
            move || orbit(ui, move || (icon_at(), glyph())),
        ))
        .access(move |a| a.role(Role::Tab).label(s.name()).selected(on.get()))
        .on_click(move |_| ui.section.set(s))
}

/// The drop that circles the icon of the stopwatch while that runs and another section is open. `at`
/// is the corner of the icon and its size.
fn orbit(ui: Ui, at: impl Fn() -> ((f32, f32), f32) + 'static) -> Div {
    /// The middle of the ring in the icon, its radius, and that of the drop, in parts of the icon.
    const RING: (f32, f32, f32) = (0.5, 0.542, 0.342);
    const DROP: f32 = 0.125;
    let there = crate::stopwatch::elsewhere(ui);
    div().absolute().pointer_events_none().dyn_style(move |st| {
        let much = there.get().clamp(0.0, 1.0);
        if much <= 0.0 {
            return st.hidden();
        }
        let ((x, y), size) = at();
        let (sin, cos) = ui.stopwatch.angle().sin_cos();
        let r = size * DROP * much;
        st.left(x + size * (RING.0 + RING.2 * sin) - r)
            .top(y + size * (RING.1 - RING.2 * cos) - r)
            .w(2.0 * r)
            .h(2.0 * r)
            .rounded(r)
            .bg(ui.pal.get().accent)
    })
}

/// What a press on a part of the window without anything in it does.
pub fn move_window(e: &PointerEvent) {
    match e.button {
        Some(PointerButton::Primary) if e.click_count == 2 => toggle_window_maximized(),
        Some(PointerButton::Primary) => start_window_move(),
        Some(PointerButton::Secondary) => show_window_menu(),
        _ => {}
    }
}

/// Close, minimize and maximize.
pub fn window_buttons(ui: Ui) -> Div {
    let hovered = signal(false);
    let dot = move |colour: u32, edge: u32, glyph: &'static Symbol, name: &'static str, act: fn()| {
        let b = div()
            .size(LIGHT)
            .rounded(LIGHT * 0.5)
            .border(0.5_f32)
            .flex()
            .items_center()
            .justify_center()
            .text_color(rgba(0x000000a8))
            .dyn_style(move |s| {
                if window_active() || hovered.get() {
                    s.bg(rgb(colour)).border_color(rgb(edge))
                } else {
                    let grey = ui.pal.get().muted;
                    s.bg(grey.with_alpha(0.45)).border_color(grey.with_alpha(0.2))
                }
            })
            .child(
                icon(glyph, 10.5)
                    .font_weight(FontWeight::BOLD)
                    .dyn_style(move |s| s.opacity(if hovered.get() { 1.0 } else { 0.0_f32 })),
            )
            .access(move |a| a.role(Role::Button).label(name))
            .on_pointer_down(|e| e.stop_propagation())
            .on_click(move |_| act());
        press(ui, b)
    };
    div()
        .absolute()
        .left(LIGHT_INSET)
        .top(LIGHT_INSET)
        .flex()
        .gap(LIGHT_GAP)
        .on_hover(move |h| hovered.set(h))
        .child(dot(0xff5c60, 0xfb1627, icons::CLOSE, "Close", request_close_window))
        .child(dot(0xfac800, 0xf8b700, icons::REMOVE, "Minimize", minimize_window))
        .child(dot(
            0x35c759,
            0x00b512,
            icons::OPEN_IN_FULL,
            "Maximize",
            toggle_window_maximized,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::NARROW;
    use anti_webui::core::svg::measure_text;

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&FLAT).unwrap();
    }

    #[test]
    fn the_rail_is_in_the_middle_of_the_left_edge() {
        // As in the sketch: in a window 600 high it was from 186 down and 228 high, with five sections.
        assert_eq!(standing(600.0, 0.0), [8.0, 208.0, 52.0, 184.0]);
        assert_eq!(standing(600.0, 1.0), [8.0, 208.0, 168.0, 184.0]);
        // In a low window the sections move together, and it stays below the window buttons.
        for height in [260.0, 300.0, 360.0, 420.0, 900.0] {
            let [_, top, _, tall] = standing(height, 0.0);
            assert!(top >= TOOLBAR && top + tall <= height, "{height} {top} {tall}");
            // The switch of the world view is free of it.
            let left = beside((NARROW, height), 0.0);
            assert!(
                left == BESIDE_RAIL || top + tall <= height - INSET - CONTROL,
                "{height} {left}"
            );
        }
        assert_eq!(beside((900.0, 600.0), 0.0), INSET);
    }

    #[test]
    fn all_sections_fit_into_the_bar_at_the_bottom() {
        for window in [200.0, 250.0, 314.0, 360.0, 420.0, 639.0] {
            let [x, _, wide, _] = lying((window, 400.0));
            assert!(wide <= window - 2.0 * INSET + 0.01 && x >= INSET - 0.01, "{window} {wide}");
        }
    }

    #[test]
    fn every_section_is_inside_the_glass() {
        // Standing, open, lying, and on the way down.
        for (open, low) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.5), (0.6, 0.3)] {
            for size in [(360.0, 640.0), (640.0, 300.0), (900.0, 600.0)] {
                let [_, _, w, h] = capsule(size, open, low);
                for n in 0..Section::ALL.len() {
                    let [x, y, rw, rh] = row(size, open, low, n as f32);
                    assert!(x >= 0.0 && y >= 0.0, "{open} {low} {size:?}");
                    assert!(x + rw <= w + 0.01 && y + rh <= h + 0.01, "{open} {low} {size:?}");
                    let [cx, cy, hw, hh] = filled(size, open, low, n as f32);
                    assert!(cx - hw >= 0.0 && cy - hh >= 0.0, "{open} {low} {size:?}");
                    assert!(cx + hw <= w + 0.01 && cy + hh <= h + 0.01, "{open} {low} {size:?}");
                }
            }
        }
    }

    #[test]
    fn the_names_fit_into_the_open_rail() {
        for s in Section::ALL {
            let style = Style::default()
                .font_family(crate::ui::FONT)
                .text_size(RAIL_TEXT)
                .font_weight(FontWeight::SEMIBOLD);
            let end = RAIL_PAD + (RAIL - RAIL_PAD - 4.0) + measure_text(s.name(), &style).0;
            assert!(end <= RAIL_OPEN - RAIL_IN - 4.0, "{} {end}", s.name());
        }
    }
}
