//! The sidebar: the sections, the window buttons and the way to put it away. In a narrow window the
//! sections are a bar at the bottom, which is always there.

use crate::controls::{PIECES, frosted, icon, press, swell, water};
use crate::material::Flow;
use crate::metrics::{
    AFTER_LIGHTS, CONTROL, GLYPH, INSET, LIGHT, LIGHT_GAP, LIGHT_INSET, ROW, ROW_GAP, ROW_TEXT,
    SIDEBAR, TAB, TAB_GLYPH, TAB_INSET, TAB_TEXT, TABS, TOOLBAR,
};
use crate::theme::{self, Palette};
use crate::ui::{Section, Ui};
use crate::world::ink;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::{self as icons, Symbol};

const FIRST: f32 = TOOLBAR + 4.0;
/// From one section to the next.
const PITCH: f32 = ROW + ROW_GAP;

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
    shade: fn(&Palette) -> Color,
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
        // The tail stays within a row and a half, and gets thinner the longer it is.
        let far = (tail.get() - head.get()).clamp(-1.5, 1.5);
        let thin = 1.0 - 0.35 * far.abs().min(1.0);
        let [x, y, w, h] = at(head.get() + far);
        FLAT.params(FlatParams {
            head: at(head.get()),
            tail: [x, y, w * thin, h * thin],
            // At rest the two are one, and exactly as big as the section.
            shape: [radius, flat.merge_distance * 0.45 * far.abs().min(1.0)],
            feather: flat.feather(),
            color: shade(&ui.pal.get()),
        })
    })
    .absolute()
    .pointer_events_none()
}

/// The icon of a section, filled in the system colour while it is the selected one.
fn sign(ui: Ui, s: Section, size: f32, on: Memo<bool>) -> Div {
    icon(symbol(s), size)
        .transition(Transition::ms(200))
        .dyn_style(move |st| {
            let p = ui.pal.get();
            let st = st.font_axis(b"FILL", if on.get() { 1.0 } else { 0.0 });
            if on.get() { st.text_color(p.accent) } else { st }
        })
}

fn item(ui: Ui, n: usize, s: Section) -> Div {
    let i = Interaction::new();
    let on = memo(move || ui.section.get() == s);
    let b = div()
        .absolute()
        .left(INSET)
        .top(FIRST + n as f32 * PITCH)
        .w(SIDEBAR - 2.0 * INSET)
        .h(ROW)
        .rounded(ROW * 0.5)
        // The icons start where the window buttons do.
        .px(LIGHT_INSET - INSET)
        .gap(9.0_f32)
        .flex()
        .items_center()
        .whitespace_nowrap()
        .text_size(ROW_TEXT)
        .interaction(i)
        .dyn_style(move |st| {
            let hover = i.hovered() && !on.get();
            st.bg(ui.pal.get().ink.with_alpha(if hover { 0.08 } else { 0.0 }))
                .font_weight(if on.get() {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
        })
        .child(sign(ui, s, GLYPH, on))
        .child(s.name())
        .access(move |a| {
            a.role(Role::Tab)
                .label(s.name())
                .selected(on.get())
        })
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| ui.section.set(s));
    press(ui, b)
}

/// The sections, on the glass. They leave with it to the left.
pub fn sidebar(ui: Ui) -> Div {
    let mut bar = div()
        .absolute()
        .top(0.0)
        .bottom(0.0)
        .w(SIDEBAR)
        .overflow_hidden()
        .dyn_style(move |s| {
            let side = ui.side.get();
            if side < 0.5 {
                s.hidden()
            } else {
                s.left(side - SIDEBAR)
            }
        })
        .on_pointer_down(move_window)
        .child(
            selected(ui, ROW * 0.5, |p| p.ground, |row| {
                let middle = FIRST + row * PITCH + ROW * 0.5;
                [SIDEBAR * 0.5, middle, SIDEBAR * 0.5 - INSET, ROW * 0.5]
            })
            .left(0.0)
            .top(0.0)
            .w(SIDEBAR)
            .h(FIRST + Section::ALL.len() as f32 * PITCH + 20.0),
        );
    for (n, s) in Section::ALL.into_iter().enumerate() {
        bar = bar.child(item(ui, n, s));
    }
    bar
}

/// How wide a section is in the bar at the bottom of a window this wide.
fn tab_width(window: f32) -> f32 {
    let room = window - 2.0 * (INSET + TAB_INSET);
    (room / Section::ALL.len() as f32).clamp(1.0, TAB)
}

/// Whether the longest name of a section fits into that.
fn has_names(tab: f32) -> bool {
    tab >= 58.0
}

/// The sections in a narrow window: a bar of frosted glass at the bottom, over the main section.
pub fn tabs(ui: Ui) -> Show {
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
                    // The bar is over the main section, so in the dark the shade of that would
                    // hardly show on it.
                    selected(ui, TABS * 0.5 - TAB_INSET, |p| p.ground.mix(p.raised, p.dark), move |n| {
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
        .flex_col()
        .items_center()
        .justify_center()
        .gap(1.0_f32)
        .whitespace_nowrap()
        .text_size(TAB_TEXT)
        .interaction(i)
        .dyn_style(move |st| {
            let hover = i.hovered() && !on.get();
            st.w(wide.get())
                .bg(ui.pal.get().ink.with_alpha(if hover { 0.08 } else { 0.0 }))
                .font_weight(if on.get() {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
        })
        .child(sign(ui, s, TAB_GLYPH, on))
        .child(div().child(s.name()).dyn_style(move |st| {
            if has_names(wide.get()) { st } else { st.hidden() }
        }))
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
fn window_buttons(ui: Ui) -> Div {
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

/// The window buttons and the button of the sidebar, over everything else. That one is a plain icon
/// on the frosted glass, and becomes water glass where the main section takes its place. It is gone
/// while the sidebar is a bar at the bottom, as that can't be put away.
pub fn chrome(ui: Ui) -> Div {
    const PAD: f32 = 30.0;
    let i = Interaction::new();
    let by = swell(ui, i);
    let left = move || {
        let t = ui.away();
        (SIDEBAR - INSET - CONTROL) * (1.0 - t) + AFTER_LIGHTS * t
    };
    // How much of it is there.
    let much = move || (1.0 - 1.6 * ui.low.get()).clamp(0.0, 1.0);
    let light = ink(ui, move || [left() - ui.side.get(), INSET, CONTROL, CONTROL]);
    let glass = water(ui, move || {
        let out = ((ui.away() - 0.35) / 0.65).clamp(0.0, 1.0);
        let half = (CONTROL * 0.5 + by.get()) * out * much();
        let mut pieces = [[0.0; 4]; PIECES];
        let middle = PAD + CONTROL * 0.5;
        pieces[0] = [middle, middle, half, half];
        (pieces, [light.get(); PIECES], 0.0)
    })
    .absolute()
    .top(INSET - PAD)
    .size(CONTROL + 2.0 * PAD)
    .dyn_style(move |s| {
        if ui.away() <= 0.35 || much() <= 0.0 {
            s.hidden()
        } else {
            s.left(left() - PAD)
        }
    });
    let button = div()
        .absolute()
        .top(INSET)
        .size(CONTROL)
        .rounded(CONTROL * 0.5)
        .flex()
        .items_center()
        .justify_center()
        .interaction(i)
        .dyn_style(move |s| {
            let words = ui.pal.get().ink.mix(theme::ink(light.get()), ui.away());
            let hover = if i.hovered() { 0.08 } else { 0.0 };
            if ui.narrow.get() && much() <= 0.0 {
                return s.hidden();
            }
            s.left(left())
                .opacity(much())
                .text_color(words)
                .bg(words.with_alpha(hover))
        })
        .child(icon(icons::DOCK_TO_RIGHT, GLYPH))
        .access(move |a| {
            a.role(Role::Button).label(if ui.shown.get() {
                "Hide the sidebar"
            } else {
                "Show the sidebar"
            })
        })
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| ui.toggle_sidebar());
    div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .right(0.0)
        .h(TOOLBAR + PAD)
        .pointer_events_none()
        .child(glass)
        .child(window_buttons(ui).pointer_events_auto())
        .child(press(ui, button).pointer_events_auto())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&FLAT).unwrap();
    }

    #[test]
    fn all_sections_fit_into_the_bar_at_the_bottom() {
        for window in [200.0, 250.0, 314.0, 360.0, 420.0, 639.0] {
            let bar = tab_width(window) * Section::ALL.len() as f32 + 2.0 * TAB_INSET;
            assert!(bar <= window - 2.0 * INSET + 0.01, "{window} {bar}");
            assert_eq!(has_names(tab_width(window)), window >= 314.0, "{window}");
        }
    }
}
