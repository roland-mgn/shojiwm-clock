//! The sections: a bar of water glass in the middle of the top of the window, with their names. In a
//! narrow window they are a bar of frosted glass at the bottom instead, with their icons. Also the
//! window buttons, and what moves the window.

use crate::bar;
use crate::controls::{Drops, frosted, icon, press, water};
use crate::material::{Flow, mix};
use crate::metrics::{
    CONTROL, FIRST_AFTER_GLOBE, INSET, LIGHT, LIGHT_GAP, LIGHT_INSET, SECTIONS, SEGMENTS, TAB,
    TAB_GLYPH, TAB_INSET, TABS, TEXT,
};
use crate::theme::{self, Palette};
use crate::ui::{Section, Ui};
use crate::world::ink;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::{self as icons, Symbol};

fn symbol(s: Section) -> &'static Symbol {
    match s {
        Section::Timezones => icons::SCHEDULE,
        Section::Alarm => icons::ALARM,
        Section::Stopwatch => icons::TIMER,
        Section::Timer => icons::HOURGLASS_BOTTOM,
        Section::Pomodoro => icons::NUTRITION,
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

/// The selected section, in the flat colour. On its way to another it stretches a little. `at`
/// says where a section is, the middle and half the size, also between two of them.
fn selected(
    ui: Ui,
    radius: f32,
    shade: impl Fn() -> Color + 'static,
    at: impl Fn(f32) -> [f32; 4] + 'static,
) -> Div {
    let row = move || {
        let at = Section::ALL.iter().position(|s| *s == ui.section.get());
        at.unwrap_or(0) as f32
    };
    let flow = Flow::of(ui.mats.get_untracked().flat.flow);
    let (head, tail) = (follow(row, flow.home()), follow(row, flow.tail()));
    shader(move || {
        let flat = ui.mats.get().flat;
        // The tail stays within a section and a half, and gets thinner the longer it is.
        let far = (tail.get() - head.get()).clamp(-1.5, 1.5);
        let thin = 1.0 - 0.35 * far.abs().min(1.0);
        let [x, y, w, h] = at(head.get() + far);
        FLAT.params(FlatParams {
            head: at(head.get()),
            tail: [x, y, w * thin, h * thin],
            // At rest the two are one, and exactly as big as the section.
            shape: [radius, flat.merge_distance * 0.45 * far.abs().min(1.0)],
            feather: flat.feather(),
            color: shade(),
        })
    })
    .absolute()
    .pointer_events_none()
}

/// Where the section `n`, also between two of them, is in the bar at the top: its left edge and its
/// width.
fn segment(n: f32) -> (f32, f32) {
    let i = (n.floor().max(0.0) as usize).min(SEGMENTS.len() - 2);
    let t = n - i as f32;
    let left = |i: usize| TAB_INSET + SEGMENTS[..i].iter().sum::<f32>();
    (
        mix(left(i), left(i + 1), t),
        mix(SEGMENTS[i], SEGMENTS[i + 1], t),
    )
}

/// Where the bar at the top is in a window this wide, when it may reach as far as `free`: how far
/// left of the middle, and whether it has room there at all.
fn place(width: f32, free: f32) -> (f32, bool) {
    let middle = ((width - SECTIONS) * 0.5).round();
    let shift = (free - SECTIONS - middle).min(0.0);
    if middle + shift >= FIRST_AFTER_GLOBE {
        (shift, true)
    } else {
        // It leaves from where it is.
        (0.0, false)
    }
}

/// The sections at the top. They are in the middle, make way to the left for the search bar and for
/// what drops out of Edit, and are gone while even that isn't enough.
pub fn top(ui: Ui) -> Show {
    /// Room for the shadow.
    const PAD: f32 = 30.0;
    show(
        // They leave as the bar at the bottom comes.
        move || ui.size.get().0 >= 1.0 && ui.low.get() < 0.6,
        move || {
            let goal = memo(move || {
                let width = ui.size.get().0;
                let free = if ui.section.get() == Section::Timezones {
                    bar::free(width, ui.editing.get(), ui.seeking.get())
                } else {
                    f32::INFINITY
                };
                place(width, free)
            });
            let shift = follow(move || goal.get().0, Spring::from_ratio(420.0, 1.0));
            let there = follow(
                move || if goal.get().1 { 1.0 } else { 0.0 },
                Spring::from_ratio(520.0, 1.0),
            );
            let much = move || {
                there.get().clamp(0.0, 1.0) * (1.0 - 1.6 * ui.low.get()).clamp(0.0, 1.0)
            };
            let left = move || ((ui.size.get().0 - SECTIONS) * 0.5).round() + shift.get();
            let over_map = ink(ui, move || [left(), INSET, SECTIONS, CONTROL]);
            // Only Timezones has a map behind the bar, which may be dark in the light theme.
            let light = move || {
                if ui.section.get() == Section::Timezones {
                    over_map.get()
                } else {
                    ui.pal.get().dark
                }
            };
            let glass = water(ui, move || {
                let by = much();
                if by < 0.05 {
                    return Drops::default();
                }
                let (w, h) = (SECTIONS * 0.5, CONTROL * 0.5);
                let mut drops = Drops::one([PAD + w, PAD + h, w * by, h * by], light());
                drops.corner[0] = h;
                drops
            })
            .absolute()
            .left(-PAD)
            .top(-PAD)
            .w(SECTIONS + 2.0 * PAD)
            .h(CONTROL + 2.0 * PAD);
            let shade = move || {
                let p = ui.pal.get();
                // Nearly white where the words are dark, and only a little where they are light.
                let solid = if p.dark > 0.5 || light() > 0.5 { 0.14 } else { 0.92 };
                Color::WHITE.with_alpha(solid * much())
            };
            let mut row = div()
                .absolute()
                .inset(0.0)
                .on_pointer_down(|e| e.stop_propagation())
                .dyn_style(move |s| {
                    let by = much();
                    if by <= 0.01 {
                        return s.hidden();
                    }
                    let s = s.opacity(by);
                    if goal.get().1 {
                        s.pointer_events_auto()
                    } else {
                        s.pointer_events_none()
                    }
                })
                .access(|a| a.role(Role::TabList).label("Sections"));
            for (n, s) in Section::ALL.into_iter().enumerate() {
                row = row.child(name(ui, s, n, light));
            }
            div()
                .absolute()
                .top(INSET)
                .w(SECTIONS)
                .h(CONTROL)
                .pointer_events_none()
                .dyn_style(move |s| s.left(left()))
                .child(glass)
                .child(
                    selected(ui, CONTROL * 0.5 - TAB_INSET, shade, |n| {
                        let (x, w) = segment(n);
                        [x + w * 0.5, CONTROL * 0.5, w * 0.5, CONTROL * 0.5 - TAB_INSET]
                    })
                    .inset(0.0),
                )
                .child(row)
        },
    )
}

/// The name of a section in the bar at the top.
fn name(ui: Ui, s: Section, n: usize, light: impl Fn() -> f32 + Copy + 'static) -> Div {
    let i = Interaction::new();
    let on = memo(move || ui.section.get() == s);
    let (x, w) = segment(n as f32);
    let under = div()
        .absolute()
        .left(0.0)
        .right(0.0)
        .top(TAB_INSET)
        .bottom(TAB_INSET)
        .rounded(CONTROL * 0.5 - TAB_INSET)
        .pointer_events_none()
        .dyn_style(move |st| {
            let hover = i.hovered() && !on.get();
            st.bg(theme::ink(light()).with_alpha(if hover { 0.08 } else { 0.0 }))
        });
    let b = div()
        .absolute()
        .left(x)
        .top(0.0)
        .w(w)
        .h(CONTROL)
        .rounded(CONTROL * 0.5)
        .flex()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .text_size(TEXT)
        .interaction(i)
        .dyn_style(move |st| {
            st.text_color(theme::ink(light())).font_weight(if on.get() {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
        })
        .child(under)
        .child(s.name())
        .access(move |a| {
            a.role(Role::Tab)
                .label(s.name())
                .selected(on.get())
        })
        .on_click(move |_| ui.section.set(s));
    press(ui, b)
}

/// The icon of a section, filled in the system colour while it is the selected one.
fn sign(s: Section, size: f32, on: Memo<bool>, accent: impl Fn() -> Color + 'static) -> Div {
    icon(symbol(s), size)
        .transition(Transition::ms(200))
        .dyn_style(move |st| {
            let st = st.font_axis(b"FILL", if on.get() { 1.0 } else { 0.0 });
            if on.get() { st.text_color(accent()) } else { st }
        })
}

/// The bar is over the main section, so in the dark the shade of that would hardly show on it.
fn on_bar(p: &Palette) -> Color {
    p.ground.mix(p.raised, p.dark)
}

/// How wide a section is in the bar at the bottom of a window this wide.
fn tab_width(window: f32) -> f32 {
    let room = window - 2.0 * (INSET + TAB_INSET);
    (room / Section::ALL.len() as f32).clamp(1.0, TAB)
}

/// The sections in a narrow window: a bar of frosted glass at the bottom, over the main section. It
/// has their icons and not their names.
pub fn bottom(ui: Ui) -> Show {
    /// Room for the shadow.
    const PAD: f32 = 28.0;
    show(
        move || ui.low.get() > 0.002,
        move || {
            let tab = memo(move || tab_width(ui.size.get().0));
            let wide = move || tab.get() * Section::ALL.len() as f32 + 2.0 * TAB_INSET;
            let mut row = div()
                .absolute()
                .left(PAD + TAB_INSET)
                .top(PAD + TAB_INSET)
                .h(TABS - 2.0 * TAB_INSET)
                .flex()
                .pointer_events_auto()
                .on_pointer_down(|e| e.stop_propagation())
                .access(|a| a.role(Role::TabList).label("Sections"));
            for s in Section::ALL {
                row = row.child(tab_of(ui, s, tab));
            }
            div()
                .absolute()
                .h(TABS + 2.0 * PAD)
                .pointer_events_none()
                .dyn_style(move |s| {
                    let gone = (1.0 - ui.low.get()) * (TABS + INSET + PAD);
                    s.left((ui.size.get().0 - wide()) * 0.5 - PAD)
                        .bottom(INSET - PAD - gone)
                        .w(wide() + 2.0 * PAD)
                })
                .child(
                    frosted(ui, move || {
                        let (w, h) = (wide() * 0.5, TABS * 0.5);
                        [PAD + w, PAD + h, w, h]
                    })
                    .absolute()
                    .inset(0.0),
                )
                .child(
                    selected(ui, TABS * 0.5 - TAB_INSET, move || on_bar(&ui.pal.get()), move |n| {
                        let half = tab.get() * 0.5;
                        let x = PAD + TAB_INSET + n * tab.get() + half;
                        [x, PAD + TABS * 0.5, half, TABS * 0.5 - TAB_INSET]
                    })
                    .inset(0.0),
                )
                .child(row)
        },
    )
}

fn tab_of(ui: Ui, s: Section, wide: Memo<f32>) -> Div {
    let i = Interaction::new();
    let on = memo(move || ui.section.get() == s);
    let b = div()
        .h(TABS - 2.0 * TAB_INSET)
        .rounded(TABS * 0.5 - TAB_INSET)
        .flex()
        .items_center()
        .justify_center()
        .interaction(i)
        .dyn_style(move |st| {
            let hover = i.hovered() && !on.get();
            st.w(wide.get())
                .bg(ui.pal.get().ink.with_alpha(if hover { 0.08 } else { 0.0 }))
        })
        .child(sign(s, TAB_GLYPH, on, move || ui.pal.get().accent))
        .access(move |a| {
            a.role(Role::Tab)
                .label(s.name())
                .selected(on.get())
        })
        .on_click(move |_| ui.section.set(s));
    press(ui, b)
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
    use crate::metrics::{NARROW, TEXT};
    use anti_webui::core::svg::measure_text;

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&FLAT).unwrap();
    }

    #[test]
    fn all_sections_fit_into_the_bar_at_the_bottom() {
        for window in [200.0, 250.0, 314.0, 360.0, 420.0, 679.0] {
            let bar = tab_width(window) * Section::ALL.len() as f32 + 2.0 * TAB_INSET;
            assert!(bar <= window - 2.0 * INSET + 0.01, "{window} {bar}");
        }
    }

    #[test]
    fn the_sections_fill_the_bar_at_the_top() {
        for (n, s) in Section::ALL.into_iter().enumerate() {
            let (x, w) = segment(n as f32);
            let style = Style::default()
                .font_family(crate::ui::FONT)
                .text_size(TEXT)
                .font_weight(FontWeight::SEMIBOLD);
            assert!(measure_text(s.name(), &style).0 + 8.0 <= w, "{}", s.name());
            let end = if n == 4 { SECTIONS - TAB_INSET } else { segment(n as f32 + 1.0).0 };
            assert!((x + w - end).abs() < 0.01, "{}", s.name());
        }
    }

    #[test]
    fn the_sections_are_in_the_middle_and_make_way() {
        // At rest they are in the middle of every window that has them at the top.
        for width in [NARROW, 760.0, 900.0, 1120.0, 1600.0] {
            let (shift, fits) = place(width, bar::free(width, false, false));
            assert!(fits && shift == 0.0, "{width} {shift}");
        }
        // For the parts of Edit they move left where they have to, and leave where that isn't enough.
        assert_eq!(place(1120.0, bar::free(1120.0, true, false)), (0.0, true));
        let (shift, fits) = place(900.0, bar::free(900.0, true, false));
        assert!(fits && shift < 0.0, "{shift}");
        assert_eq!(place(760.0, bar::free(760.0, true, false)), (0.0, false));
        // And for the open search bar.
        let (shift, fits) = place(1120.0, bar::free(1120.0, false, true));
        assert!(fits && shift < 0.0, "{shift}");
        assert_eq!(place(900.0, bar::free(900.0, false, true)), (0.0, false));
        // Down to these widths there is room for them.
        for (least, editing, seeking) in [(871.0, true, false), (1027.0, false, true)] {
            assert!(place(least, bar::free(least, editing, seeking)).1, "{least}");
            assert!(!place(least - 2.0, bar::free(least - 2.0, editing, seeking)).1, "{least}");
        }
    }
}
