//! The sidebar: the window buttons, the way to fold it, and the sections. The section that is
//! selected is a part of the main section that reaches into the glass.

use crate::controls::{icon, press};
use crate::material::Flow;
use crate::ui::{RAIL, SIDE, Section, Ui};
use anti_webui::prelude::*;
use anti_webui_symbols_outlined::{self as icons, Symbol};
use std::time::Duration;

pub const ITEM: f32 = 44.0;
const PITCH: f32 = 50.0;
const FIRST: f32 = 96.0;
/// Where the folding button goes when there is no room for it next to the window buttons.
const FOLDED_FIRST: f32 = 136.0;
const EDGE: f32 = 14.0;
/// The middle of the window buttons, on a line with the controls of the main section.
const TOP: f32 = 44.0;

fn symbol(s: Section) -> &'static Symbol {
    match s {
        Section::Timezones => icons::SCHEDULE,
        Section::Alarm => icons::ALARM,
        Section::Stopwatch => icons::TIMER,
        Section::Timer => icons::HOURGLASS_BOTTOM,
        Section::Pomodoro => icons::NUTRITION,
    }
}

/// 0 when the sidebar is unfolded and 1 when it is folded.
fn folding(ui: Ui) -> f32 {
    ((SIDE - ui.side.get()) / (SIDE - RAIL)).clamp(0.0, 1.0)
}

fn first(ui: Ui) -> f32 {
    FIRST + (FOLDED_FIRST - FIRST) * folding(ui)
}

/// The selected part. On its way to another section it lets go of the main section, and runs
/// together with it again where it arrives.
#[derive(Clone, Copy)]
pub struct Tab {
    ui: Ui,
    row: Animated<f32>,
    tail: Animated<f32>,
    /// 1 when it is a part of the main section, 0 when it has let go.
    joined: Animated<f32>,
}

impl Tab {
    pub fn new(ui: Ui) -> Self {
        let row = move || {
            let at = Section::ALL.iter().position(|s| *s == ui.section.get());
            at.unwrap_or(0) as f32
        };
        let flow = Flow::of(ui.mats.get_untracked().flat.flow);
        let tab = Self {
            ui,
            row: follow(row, flow.home()),
            tail: follow(row, Spring::from_ratio(260.0, 1.0)),
            joined: animated(1.0),
        };
        let started = signal(false);
        effect(move || {
            ui.section.get();
            if !started.get_untracked() {
                started.set(true);
                return;
            }
            tab.joined.to(0.0, Transition::ms(110).ease_out());
            set_timeout(Duration::from_millis(210), move || {
                tab.joined.spring_to(1.0, flow.home());
            });
        });
        tab
    }

    /// The tab and its tail, as the middle and half the size.
    pub fn pieces(&self, side: f32) -> ([f32; 4], [f32; 4]) {
        let top = first(self.ui);
        // Joined it goes on under the main section, let go it ends before it.
        let right = side - 14.0 + 44.0 * self.joined.get();
        let half = (right - EDGE) * 0.5;
        let at = |row: f32| top + row * PITCH + ITEM * 0.5;
        let (row, tail) = (self.row.get(), self.tail.get());
        // The tail stays within a row and a half, and gets thinner the longer it is.
        let far = (tail - row).clamp(-1.5, 1.5);
        let thin = 1.0 - 0.35 * far.abs().min(1.0);
        (
            [EDGE + half, at(row), half, ITEM * 0.5],
            [
                EDGE + half,
                at(row + far),
                half * thin,
                ITEM * 0.5 * thin,
            ],
        )
    }
}

/// Close, minimize and maximize, as ShojiWM's own frames have them.
fn window_buttons(ui: Ui) -> Div {
    let hovered = signal(false);
    let dot = move |colour: u32, glyph: &'static Symbol, name: &'static str, act: fn()| {
        let b = div()
            .size(12.5)
            .rounded(6.25_f32)
            .flex()
            .items_center()
            .justify_center()
            .text_color(rgba(0x000000a8))
            .dyn_style(move |s| {
                if window_active() || hovered.get() {
                    s.bg(rgb(colour))
                } else {
                    s.bg(ui.pal.get().muted.with_alpha(0.45))
                }
            })
            .child(
                icon(glyph, 9.5)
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
        .top(TOP - 14.0)
        .h(28.0)
        .flex()
        .items_center()
        .gap(7.5_f32)
        .on_hover(move |h| hovered.set(h))
        .dyn_style(move |s| s.left(26.0 - 12.5 * folding(ui)))
        .child(dot(0xff5f57, icons::CLOSE, "Close", request_close_window))
        .child(dot(0xfebc2e, icons::REMOVE, "Minimize", minimize_window))
        .child(dot(
            0x28c840,
            icons::OPEN_IN_FULL,
            "Maximize",
            toggle_window_maximized,
        ))
}

fn fold_button(ui: Ui) -> Div {
    let i = Interaction::new();
    let b = div()
        .absolute()
        .size(36.0)
        .rounded(18.0_f32)
        .flex()
        .items_center()
        .justify_center()
        .interaction(i)
        .dyn_style(move |s| {
            let (t, p) = (folding(ui), ui.pal.get());
            let hover = if i.hovered() { 0.1 } else { 0.0 };
            s.left((ui.side.get() - 52.0) * (1.0 - t) + (RAIL - 36.0) * 0.5 * t)
                .top(TOP - 18.0 + 44.0 * t)
                .bg(p.ink.with_alpha(hover))
        })
        .child(icon(icons::DOCK_TO_RIGHT, 21.0))
        .access(move |a| {
            a.role(Role::Button).label(if ui.folded.get() {
                "Unfold the sidebar"
            } else {
                "Fold the sidebar"
            })
        })
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| ui.fold(!ui.folded.get_untracked()));
    press(ui, b)
}

fn item(ui: Ui, n: usize, s: Section) -> Div {
    let i = Interaction::new();
    let on = memo(move || ui.section.get() == s);
    let b = div()
        .absolute()
        .left(EDGE)
        .h(ITEM)
        .rounded(ITEM * 0.5)
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(15.0_f32)
        .interaction(i)
        .dyn_style(move |st| {
            let p = ui.pal.get();
            let hover = i.hovered() && !on.get();
            st.top(first(ui) + n as f32 * PITCH)
                .w(ui.side.get() - 2.0 * EDGE)
                .bg(p.ink.with_alpha(if hover { 0.07 } else { 0.0 }))
                .font_weight(if on.get() {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
        })
        .child(
            icon(symbol(s), 22.0)
                .ml(15.0)
                .transition(Transition::ms(200))
                .dyn_style(move |st| {
                    let p = ui.pal.get();
                    let filled = if on.get() { 1.0 } else { 0.0 };
                    let st = st.font_axis(b"FILL", filled);
                    if on.get() { st.text_color(p.accent) } else { st }
                }),
        )
        .child(
            text(s.name())
                .ml(13.0)
                .dyn_style(move |st| st.opacity((1.0 - folding(ui) * 2.5).max(0.0))),
        )
        .access(move |a| {
            a.role(Role::Tab)
                .label(s.name())
                .selected(on.get())
        })
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| ui.section.set(s));
    press(ui, b)
}

pub fn sidebar(ui: Ui) -> Div {
    let mut bar = div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .bottom(0.0)
        .overflow_hidden()
        .dyn_style(move |s| s.w(ui.side.get()))
        .on_pointer_down(|e| match e.button {
            Some(PointerButton::Primary) if e.click_count == 2 => toggle_window_maximized(),
            Some(PointerButton::Primary) => start_window_move(),
            Some(PointerButton::Secondary) => show_window_menu(),
            _ => {}
        })
        .child(window_buttons(ui))
        .child(fold_button(ui));
    for (n, s) in Section::ALL.into_iter().enumerate() {
        bar = bar.child(item(ui, n, s));
    }
    bar
}
