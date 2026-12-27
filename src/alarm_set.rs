//! What is set of an alarm: in the middle of the ring, and in its row of the list when that is open.

use crate::alarm::{self, ROW};
use crate::alarms::{Alarm, DAYS, NAME, SOUNDS, Sound, clock, read_clock};
use crate::cards::{fit, name_text};
use crate::choose;
use crate::controls::{icon, press};
use crate::material::mix;
use crate::sound::Playing;
use crate::stopwatch::numbers;
use crate::time;
use crate::ui::{FONT, Ui};
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;
use std::time::Duration;

type One = Memo<Alarm>;

fn sized(size: f32, weight: u16) -> Style {
    Style::default().font_family(FONT).text_size(size).font_weight(FontWeight(weight))
}

/// A field without a frame of its own until the pointer or the keyboard is at it.
fn field(ui: Ui, node: NodeRef, value: Signal<String>, focused: Signal<bool>) -> TextInput {
    let hand = Interaction::new();
    text_input()
        .node_ref(node)
        .value(value)
        .interaction(hand)
        .border(0.0_f32)
        .py(0.0_f32)
        .on_pointer_down(|e| e.stop_propagation())
        .dyn_style(move |s| {
            let p = ui.pal.get();
            let under = match (focused.get(), hand.hovered()) {
                (true, _) => 0.09,
                (_, true) => 0.05,
                _ => 0.0,
            };
            s.bg(p.ink.with_alpha(under)).caret_color(p.accent).selection_color(p.accent.with_alpha(0.35))
        })
}

/// The name of an alarm. Typing changes it at once.
fn name_field(ui: Ui, id: u64, alarm: One) -> TextInput {
    let all = ui.alarms;
    let (node, focused) = (node_ref(), signal(false));
    let typed = signal(untrack(|| alarm.with(|a| a.name.clone())));
    effect(move || {
        let name = typed.get();
        untrack(|| {
            let name: String = name.trim().chars().take(NAME).collect();
            if alarm.with(|a| a.name != name) {
                all.change(id, |a, _| a.name = name);
            }
        });
    });
    if all.naming.get_untracked() {
        all.naming.set(false);
        set_timeout(Duration::from_millis(1), move || node.focus());
    }
    field(ui, node, typed, focused)
        .placeholder("Name it")
        .access(|a| a.label("Name of the alarm"))
        .on_focus_change(move |on| focused.set(on))
        .on_key_down(move |e| {
            if e.key == Key::Named(NamedKey::Enter) {
                all.close();
                e.prevent_default();
                e.stop_propagation();
            }
        })
}

/// The time of an alarm: typed, or by the wheel and the arrow keys a minute at a time.
fn time_field(ui: Ui, id: u64, alarm: One) -> TextInput {
    let all = ui.alarms;
    let (node, focused) = (node_ref(), signal(false));
    let time = memo(move || alarm.with(|a| a.time));
    let typed = signal(clock(untrack(|| time.get())));
    effect(move || typed.set_if_changed(clock(time.get())));
    let by = move |by: i16| {
        all.change(id, |a, now| a.set_time(a.time + by, now));
    };
    let left = std::cell::Cell::new(0.0_f32);
    field(ui, node, typed, focused)
        .access(|a| a.label("Time of the alarm"))
        .on_focus_change(move |on| {
            focused.set(on);
            let now = clock(untrack(|| time.get()));
            if on {
                // Typing takes the place of the old one.
                set_timeout(Duration::from_millis(1), move || node.set_text(&now, (0, now.len())));
                return;
            }
            let text = typed.get_untracked();
            let text = text.trim();
            let short = text.len() == 3 && text.bytes().all(|b| b.is_ascii_digit());
            let new = if short { read_clock(&format!("0{text}")) } else { read_clock(text) };
            match new {
                Some(t) if t != untrack(|| time.get()) => all.change(id, |a, now| a.set_time(t, now)),
                _ => typed.set_if_changed(now),
            }
        })
        .on_scroll(move |e| {
            e.stop_propagation();
            // A notch of a wheel is a minute.
            let at = left.get() - e.delta_y / window_scale().as_f32() / 40.0;
            left.set(at.fract());
            if at.trunc() != 0.0 {
                by(at.trunc() as i16);
            }
        })
        .on_key_down(move |e| {
            match e.key {
                Key::Named(NamedKey::ArrowUp) => by(1),
                Key::Named(NamedKey::ArrowDown) => by(-1),
                Key::Named(NamedKey::Enter) => node.blur(),
                _ => return,
            }
            e.prevent_default();
            e.stop_propagation();
        })
}

/// "Rings in 50 min, once".
fn sum(ui: Ui, alarm: One) -> Memo<String> {
    memo(move || {
        ui.minute.get();
        alarm.with(|a| {
            let (says, days) = (a.says(alarm::now(), &time::here()), a.repeats());
            let when = match a.on {
                true if a.again.is_some() => return format!("S{}", &says[1..]),
                true => format!("Rings {says}"),
                false => says,
            };
            // Capitals only for the names of the days.
            let small = ["Once", "Every", "Weekdays", "Weekends"].iter().any(|w| days.starts_with(w));
            let days = if small { days[..1].to_lowercase() + &days[1..] } else { days };
            format!("{when}, {days}")
        })
    })
}

/// A flat button with words, in the system colour or not.
fn button(ui: Ui, says: impl Fn() -> String + Copy + 'static, main: bool, act: impl Fn() + 'static) -> Div {
    let hand = Interaction::new();
    let b = div()
        .h(36.0)
        .px(14.0_f32)
        .min_w(80.0)
        .rounded(18.0_f32)
        .flex()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .text_size(13.0_f32)
        .font_weight(FontWeight::SEMIBOLD)
        .interaction(hand)
        .dyn_style(move |s| {
            let p = ui.pal.get();
            if main {
                let over = if hand.hovered() { 0.25 } else { 0.0 };
                s.bg(p.accent.mix(p.ink, over)).text_color(p.ground)
            } else {
                s.bg(p.ink.with_alpha(if hand.hovered() { 0.17 } else { 0.08 }))
            }
        })
        .child(text(says))
        .access(move |a| a.role(Role::Button).label(says()))
        .on_click(move |_| act());
    press(ui, b)
}

/// The days it rings on.
fn days(ui: Ui, id: u64, alarm: One) -> Div {
    let all = ui.alarms;
    let mut row = div().flex().gap(6.0_f32);
    for (n, day) in DAYS.iter().enumerate() {
        let on = memo(move || alarm.with(|a| a.days[n]));
        let hand = Interaction::new();
        let much = follow(move || if on.get() { 1.0_f32 } else { 0.0 }, Transition::ms(200).ease_out());
        let b = div()
            .size(36.0)
            .rounded(18.0_f32)
            .flex()
            .items_center()
            .justify_center()
            .text_size(13.0_f32)
            .font_weight(FontWeight::SEMIBOLD)
            .interaction(hand)
            .dyn_style(move |s| {
                let (p, t) = (ui.pal.get(), much.get());
                let under = p.ink.with_alpha(if hand.hovered() { 0.17 } else { 0.08 });
                s.bg(under.mix(p.accent, t)).text_color(p.ink.mix(p.ground, t))
            })
            .child(&day[..1])
            .access(move |a| a.role(Role::Checkbox).label(*day).checked(on.get()))
            .on_click(move |_| all.change(id, |a, now| a.toggle_day(n, now)));
        row = row.child(press(ui, b));
    }
    row
}

/// A line that something is set in.
fn line() -> Div {
    div()
        .w_full()
        .h(40.0)
        .pl(14.0_f32)
        .pr(6.0_f32)
        .rounded(20.0_f32)
        .flex()
        .items_center()
        .justify_between()
        .whitespace_nowrap()
        .text_size(15.0_f32)
        .font_weight(FontWeight::SEMIBOLD)
}

fn switch(ui: Ui, on: Memo<bool>, says: &'static str, act: impl Fn() + 'static) -> Div {
    let hand = Interaction::new();
    let slide = follow(move || if on.get() { 1.0_f32 } else { 0.0 }, Spring::from_ratio(420.0, 0.9));
    // The knob gets longer under the finger.
    let long = follow(move || if hand.pressed() { 6.0_f32 } else { 0.0 }, Transition::ms(140).ease_out());
    let s = div()
        .relative()
        .flex_none()
        .w(52.0)
        .h(30.0)
        .rounded(15.0_f32)
        .interaction(hand)
        .dyn_style(move |s| {
            let p = ui.pal.get();
            s.bg(p.ink.with_alpha(0.14).mix(p.accent, slide.get().clamp(0.0, 1.0)))
        })
        .child(div().absolute().top(3.0).h(24.0).rounded(12.0_f32).dyn_style(move |s| {
            let (p, t, l) = (ui.pal.get(), slide.get(), long.get());
            let off = Color::WHITE.mix(p.ink, p.dark);
            s.left(mix(3.0, 25.0 - l, t)).w(24.0 + l).bg(off.mix(p.ground, t.clamp(0.0, 1.0)))
        }))
        .access(move |a| a.role(Role::Switch).label(says).checked(on.get()))
        .on_click(move |_| act());
    press(ui, s)
}

/// Its sound, which opens the page to pick another one, and whether and how long it snoozes.
fn lines(ui: Ui, id: u64, alarm: One) -> [Div; 2] {
    let all = ui.alarms;
    let hand = Interaction::new();
    let sound = line()
        .interaction(hand)
        .dyn_style(move |s| s.bg(ui.pal.get().ink.with_alpha(if hand.hovered() { 0.07 } else { 0.0 })))
        .child("Sound")
        .child(
            text(move || fit(&alarm.with(|a| a.sound.name()), 190.0, &sized(15.0, 500)))
                .pr(8.0_f32)
                .font_weight(FontWeight::MEDIUM)
                .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
        )
        .access(move |a| a.role(Role::Button).label(format!("Sound: {}", alarm.with(|a| a.sound.name()))))
        .on_click(move |_| all.sounds.set(true));
    let on = memo(move || alarm.with(|a| a.snooze));
    let step = move |says: &'static str, word: &'static str, longer: bool| {
        let hand = Interaction::new();
        let b = div()
            .size(28.0)
            .rounded(14.0_f32)
            .flex()
            .items_center()
            .justify_center()
            .text_size(17.0_f32)
            .line_height(LineHeight::Px(28.0))
            .interaction(hand)
            .dyn_style(move |s| {
                let p = ui.pal.get();
                s.text_color(p.ink).bg(p.ink.with_alpha(if hand.hovered() { 0.17 } else { 0.08 }))
            })
            .child(says)
            .access(move |a| a.role(Role::Button).label(word))
            .disabled(move || !on.get())
            .on_click(move |_| all.change(id, |a, _| a.stretch_nap(longer)));
        press(ui, b)
    };
    let nap = div()
        .flex()
        .items_center()
        .gap(2.0_f32)
        .mr(12.0)
        .font_weight(FontWeight::MEDIUM)
        .dyn_style(move |s| {
            let s = s.text_color(ui.pal.get().muted);
            if on.get() { s } else { s.opacity(0.0_f32).pointer_events_none() }
        })
        .child(step("−", "Snooze shorter", false))
        .child(text(move || format!("{} min", alarm.with(|a| a.nap))).w(50.0).text_align(TextAlign::Center))
        .child(step("+", "Snooze longer", true));
    let snooze = line().child("Snooze").child(div().flex_1()).child(nap).child(switch(ui, on, "Snooze", move || {
        all.change(id, |a, _| a.snooze = !a.snooze);
    }));
    [press(ui, sound), snooze]
}

fn ends(ui: Ui, id: u64, alarm: One) -> [Div; 3] {
    let all = ui.alarms;
    let on = memo(move || alarm.with(|a| a.on));
    let turn = move || String::from(if on.get() { "Turn off" } else { "Turn on" });
    [
        button(ui, || "Delete".into(), false, move || all.remove(&[id])),
        button(ui, turn, false, move || all.change(id, |a, now| a.turn(!a.on, now))),
        button(ui, || "Done".into(), true, move || all.close()),
    ]
}

/// The sounds, one to a line that is this wide. One that is pressed is taken and heard.
fn sounds(ui: Ui, id: u64, alarm: One) -> Vec<Div> {
    let all = ui.alarms;
    let one = move |says: Box<dyn Fn() -> String>, on: Box<dyn Fn() -> bool>, act: Box<dyn Fn()>| {
        let hand = Interaction::new();
        let (says, on) = (memo(says), memo(on));
        let b = line()
            .h(36.0)
            .interaction(hand)
            .dyn_style(move |s| {
                let p = ui.pal.get();
                if on.get() {
                    s.bg(p.accent).text_color(p.ground)
                } else {
                    s.bg(p.ink.with_alpha(if hand.hovered() { 0.07 } else { 0.0 }))
                }
            })
            .child(text(move || says.get()))
            .access(move |a| a.role(Role::Radio).label(says.get()).checked(on.get()))
            .on_click(move |_| act());
        press(ui, b)
    };
    let mut lines: Vec<Div> = (0..SOUNDS.len())
        .map(|n| {
            let take = move || {
                all.change(id, |a, _| a.sound = Sound::Made(n));
                all.playing.set(None);
                all.playing.set(Playing::start(&Sound::Made(n)));
            };
            one(
                Box::new(move || SOUNDS[n].into()),
                Box::new(move || alarm.with(|a| a.sound == Sound::Made(n))),
                Box::new(take),
            )
        })
        .collect();
    let trouble = signal(false);
    let own = move || {
        alarm.with(|a| match &a.sound {
            _ if trouble.get() => "No file window here".into(),
            Sound::File(_) => fit(&a.sound.name(), 210.0, &sized(15.0, 600)),
            Sound::Made(_) => "Choose a file…".into(),
        })
    };
    let choose = move || {
        all.playing.set(None);
        let got = ui_channel(move |got: Option<String>| match got {
            None => trouble.set(true),
            Some(path) if path.is_empty() => {}
            Some(path) => {
                let sound = Sound::File(path);
                all.change(id, |a, _| a.sound = sound.clone());
                if all.open.get_untracked() == Some(id) {
                    all.playing.set(Playing::start(&sound));
                }
            }
        });
        choose::sound(move |path| got.send(path));
    };
    let is_file = move || alarm.with(|a| matches!(a.sound, Sound::File(_)));
    lines.push(one(Box::new(own), Box::new(is_file), Box::new(choose)));
    lines
}

/// The page to pick a sound and the one before it take turns.
fn pages(ui: Ui, set: impl Fn() -> Div + 'static, pick: impl Fn() -> Div + 'static) -> Div {
    let sounds = ui.alarms.sounds;
    let fades = |s: Show| s.enter(|s| s.opacity(0.0_f32)).transition(Transition::ms(200).ease_out());
    div()
        .absolute()
        .inset(0.0)
        .child(fades(show(move || !sounds.get(), set)))
        .child(fades(show(move || sounds.get(), pick)))
}

/// In the ring, 320 wide and 360 high.
pub fn middle(ui: Ui, id: u64, alarm: One) -> Div {
    let column = || {
        div().absolute().inset(0.0).flex().flex_col().items_center().justify_center()
    };
    let set = move || {
        let [sound, snooze] = lines(ui, id, alarm);
        let [delete, turn, done] = ends(ui, id, alarm);
        let sum = sum(ui, alarm);
        column()
            .child(name_field(ui, id, alarm).w(240.0).h(32.0).px(8.0_f32).rounded(12.0_f32).text_align(TextAlign::Center).style(&name_text(19.0)))
            .child(time_field(ui, id, alarm).text_align(TextAlign::Center).w(270.0).h(76.0).mt(-5.0).mb(11.0).px(0.0_f32).rounded(16.0_f32).style(&numbers(72.0)))
            .child(
                text(move || sum.get())
                    .h(20.0)
                    .text_size(14.0_f32)
                    .whitespace_nowrap()
                    .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
            )
            .child(days(ui, id, alarm).mt(10.0).mb(12.0))
            .child(sound.w(300.0))
            .child(snooze.w(300.0))
            .child(div().flex().gap(8.0_f32).mt(12.0).child(delete).child(turn).child(done))
    };
    let pick = move || {
        let mut c = column().child(
            div().child("Sound").style(&name_text(19.0)).mb(8.0),
        );
        for l in sounds(ui, id, alarm) {
            c = c.child(l.w(260.0));
        }
        c.child(button(ui, || "Back".into(), false, move || back(ui)).mt(10.0))
    };
    pages(ui, set, pick)
}

fn back(ui: Ui) {
    ui.alarms.sounds.set(false);
    ui.alarms.playing.set(None);
}

/// The first 68 pixels of a row: when it rings, what for, and the switch, which the drop is the knob
/// of. The name and the time are set there when it is open.
pub fn head(ui: Ui, id: u64, alarm: One, open: Memo<bool>) -> Div {
    let all = ui.alarms;
    let on = memo(move || alarm.with(|a| a.on));
    let low = ui.narrow;
    let big = move || if low.get() { 26.0_f32 } else { 30.0 };
    let below = memo(move || {
        ui.minute.get();
        alarm.with(|a| {
            let says = a.says(alarm::now(), &time::here());
            match a.on {
                true if a.again.is_some() => format!("S{}", &says[1..]),
                // "Every Tuesday" says enough about one that is days away.
                true if low.get() && !says.starts_with("on ") => format!("{}, {says}", a.repeats()),
                true => a.repeats(),
                false if a.rang.is_some() => says,
                false => a.repeats(),
            }
        })
    });
    let seen = move || if on.get() { 1.0_f32 } else { 0.62 };
    let time_of = div()
        .flex_none()
        .h(36.0)
        .relative()
        .dyn_style(move |s| s.w(if low.get() { 92.0 } else { 108.0 }).opacity(seen()))
        .child(show(
            move || !open.get(),
            move || {
                text(move || alarm.with(Alarm::clock)).absolute().left(0.0).top(0.0).whitespace_nowrap().dyn_style(move |s| {
                    let n = numbers(big());
                    s.text_size(big()).font_weight(n.font_weight.unwrap_or(FontWeight::BOLD)).font_axis(b"wdth", 116.0).line_height(LineHeight::Px(36.0))
                })
            },
        ))
        .child(show(
            move || open.get(),
            move || {
                time_field(ui, id, alarm)
                    .absolute()
                    .left(-6.0)
                    .top(-1.0)
                    .h(36.0)
                    .px(6.0_f32)
                    .rounded(12.0_f32)
                    .style(&numbers(untrack(big)))
                    .font_axis(b"wdth", 116.0)
                    .dyn_style(move |s| s.w(if low.get() { 96.0 } else { 112.0 }))
            },
        ));
    let room = move || {
        let wide = all.wide();
        wide - if low.get() { 16.0 + 92.0 + 8.0 + 92.0 } else { 24.0 + 108.0 + 12.0 + 104.0 + 120.0 }
    };
    let words = div()
        .flex_1()
        .min_w(0.0)
        .relative()
        .h(38.0)
        .dyn_style(move |s| s.ml(if low.get() { 8.0 } else { 12.0 }).opacity(seen()))
        .child(show(
            move || !open.get(),
            move || {
                text(move || fit(&alarm.with(Alarm::named), room(), &sized(15.0, 600)))
                    .absolute()
                    .left(0.0)
                    .top(0.0)
                    .h(20.0)
                    .whitespace_nowrap()
                    .style(&sized(15.0, 600))
            },
        ))
        .child(show(
            move || open.get(),
            move || {
                name_field(ui, id, alarm)
                    .absolute()
                    .left(-8.0)
                    .top(-1.0)
                    .h(22.0)
                    .px(8.0_f32)
                    .rounded(8.0_f32)
                    .style(&sized(15.0, 600))
                    .dyn_style(move |s| s.w(room().min(240.0) + 16.0))
            },
        ))
        .child(
            text(move || fit(&below.get(), room(), &sized(13.0, 500)))
                .absolute()
                .left(0.0)
                .top(21.0)
                .whitespace_nowrap()
                .style(&sized(13.0, 500))
                .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
        );
    let when = text(move || {
        ui.minute.get();
        alarm.with(|a| if a.on && a.again.is_none() && !low.get() { a.says(alarm::now(), &time::here()) } else { String::new() })
    })
    .flex_none()
    .whitespace_nowrap()
    .style(&sized(13.0, 500))
    .dyn_style(move |s| {
        s.text_color(ui.pal.get().muted)
    });
    let flip = div()
        .absolute()
        .right(20.0)
        .top((ROW - 34.0) * 0.5)
        .w(60.0)
        .h(34.0)
        .rounded(17.0_f32)
        .access(move |a| a.role(Role::Switch).label(alarm.with(alarm::label)).checked(on.get()))
        .on_click(move |e| {
            e.stop_propagation();
            if ui.editing.get_untracked() {
                all.pick(id);
            } else {
                all.change(id, |a, now| a.turn(!a.on, now));
            }
        });
    div()
        .relative()
        .w_full()
        .h(ROW)
        .flex()
        .items_center()
        .dyn_style(move |s| if low.get() { s.pl(16.0_f32).pr(92.0_f32) } else { s.pl(24.0_f32).pr(104.0_f32) })
        .on_click(move |_| all.press(ui, id))
        .child(time_of)
        .child(words)
        .child(when)
        .child(press(ui, flip))
        // It opens from the keyboard as well.
        .child(
            press(ui, div())
                .absolute()
                .left(6.0)
                .top(6.0)
                .bottom(6.0)
                .right(92.0)
                .rounded(14.0_f32)
                .pointer_events_none()
                .dyn_style(move |s| if open.get() { s.hidden() } else { s })
                .access(move |a| a.role(Role::Button).label(alarm.with(alarm::label)))
                .on_click(move |_| all.press(ui, id)),
        )
}

/// What is under that in the open row.
pub fn more(ui: Ui, id: u64, alarm: One) -> Div {
    let low = ui.narrow;
    let inside = move || {
        div().absolute().inset(0.0).dyn_style(move |s| {
            if low.get() { s.pl(2.0_f32).pr(8.0_f32) } else { s.pl(10.0_f32).pr(14.0_f32) }
        })
    };
    let set = move || {
        let [sound, snooze] = lines(ui, id, alarm);
        let [delete, turn, done] = ends(ui, id, alarm);
        inside()
            .child(days(ui, id, alarm).mt(2.0).mb(8.0).ml(14.0))
            .child(sound)
            .child(snooze)
            .child(div().flex().gap(8.0_f32).mt(10.0).ml(14.0).mr(6.0).child(delete).child(turn).child(div().flex_1()).child(done))
    };
    let pick = move || {
        let mut grid = div().flex().flex_wrap().pl(4.0_f32).pr(6.0_f32);
        let count = SOUNDS.len();
        for (n, l) in sounds(ui, id, alarm).into_iter().enumerate() {
            let cell = div().h(40.0).px(4.0_f32).child(l);
            grid = grid.child(cell.dyn_style(move |s| {
                let third = (ui.alarms.wide() - 36.0) / 3.0;
                s.w((if n == count { 2.0 * third } else { third }).floor())
            }));
        }
        inside().child(grid).child(
            div().flex().mt(12.0).ml(14.0).child(button(ui, || "Back".into(), false, move || back(ui))),
        )
    };
    div()
        .absolute()
        .left(0.0)
        .right(0.0)
        .top(ROW)
        .h(200.0)
        .on_pointer_down(|e| e.stop_propagation())
        .child(pages(ui, set, pick))
}

/// The icon of the button that turns the one into the other.
pub fn turned(ui: Ui) -> [Div; 2] {
    let rows = ui.alarms.rows;
    let t = follow(move || if rows.get() { 1.0_f32 } else { 0.0 }, Transition::ms(200).ease_out());
    [
        icon(icons::FORMAT_LIST_BULLETED, 20.0).dyn_style(move |s| s.opacity(1.0 - t.get())),
        icon(icons::DONUT_LARGE, 20.0).dyn_style(move |s| s.opacity(t.get())),
    ]
}
