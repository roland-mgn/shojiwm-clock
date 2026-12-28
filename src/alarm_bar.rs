//! The controls over the alarms: the button that turns the ring into the list, and Edit.

use crate::alarm_set::turned;
use crate::bar::{
    Edits, FIRST, HEIGHT, Span, STRIP, TOP, control, edit_buttons, edit_drops, layout, middle, piece,
};
use crate::controls::{Drops, press, swell, water};
use crate::metrics::GAP;
use crate::ui::Ui;
use anti_webui::prelude::*;

pub fn bar(ui: Ui) -> Div {
    let all = ui.alarms;
    // In a narrow window the ring and the list are both there, so there is no button.
    let at = memo(move || {
        let left = if ui.narrow.get() { FIRST - HEIGHT - GAP } else { FIRST };
        layout(ui.main().0, left, ui.apart.get(), 0.0, 0.0, 1.0)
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
        drops.press[0] = swells[0].press();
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
        .children(ends)
}
