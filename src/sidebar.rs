//! The sidebar: the sections, the window buttons and the way to put it away. Put away it is gone,
//! and its button is one more piece of water glass next to the window buttons.

use crate::controls::{PIECES, icon, press, swell, water};
use crate::material::Flow;
use crate::metrics::{
    AFTER_LIGHTS, CONTROL, GLYPH, INSET, LIGHT, LIGHT_GAP, LIGHT_INSET, ROW, ROW_INSET, ROW_RADIUS,
    ROW_TEXT, SIDEBAR, TOOLBAR,
};
use crate::theme;
use crate::ui::{Section, Ui};
use crate::world::ink;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::{self as icons, Symbol};

const FIRST: f32 = TOOLBAR + 4.0;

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

/// The selected section, in the flat colour. On its way to another it stretches a little.
fn selected(ui: Ui) -> Div {
    let row = move || {
        let at = Section::ALL.iter().position(|s| *s == ui.section.get());
        at.unwrap_or(0) as f32
    };
    let flow = Flow::of(ui.mats.get_untracked().flat.flow);
    let (head, tail) = (follow(row, flow.home()), follow(row, flow.tail()));
    shader(move || {
        let flat = ui.mats.get().flat;
        let half = SIDEBAR * 0.5 - ROW_INSET;
        let at = |row: f32| FIRST + (row + 0.5) * ROW;
        // The tail stays within a row and a half, and gets thinner the longer it is.
        let far = (tail.get() - head.get()).clamp(-1.5, 1.5);
        let thin = 1.0 - 0.35 * far.abs().min(1.0);
        FLAT.params(FlatParams {
            head: [SIDEBAR * 0.5, at(head.get()), half, ROW * 0.5],
            tail: [
                SIDEBAR * 0.5,
                at(head.get() + far),
                half * thin,
                ROW * 0.5 * thin,
            ],
            shape: [ROW_RADIUS, flat.merge_distance * 0.45],
            feather: flat.feather(),
            color: ui.pal.get().ground,
        })
    })
    .absolute()
    .left(0.0)
    .top(0.0)
    .w(SIDEBAR)
    .h(FIRST + Section::ALL.len() as f32 * ROW + 20.0)
    .pointer_events_none()
}

fn item(ui: Ui, n: usize, s: Section) -> Div {
    let i = Interaction::new();
    let on = memo(move || ui.section.get() == s);
    let b = div()
        .absolute()
        .left(ROW_INSET)
        .top(FIRST + n as f32 * ROW)
        .w(SIDEBAR - 2.0 * ROW_INSET)
        .h(ROW)
        .rounded(ROW_RADIUS)
        .px(8.0_f32)
        .gap(7.0_f32)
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
        .child(
            icon(symbol(s), 18.0)
                .transition(Transition::ms(200))
                .dyn_style(move |st| {
                    let p = ui.pal.get();
                    let filled = if on.get() { 1.0 } else { 0.0 };
                    let st = st.font_axis(b"FILL", filled);
                    if on.get() { st.text_color(p.accent) } else { st }
                }),
        )
        .child(s.name())
        .access(move |a| {
            a.role(Role::Tab)
                .label(s.name())
                .selected(on.get())
        })
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| {
            ui.section.set(s);
            // It covers the main section there, which is what was asked for.
            if untrack(|| ui.narrow.get()) {
                ui.show_sidebar(false);
            }
        });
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
        .child(selected(ui));
    for (n, s) in Section::ALL.into_iter().enumerate() {
        bar = bar.child(item(ui, n, s));
    }
    bar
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
/// on the frosted glass, and becomes water glass where the main section takes its place.
pub fn chrome(ui: Ui) -> Div {
    const PAD: f32 = 30.0;
    let i = Interaction::new();
    let by = swell(ui, i);
    let left = move || {
        let t = ui.away();
        (SIDEBAR - INSET - CONTROL) * (1.0 - t) + AFTER_LIGHTS * t
    };
    let light = ink(ui, move || [left() - ui.side.get(), INSET, CONTROL, CONTROL]);
    let glass = water(ui, move || {
        let out = ((ui.away() - 0.35) / 0.65).clamp(0.0, 1.0);
        let half = (CONTROL * 0.5 + by.get()) * out;
        let mut pieces = [[0.0; 4]; PIECES];
        let middle = PAD + CONTROL * 0.5;
        pieces[0] = [middle, middle, half, half];
        (pieces, [light.get(); PIECES], 0.0)
    })
    .absolute()
    .top(INSET - PAD)
    .size(CONTROL + 2.0 * PAD)
    .dyn_style(move |s| {
        if ui.away() <= 0.35 {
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
            s.left(left()).text_color(words).bg(words.with_alpha(hover))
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
        .on_click(move |_| ui.show_sidebar(!ui.shown.get_untracked()));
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
#[test]
fn the_shader_is_valid() {
    anti_webui::wgpu::check_shader(&FLAT).unwrap();
}
