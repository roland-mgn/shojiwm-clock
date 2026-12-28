//! A window to try the toggle and the slider of `lens` in: `shojiwm-clock --controls`. They are in both
//! sizes, on solid cards and on a panel that the desktop shows through.

use crate::controls::icon;
use crate::lens::{COMPACT, REGULAR, slider, toggle};
use crate::material::Materials;
use crate::shoji::{Frost, News, Shoji};
use crate::theme::{Palette, Scheme};
use crate::{tabs, ui};
use anti_webui::core::animation::set_timeout;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as symbols;
use std::time::Duration;

pub const SIZE: (i32, i32) = (560, 540);

fn row(pal: Memo<Palette>, k: f32, name: &'static str, first: bool) -> Div {
    div()
        .h(if k < 1.0 { 44.0 } else { 60.0 })
        .flex()
        .items_center()
        .gap(16.0_f32)
        .text_size(if k < 1.0 { 13.0_f32 } else { 15.0 })
        .border_t(if first { 0.0_f32 } else { 1.0 })
        .dyn_style(move |s| s.border_color(pal.get().ink.with_alpha(0.09)))
        .child(div().w(116.0).flex_none().child(name))
}

fn switch(pal: Memo<Palette>, k: f32, name: &'static str, on: bool) -> Div {
    let on = signal(on);
    row(pal, k, name, false)
        .justify_between()
        .child(toggle(pal, k, on).access(move |a| a.label(name)))
}

fn card(pal: Memo<Palette>, solid: f32) -> Div {
    div()
        .px(20.0_f32)
        .rounded(20.0_f32)
        .dyn_style(move |s| s.bg(pal.get().card.with_alpha(solid)))
}

pub fn root() -> Div {
    let mats = Materials::load();
    let scheme = signal(Scheme::default());
    let theme = follow(move || if scheme.get().dark { 1.0 } else { 0.0 }, Transition::ms(280).ease_in_out());
    let pal = memo(move || Palette::new(&mats, &scheme.get(), theme.get()));
    let shoji = Shoji::connect(move |news| {
        if let News::Scheme(s) = news {
            scheme.set(s);
        }
    });
    shoji.show(&Frost { width: 0.0, radius: 20.0, glass: mats.frosted, hue: None });

    let quiet = move |d: Div| d.dyn_style(move |s| s.text_color(pal.get().muted));
    let bar = move |k: f32, name: &'static str, value: Signal<f32>, marks: u32| {
        slider(pal, k, value, marks).flex_1().min_w(0.0).access(move |a| a.label(name))
    };
    let brightness = signal(0.46);
    // Moves by itself for so many seconds and ends, so that ANTIWEBUI_FRAME_STATS tells what it costs.
    if let Some(seconds) = std::env::var("SHOJIWM_CLOCK_BENCH").ok().and_then(|s| s.strip_prefix("controls:")?.parse().ok()) {
        fn go(value: Signal<f32>, n: u32) {
            set_timeout(Duration::from_millis(8), move || {
                value.set(0.5 + 0.4 * (n as f32 * 0.05).sin());
                go(value, n + 1);
            });
        }
        go(brightness, 0);
        set_timeout(Duration::from_secs(seconds), anti_webui::core::window::quit);
    }

    let regular = card(pal, 1.0)
        .child(row(pal, REGULAR, "Snooze", true).justify_between().child(toggle(pal, REGULAR, signal(true)).access(|a| a.label("Snooze"))))
        .child(
            row(pal, REGULAR, "Brightness", false)
                .child(quiet(icon(symbols::BRIGHTNESS_LOW, 22.0)))
                .child(bar(REGULAR, "Brightness", brightness, 0))
                .child(quiet(icon(symbols::BRIGHTNESS_HIGH, 24.0))),
        )
        .child(row(pal, REGULAR, "Text size", false).child(bar(REGULAR, "Text size", signal(0.5), 7)))
        .child(
            switch(pal, REGULAR, "Not available", true)
                .disabled(|| true)
                .opacity(0.4_f32),
        );
    let compact = card(pal, 1.0)
        .child(row(pal, COMPACT, "Night light", true).justify_between().child(toggle(pal, COMPACT, signal(false)).access(|a| a.label("Night light"))))
        .child(
            row(pal, COMPACT, "Alarm volume", false)
                .child(quiet(icon(symbols::VOLUME_MUTE, 20.0)))
                .child(bar(COMPACT, "Alarm volume", signal(0.7), 0))
                .child(quiet(icon(symbols::VOLUME_UP, 20.0))),
        );
    let clear = card(pal, 0.55)
        .child(row(pal, REGULAR, "Bluetooth", true).justify_between().child(toggle(pal, REGULAR, signal(false)).access(|a| a.label("Bluetooth"))))
        .child(row(pal, REGULAR, "Volume", false).child(bar(REGULAR, "Volume", signal(0.34), 0)));
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(16.0_f32)
        .font_family(ui::FONT)
        .font_weight(FontWeight::MEDIUM)
        .select_none()
        .dyn_style(move |s| s.text_color(pal.get().ink))
        .child(
            div()
                .p(16.0_f32)
                .pt(0.0_f32)
                .rounded(20.0_f32)
                .flex()
                .flex_col()
                .gap(16.0_f32)
                .dyn_style(move |s| s.bg(pal.get().ground))
                .child(div().h(16.0).on_pointer_down(tabs::move_window))
                .child(regular)
                .child(compact),
        )
        .child(clear.mx(16.0))
}
