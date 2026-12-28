//! The sections: a bar of water glass with their names in the middle of the top. In a narrow window
//! they are a bar with their icons at the bottom. Both have the drop of `lens.rs`. Also the window
//! buttons, and what moves the window.

use crate::bar;
use crate::controls::{Drops, icon, press, water};
use crate::lens::Picker;
use crate::material::{mix, step};
use crate::metrics::{
    CONTROL, INSET, LIGHT, LIGHT_GAP, LIGHT_INSET, NAMES, NAMES_IN, PILL_IN, SECTIONS, TAB, TAB_GLYPH,
    TAB_INSET, TABS, TEXT,
};
use crate::theme::{self, colour};
use crate::ui::{Section, Ui};
use crate::world::ink;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::{self as icons, Symbol};

const COUNT: usize = Section::ALL.len();
/// Room for the shadow around the glass, and for the drop that is bigger than it.
const PAD: f32 = 30.0;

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

/// A flat pill, at this middle and half this size.
pub fn flat(at: [f32; 4], color: Color) -> ShaderPaint {
    FLAT.params(FlatParams { head: at, tail: at, shape: [at[3], 0.0], feather: 0.0, color })
}

fn chosen(ui: Ui) -> usize {
    Section::ALL.iter().position(|s| *s == ui.section.get()).unwrap_or(0)
}

/// Where the name `n`, also between two of them, is in the bar at the top: its left edge and its width.
fn name_at(n: f32) -> (f32, f32) {
    let i = (n.max(0.0) as usize).min(COUNT - 2);
    let left = |i: usize| NAMES_IN + NAMES[..i].iter().sum::<f32>();
    let t = n - i as f32;
    (mix(left(i), left(i + 1), t), mix(NAMES[i], NAMES[i + 1], t))
}

/// The pill behind it.
fn pill_at(n: f32) -> [f32; 4] {
    let (x, w) = name_at(n);
    // The first and the last one end as far from the ends of the bar as from its long sides.
    [x + w * 0.5, CONTROL * 0.5, w * 0.5 + NAMES_IN - PILL_IN, CONTROL * 0.5 - PILL_IN]
}

/// How wide a section is in the bar at the bottom of a window this wide.
fn tab_width(window: f32) -> f32 {
    let room = window - 2.0 * (INSET + TAB_INSET);
    (room / COUNT as f32).clamp(1.0, TAB)
}

/// How far from the left that bar is, and how wide.
fn lying(window: f32) -> (f32, f32) {
    let wide = tab_width(window) * COUNT as f32 + 2.0 * TAB_INSET;
    ((window - wide) * 0.5, wide)
}

/// The sections, where they are in this window.
pub fn sections(ui: Ui) -> Div {
    div()
        .absolute()
        .inset(0.0)
        .pointer_events_none()
        // They leave the one place as they come to the other.
        .child(show(move || ui.size.get().0 >= 1.0 && ui.low.get() < 0.6, move || top(ui)))
        .child(show(move || ui.low.get() > 0.002, move || bottom(ui)))
}

/// The colour of what is written on the glass, and of the one that is picked.
pub fn written(ui: Ui, light: f32, over: f32) -> Color {
    let p = ui.pal.get();
    theme::ink(light).mix(colour(p.deep, 1.0).mix(colour(p.pale, 1.0), light), over)
}

/// The names, in the middle of the top. They make way to the left for what drops out of Edit, and are
/// under the search bar while that is open.
fn top(ui: Ui) -> Div {
    let hand = Interaction::new();
    let picker = Picker::new(COUNT, move || chosen(ui), pill_at, move || hand.pressed());
    let light = move || ui.pal.get().dark;
    let left = memo(move || bar::tabs(ui.size.get().0, ui.apart.get()).0);
    // Where the search bar starts that opens over them, from their left edge.
    let edge = memo(move || {
        if ui.section.get() == Section::Timezones && ui.wide.get() > 0.0 {
            bar::closed_in(ui) - left.get()
        } else {
            f32::INFINITY
        }
    });
    let much = memo(move || {
        let seen = step(-14.0, 30.0, edge.get());
        seen * (1.0 - 1.6 * ui.low.get()).clamp(0.0, 1.0)
    });
    let glass = water(ui, move || {
        let by = much.get();
        if by < 0.05 {
            return Drops::default();
        }
        let (wider, lean) = picker.pulls();
        let (w, h) = (SECTIONS * 0.5 * wider, CONTROL * 0.5);
        let mut drops = Drops::one([PAD + SECTIONS * 0.5 + lean, PAD + h, w * by, h * by], light());
        drops.corner[0] = h;
        drops
    })
    .absolute()
    .inset(-PAD);
    let (pill, drop) = picker.drawn(ui.pal, CONTROL, light, PAD);
    let mut row = div()
        .absolute()
        .inset(0.0)
        .interaction(hand)
        .on_pointer_down(|e| e.stop_propagation())
        .dyn_style(move |s| {
            if much.get() > 0.6 { s.pointer_events_auto() } else { s.pointer_events_none() }
        })
        .access(|a| a.role(Role::TabList).label("Sections"));
    for (n, s) in Section::ALL.into_iter().enumerate() {
        row = row.child(name(ui, picker, s, n, light, edge));
    }
    let row = picker.grabbed(row, move |n| ui.section.set(Section::ALL[n]));
    div()
        .absolute()
        .top(INSET)
        .w(SECTIONS)
        .h(CONTROL)
        .pointer_events_none()
        .dyn_style(move |s| s.left(left.get()))
        .child(glass)
        .child(pill.dyn_style(move |s| if much.get() < 1.0 { s.opacity(much.get()) } else { s }))
        .child(row)
        .child(drop)
}

fn name(ui: Ui, picker: Picker, s: Section, n: usize, light: impl Fn() -> f32 + Copy + 'static, edge: Memo<f32>) -> Div {
    let i = Interaction::new();
    let on = memo(move || ui.section.get() == s);
    let (x, w) = name_at(n as f32);
    let b = div()
        .absolute()
        .left(x)
        .top(PILL_IN)
        .w(w)
        .h(CONTROL - 2.0 * PILL_IN)
        .rounded(CONTROL * 0.5 - PILL_IN)
        .flex()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .text_size(TEXT)
        .interaction(i)
        .dyn_style(move |st| {
            let hover = i.hovered() && !on.get() && !i.pressed();
            let ink = theme::ink(light());
            // The search bar takes in one after the other, from the right.
            let seen = step(-10.0, 20.0, edge.get() - x - w * 0.5) * (1.0 - 1.6 * ui.low.get()).clamp(0.0, 1.0);
            let st = st
                .text_color(written(ui, light(), picker.over(n)))
                .bg(ink.with_alpha(if hover { 0.08 } else { 0.0 }))
                .font_weight(if picker.over(n) > 0.5 { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM });
            if seen <= 0.0 { st.hidden() } else { st.opacity(seen) }
        })
        .child(s.name())
        .child(show(move || s == Section::Stopwatch, move || running(ui)))
        .access(move |a| a.role(Role::Tab).label(s.name()).selected(on.get()))
        .on_click(move |_| ui.section.set(s));
    press(ui, b)
}

/// The drop after the name of the stopwatch while that runs and another section is open.
fn running(ui: Ui) -> Div {
    const R: f32 = 2.5;
    let there = crate::stopwatch::elsewhere(ui);
    div().absolute().right(5.5).top(CONTROL * 0.5 - PILL_IN - R).pointer_events_none().dyn_style(move |st| {
        let much = there.get().clamp(0.0, 1.0);
        if much <= 0.0 {
            return st.hidden();
        }
        st.size(2.0 * R).rounded(R).scale(much).bg(ui.pal.get().accent)
    })
}

/// The icons, along the bottom of a narrow window.
fn bottom(ui: Ui) -> Div {
    let hand = Interaction::new();
    let tab = memo(move || tab_width(ui.size.get().0));
    let place = move |n: f32| {
        let w = tab.get();
        [TAB_INSET + (n + 0.5) * w, TABS * 0.5, w * 0.5, TABS * 0.5 - TAB_INSET]
    };
    let picker = Picker::new(COUNT, move || chosen(ui), place, move || hand.pressed());
    // Only Timezones has a map behind the bar, which may be dark in the light theme.
    let over = ink(ui, move || {
        let (w, h) = ui.size.get();
        let (x, wide) = lying(w);
        [x, h - INSET - TABS, wide, TABS]
    });
    let light = move || if ui.section.get() == Section::Timezones { over.get() } else { ui.pal.get().dark };
    let glass = water(ui, move || {
        let (wider, lean) = picker.pulls();
        let (w, h) = (lying(ui.size.get().0).1 * 0.5, TABS * 0.5);
        let mut drops = Drops::one([PAD + w + lean, PAD + h, w * wider, h], light());
        drops.corner[0] = h;
        drops
    })
    .absolute()
    .inset(-PAD);
    let (pill, drop) = picker.drawn(ui.pal, TABS, light, PAD);
    let mut row = div()
        .absolute()
        .inset(0.0)
        .interaction(hand)
        .pointer_events_auto()
        .on_pointer_down(|e| e.stop_propagation())
        .access(|a| a.role(Role::TabList).label("Sections"));
    for (n, s) in Section::ALL.into_iter().enumerate() {
        row = row.child(tab_of(ui, picker, s, n, light, tab));
    }
    let row = picker.grabbed(row, move |n| ui.section.set(Section::ALL[n]));
    div()
        .absolute()
        .h(TABS)
        .pointer_events_none()
        .dyn_style(move |s| {
            let (x, wide) = lying(ui.size.get().0);
            let gone = (1.0 - ui.low.get()) * (TABS + INSET + PAD);
            s.left(x).w(wide).bottom(INSET - gone)
        })
        .child(glass)
        .child(pill)
        .child(row)
        .child(drop)
}

fn tab_of(ui: Ui, picker: Picker, s: Section, n: usize, light: impl Fn() -> f32 + Copy + 'static, tab: Memo<f32>) -> Div {
    let i = Interaction::new();
    let on = memo(move || ui.section.get() == s);
    const HIGH: f32 = TABS - 2.0 * TAB_INSET;
    let b = div()
        .absolute()
        .top(TAB_INSET)
        .h(HIGH)
        .rounded(HIGH * 0.5)
        .flex()
        .items_center()
        .justify_center()
        .interaction(i)
        .dyn_style(move |st| {
            let hover = i.hovered() && !on.get() && !i.pressed();
            st.left(TAB_INSET + n as f32 * tab.get())
                .w(tab.get())
                .text_color(written(ui, light(), picker.over(n)))
                .bg(theme::ink(light()).with_alpha(if hover { 0.08 } else { 0.0 }))
        })
        .child(icon(symbol(s), TAB_GLYPH).dyn_style(move |st| st.font_axis(b"FILL", picker.over(n))))
        .child(show(
            move || s == Section::Stopwatch,
            move || orbit(ui, move || (((tab.get() - TAB_GLYPH) * 0.5, (HIGH - TAB_GLYPH) * 0.5), TAB_GLYPH)),
        ))
        .access(move |a| a.role(Role::Tab).label(s.name()).selected(on.get()))
        .on_click(move |_| ui.section.set(s));
    press(ui, b)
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
    use anti_webui::core::svg::measure_text;

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&FLAT).unwrap();
    }

    #[test]
    fn all_sections_fit_into_the_bar_at_the_bottom() {
        for window in [200.0, 250.0, 314.0, 360.0, 420.0, 639.0] {
            let (x, wide) = lying(window);
            assert!(wide <= window - 2.0 * INSET + 0.01 && x >= INSET - 0.01, "{window} {wide}");
        }
    }

    #[test]
    fn every_name_fits_into_its_pill_and_that_into_the_bar() {
        for (n, s) in Section::ALL.into_iter().enumerate() {
            let style = Style::default()
                .font_family(crate::ui::FONT)
                .text_size(TEXT)
                .font_weight(FontWeight::SEMIBOLD);
            let [x, _, half, _] = pill_at(n as f32);
            assert!(measure_text(s.name(), &style).0 + 14.0 <= 2.0 * half, "{}", s.name());
            assert!(x - half >= PILL_IN - 0.01 && x + half <= SECTIONS - PILL_IN + 0.01, "{}", s.name());
        }
    }
}
