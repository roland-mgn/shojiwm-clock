//! The controls over the alarms: the button that turns the ring into the list, the field that a new
//! alarm is typed in, and Edit.

use crate::alarm::MOST;
use crate::alarm_set::turned;
use crate::alarms::read_typed;
use crate::bar::{
    Edits, FIRST, HEIGHT, Span, STRIP, TOP, WRITABLE, control, edit_buttons, edit_drops, layout, middle, piece, span,
};
use crate::controls::{Drops, icon, press, swell, water};
use crate::metrics::{GAP, TEXT};
use crate::theme;
use crate::time;
use crate::ui::Ui;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;

pub fn bar(ui: Ui) -> Div {
    let all = ui.alarms;
    // In a narrow window the ring and the list are both there, so there is no button, and the field
    // starts where that would be.
    let at = memo(move || {
        let left = if ui.narrow.get() { FIRST - HEIGHT - GAP } else { FIRST };
        layout(ui.main().0, left, ui.apart.get(), 0.0, 0.0)
    });
    // Beside the window buttons, where the globe is over the cities.
    let view = memo(move || -> Span {
        let (x, w) = at.get().globe;
        if ui.narrow.get() { (x, 0.0) } else { (x, w) }
    });
    let hands: [Interaction; 4] = std::array::from_fn(|_| Interaction::new());
    let swells = hands.map(|i| swell(ui, i));
    let glass = water(ui, move || {
        let l = at.get();
        let mut drops = Drops { line: TOP + HEIGHT * 0.5, inks: [ui.pal.get().dark; 6], ..Drops::default() };
        drops.pieces[0] = piece(view.get(), HEIGHT, swells[0].get(), 1.0);
        drops.pieces[1] = piece(l.search, HEIGHT, 0.0, 1.0);
        edit_drops(ui, &l, [swells[1], swells[2], swells[3]], 1.0, &mut drops);
        drops
    })
    .absolute()
    .left(0.0)
    .top(0.0)
    .right(0.0)
    .h(STRIP);
    let dark = follow(move || ui.pal.get().dark, Transition::ms(1));
    let edits = Edits {
        empty: memo(move || all.list.with(|l| l.is_empty())),
        picked: memo(move || all.picked.with(|p| p.len())),
        all_picked: memo(move || all.list.with(|l| !l.is_empty() && l.len() == all.picked.with(|p| p.len()))),
        pick_all: |ui| {
            let all = ui.alarms;
            let ids: Vec<u64> = all.list.with_untracked(|l| l.iter().map(|a| a.id).collect());
            let every = all.picked.with_untracked(|p| p.len() == ids.len());
            all.picked.set(if every { Vec::new() } else { ids });
        },
        delete: |ui| {
            let all = ui.alarms;
            all.remove(&all.picked.get_untracked());
            if all.list.with_untracked(|l| l.is_empty()) {
                ui.edit(false);
            }
        },
    };
    let ends = edit_buttons(ui, edits, [hands[1], hands[2], hands[3]], [dark; 3], at, animated(0.0));
    let turn = control(ui, hands[0], move || dark.get(), move || view.get())
        .children(turned(ui).map(|i| middle().child(i)))
        .dyn_style(move |s| if view.get().1 > 0.0 { s.pointer_events_auto() } else { s.hidden() })
        .access(move |a| {
            a.role(Role::Button).label(if all.rows.get() { "Show the ring" } else { "Show the list" })
        })
        .on_click(move |_| all.turn());
    div()
        .absolute()
        .inset(0.0)
        .pointer_events_none()
        .child(glass)
        .child(press(ui, turn))
        .child(field(ui, move || at.get().search))
        .children(ends)
}

/// The field for a new alarm, without its glass.
fn field(ui: Ui, at: impl Fn() -> Span + Copy + 'static) -> Div {
    let all = ui.alarms;
    let input = node_ref();
    let typed = signal(String::new());
    // What was typed last had no time in it.
    let missed = signal(false);
    let narrow = memo(move || at().1 < WRITABLE * 0.7);
    let hint = move || match () {
        _ if all.is_full() => format!("{MOST} alarms are as many as fit"),
        _ if missed.get() => String::from("It needs a time, like 15:30 stretch"),
        _ if at().1 < 220.0 => String::from("New alarm"),
        _ => String::from("New alarm, like 15:30 stretch"),
    };
    let enter = move || {
        let text = typed.get_untracked();
        if text.trim().is_empty() || untrack(|| all.is_full()) {
            return;
        }
        let now = time::now().to_zoned(time::here());
        let now = i16::from(now.hour()) * 60 + i16::from(now.minute());
        let new = read_typed(&text, now);
        missed.set(new.is_none());
        typed.set(String::new());
        if let Some((name, time)) = new {
            let (x, w) = untrack(at);
            all.add(ui, name, time, (x + w * 0.5, TOP + HEIGHT * 0.5));
        }
    };
    // The plus turns into a cross that drops what was typed.
    let writes = memo(move || !typed.with(String::is_empty));
    let turned = follow(move || if writes.get() { 45.0 } else { 0.0 }, Transition::ms(160).ease_out());
    let cancel = div()
        .size(HEIGHT)
        .rounded(HEIGHT * 0.5)
        .flex()
        .items_center()
        .justify_center()
        .child(icon(icons::ADD, 20.0).dyn_style(move |s| s.rotate(turned.get())))
        .dyn_style(move |s| if writes.get() { s.cursor(CursorIcon::Pointer) } else { s })
        .disabled(move || !writes.get())
        .access(|a| a.role(Role::Button).label("Cancel"))
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| {
            typed.set(String::new());
            missed.set(false);
            input.blur();
        });
    div()
        .absolute()
        .top(TOP)
        .h(HEIGHT)
        .rounded(HEIGHT * 0.5)
        .overflow_hidden()
        .pointer_events_auto()
        .flex()
        .items_center()
        .cursor(CursorIcon::Text)
        .dyn_style(move |s| {
            let s = span(s, at()).text_color(theme::ink(ui.pal.get().dark));
            if at().1 < 20.0 { s.hidden() } else { s }
        })
        .on_pointer_down(move |e| {
            e.stop_propagation();
            all.close();
            // Too narrow to write in while the parts of Edit are out: those go first.
            if untrack(|| narrow.get()) {
                ui.edit(false);
            }
            input.focus();
        })
        .child(press(ui, cancel).flex_none())
        .child(
            div()
                .absolute()
                .left(34.0)
                .top(0.0)
                .bottom(0.0)
                .flex()
                .items_center()
                .font_weight(FontWeight::MEDIUM)
                .text_size(TEXT)
                .whitespace_nowrap()
                .pointer_events_none()
                .dyn_style(move |s| {
                    if narrow.get() || !typed.with(String::is_empty) { s.hidden() } else { s.opacity(0.8_f32) }
                })
                .child(text(hint)),
        )
        .child(
            text_input()
                .node_ref(input)
                .value(typed)
                .flex_1()
                .min_w(0.0)
                .ml(-2.0)
                .mr(12.0)
                .text_size(TEXT)
                .font_weight(FontWeight::MEDIUM)
                .bg(Color::TRANSPARENT)
                .border(0.0_f32)
                .p(0.0_f32)
                .dyn_style(move |s| {
                    let p = ui.pal.get();
                    let s = s.text_color(theme::ink(p.dark)).caret_color(p.accent);
                    let s = s.selection_color(p.accent.with_alpha(0.35));
                    if narrow.get() { s.opacity(0.0_f32) } else { s }
                })
                .access(|a| a.label("New alarm"))
                .on_focus_change(move |on| {
                    if on {
                        all.close();
                    } else {
                        missed.set(false);
                    }
                })
                .on_key_down(move |e| {
                    match e.key {
                        Key::Named(NamedKey::Enter) => enter(),
                        Key::Named(NamedKey::Escape) if !typed.with_untracked(String::is_empty) => {
                            typed.set(String::new());
                        }
                        Key::Named(NamedKey::Escape) => input.blur(),
                        _ => return,
                    }
                    e.prevent_default();
                    e.stop_propagation();
                }),
        )
}
