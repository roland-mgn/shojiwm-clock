//! The controls over the main section, in water glass: the globe, the search, a round button beside the
//! sections that opens over them into a bar and the list of cities, and Edit, which the other two
//! buttons drop out of.

use crate::cities::{self, City};
use crate::controls::{Drops, Feel, icon, press, swell, water};
use crate::metrics::{AFTER_LIGHTS, CONTROL, GAP, GLYPH, INSET, NARROW, SECTIONS, TEXT, TOOLBAR};
use crate::material::{mix, step};
use crate::time::read;
use crate::theme;
use crate::ui::{Ui, has};
use crate::world::ink;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;
use std::rc::Rc;
use std::time::Duration;

pub const TOP: f32 = INSET;
pub const HEIGHT: f32 = CONTROL;
/// Edit and End are the same button and equally wide, so nothing about it changes when the others
/// come out of it.
pub const EDIT: f32 = 56.0;
const ALL: f32 = 92.0;
const DELETE: f32 = 92.0;
/// The tallest the glass and its shadow get.
pub const STRIP: f32 = TOOLBAR + 40.0;
/// The globe comes after the window buttons.
pub const FIRST: f32 = AFTER_LIGHTS;
/// A search bar narrower than this is only its icon, until it is used.
pub const WRITABLE: f32 = 150.0;

/// Between controls that would not fit otherwise.
const CLOSE: f32 = 8.0;

/// How far the parts of Edit reach for each other, times the merge distance.
const NECK: f32 = 2.2;
/// The parts of Edit come out as drops this high, and as wide.
const DROP: f32 = 26.0;

/// How the parts come out of Edit, in milliseconds. Delete drops out of it at once, and Select all
/// out of Delete when that is nearly open.
const NEXT: f32 = 330.0;
/// How long a drop takes to come out, when it starts to open, and how long that takes.
const OUT: f32 = 300.0;
const OPENS: f32 = 170.0;
const OPENING: f32 = 320.0;
/// Until all are out. `Ui::apart` counts it. Going back is the same the other way round, and
/// `BACK` times as fast.
pub const APART: f32 = NEXT + OPENS + OPENING;
pub const BACK: f32 = 1.3;
/// How long all of that takes when it is played, as it is quicker than it was drawn up.
pub const TAKES: f32 = 300.0;

/// How wide the open search bar is, where there is room, and the least the names need. Over the
/// sections, its right end is where its button was.
const OPEN: f32 = SECTIONS + 2.0 * (GAP + HEIGHT);
const LEAST: f32 = 300.0;
/// The rows of the list in it, and how many show at once.
const ROW: f32 = 40.0;
const ROWS: usize = 8;
/// Above the first row and below the last.
const PAD: f32 = 5.0;
/// Its corners stay those of the bar.
const CORNER: f32 = HEIGHT * 0.5;
/// The line between what is typed and the list starts and ends this far from its sides.
const RULE: f32 = 15.0;

/// The left edge and the width of a control. One without a width isn't there.
pub type Span = (f32, f32);

/// One of the buttons that drop out of Edit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    x: f32,
    w: f32,
    h: f32,
    /// How far it has come out, and how far it has opened after that, 0 to 1.
    out: f32,
    open: f32,
}

impl Part {
    fn span(&self) -> Span {
        (self.x, self.w)
    }
    fn end(&self) -> f32 {
        self.x + self.w
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub globe: Span,
    pub search: Span,
    end: Span,
    all: Part,
    delete: Part,
    /// Select all and Delete have no room for words.
    small: bool,
    /// Between the parts when they are out.
    gap: f32,
}

/// How far the others have made way for the parts of Edit, `t` milliseconds after it was pressed.
fn way(t: f32) -> f32 {
    Easing::CubicBezier(0.3, 0.0, 0.1, 1.0).apply(t / 450.0)
}

/// Whether Select all and Delete have no room for words, in a window this wide with the first control at
/// `left`.
fn wordless(width: f32, left: f32) -> bool {
    let room = width - INSET - EDIT - ALL - DELETE - 3.0 * GAP;
    // The sections stay at the top, next to them.
    room < if width >= NARROW { FIRST + HEIGHT + GAP + SECTIONS } else { left + 2.0 * HEIGHT + GAP }
}

/// Where the sections are at the top: in the middle, or as far left as the parts of Edit need.
pub fn tabs(width: f32, t: f32) -> Span {
    let parts = if wordless(width, FIRST) { 2.0 * (HEIGHT + CLOSE) } else { ALL + DELETE + 2.0 * GAP };
    let free = width - INSET - EDIT - GAP - SECTIONS;
    let middle = ((width - SECTIONS) * 0.5).round();
    let from = FIRST + HEIGHT + GAP;
    (mix(middle.min(free), middle.min(free - parts), way(t)).max(from), SECTIONS)
}

/// Where the controls are in a main section this wide, with the first of them at `left`, `t`
/// milliseconds after Edit was pressed. `open` is how far the search has opened over the sections, or in
/// a narrow window over the room that is left, and `seek` how far it has taken over a row that is too
/// narrow for it and the others. `low` is how far the sections have gone to the bottom.
pub fn layout(width: f32, left: f32, t: f32, open: f32, seek: f32, low: f32) -> Layout {
    let right = width - INSET;
    let from = left + HEIGHT + GAP;
    // End stays where Edit was, so the same place starts and ends it.
    let end = (right - EDIT, EDIT);
    // The words of Select all and Delete go where there is little room.
    let small = wordless(width, left);
    let (all, delete) = if small { (HEIGHT, HEIGHT) } else { (ALL, DELETE) };
    let gap = if small { CLOSE } else { GAP };
    let part = |t: f32, home: f32, full: f32| {
        const PUSH: Easing = Easing::CubicBezier(0.35, 0.0, 0.2, 1.0);
        const GROW: Easing = Easing::CubicBezier(0.3, 0.1, 0.15, 1.0);
        let (out, open) = (PUSH.apply(t / OUT), GROW.apply((t - OPENS) / OPENING));
        let w = mix(DROP, full, open);
        // It starts inside the round end of the button that it comes out of.
        let start = home + (HEIGHT + DROP) * 0.5;
        Part {
            x: mix(start, home - gap, out) - w,
            w,
            h: mix(DROP, HEIGHT, open),
            out,
            open,
        }
    };
    let delete_out = part(t, end.0, delete);
    let all_out = part(t - NEXT, delete_out.x, all);
    // Where the last one ends up.
    let last = end.0 - 2.0 * gap - delete - all;
    let way = way(t);
    // In the narrowest windows the globe makes way for them.
    let stays = if last < left + HEIGHT + 4.0 { 1.0 - way } else { 1.0 };
    let globe = (left, HEIGHT * stays);
    let go = |a: Span, b: Span, t: f32| (mix(a.0, b.0, t), mix(a.1, b.1, t).max(0.0));

    // Beside the sections, and over them when it is open.
    let sections = tabs(width, t);
    let button = sections.0 + SECTIONS + GAP;
    let beside = (button, HEIGHT);
    let x = (button + HEIGHT - OPEN).max(from);
    let over = (x, button + HEIGHT - x);
    // Without them at the top it is next to Edit, closer to the others if it only fits like that.
    let gap_there = if end.0 - GAP - HEIGHT < from { CLOSE } else { GAP };
    let most = end.0 - gap_there - (left + HEIGHT + gap_there);
    let alone = |w: f32| if most < HEIGHT { (end.0, 0.0) } else { (end.0 - gap_there - w, w) };
    let shut = go(beside, alone(HEIGHT), low);
    let wide = go(over, alone(OPEN.min(most).max(HEIGHT)), low);
    let search = go(shut, wide, open);
    // Cities aren't looked for while some are picked.
    let search = go(search, (search.0 + search.1 * 0.5, 0.0), way * (1.0 - open.clamp(0.0, 1.0)));
    Layout {
        globe,
        search: go(search, (left, (right - left).max(HEIGHT)), seek),
        end,
        all: all_out,
        delete: delete_out,
        small,
        gap,
    }
}

/// How far from the left the search has come on its way over the sections.
pub fn closed_in(ui: Ui) -> f32 {
    layout(ui.main().0, FIRST, ui.apart.get(), ui.wide.get(), 0.0, ui.low.get().clamp(0.0, 1.0)).search.0
}

/// Whether the open search bar has too little room next to the others.
fn cramped(width: f32, left: f32) -> bool {
    let low = if width < NARROW { 1.0 } else { 0.0 };
    layout(width, left, 0.0, 1.0, 0.0, low).search.1 < LEAST
}

/// How far a piece reaches for the next one, where this is the room between them and `gap` is what
/// that ends up as: not at all while they are one, more the further they get apart, and no longer
/// once they have let go.
fn neck(room: f32, gap: f32, most: f32) -> f32 {
    most * step(-20.0, -4.0, room) * (1.0 - step(gap * 0.45, gap * 0.95, room))
}

pub fn span(s: Style, (x, w): Span) -> Style {
    s.left(x).w(w)
}

pub fn boxed((x, w): Span) -> [f32; 4] {
    [x, TOP, w, HEIGHT]
}

/// A control without its glass: where it is pressed and what is on it.
pub fn control(
    ui: Ui,
    i: Interaction,
    ink: impl Fn() -> f32 + 'static,
    at: impl Fn() -> Span + 'static,
) -> Div {
    // It would show where one button ends while they are still in one piece.
    let hover = follow(
        move || {
            let t = ui.apart.get();
            let still = t <= 0.0 || t >= APART;
            if still && i.hovered() { 0.08 } else { 0.0 }
        },
        Transition::ms(120).ease_out(),
    );
    div()
        .absolute()
        .top(TOP)
        .h(HEIGHT)
        .rounded(HEIGHT * 0.5)
        .flex()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .overflow_hidden()
        .text_size(TEXT)
        .font_weight(FontWeight::MEDIUM)
        .interaction(i)
        .dyn_style(move |s| span(s, at()))
        .on_pointer_down(|e| e.stop_propagation())
        .dyn_style(move |s| {
            let words = theme::ink(ink());
            s.text_color(words).bg(words.with_alpha(hover.get()))
        })
}

/// One of the things that a control shows in turn, in its middle.
pub fn middle() -> Div {
    div()
        .absolute()
        .inset(0.0_f32)
        .flex()
        .items_center()
        .justify_center()
}

/// The search bar on its way to the list and back.
#[derive(Clone, Copy)]
struct Opening {
    /// How much higher it is.
    tall: Animated<f32>,
    /// How solid the glass is, 0 to 1.
    milk: Animated<f32>,
    /// How far it has taken the place of the others, where there is no room for all.
    seek: Animated<f32>,
}

impl Opening {
    fn new(ui: Ui, list: List) -> Self {
        let here = Self {
            tall: animated(0.0),
            milk: animated(0.0),
            seek: animated(0.0),
        };
        let cramped = memo(move || cramped(ui.main().0, FIRST));
        let tall = memo(move || {
            if ui.seeking.get() { list_height(ui, list) } else { 0.0 }
        });
        // Over the world it is a bar without being pressed.
        let bar = memo(move || ui.seeking.get() || ui.world.get());
        ui.wide.set(if untrack(|| bar.get()) { 1.0 } else { 0.0 });
        effect(move || {
            let on = bar.get();
            let way = if on { Spring::from_ratio(420.0, 0.9) } else { Spring::from_ratio(520.0, 0.9) };
            ui.wide.spring_to(if on { 1.0 } else { 0.0 }, way);
        });
        effect(move || {
            let on = ui.seeking.get();
            let to = if on { 1.0 } else { 0.0 };
            let way = Spring::from_ratio(if on { 260.0 } else { 420.0 }, 1.0);
            here.milk.spring_to(to, way);
        });
        effect(move || {
            let to = tall.get();
            let way = if to > 0.0 {
                Spring::from_ratio(230.0, 0.84)
            } else {
                Spring::from_ratio(420.0, 1.0)
            };
            here.tall.spring_to(to, way);
        });
        effect(move || {
            let on = ui.seeking.get() && cramped.get();
            here.seek
                .spring_to(if on { 1.0 } else { 0.0 }, Spring::from_ratio(420.0, 1.0));
        });
        here
    }

    fn milk(&self) -> f32 {
        self.milk.get().clamp(0.0, 1.0)
    }

    fn height(&self) -> f32 {
        HEIGHT + self.tall.get().max(0.0)
    }
}

pub fn bar(ui: Ui) -> Div {
    let list = found(ui);
    let opening = Opening::new(ui, list);
    let seek = opening.seek;
    let at = memo(move || {
        let (seek, low) = (seek.get().clamp(0.0, 1.0), ui.low.get().clamp(0.0, 1.0));
        layout(ui.main().0, FIRST, ui.apart.get(), ui.wide.get(), seek, low)
    });
    // The ones it takes the place of.
    let rest = move || 1.0 - step(0.0, 0.5, seek.get());
    let hands: [Interaction; 5] = std::array::from_fn(|_| Interaction::new());
    let swells = hands.map(|i| swell(ui, i));
    let look = Interaction::new();
    let looked = swell(ui, look);

    // Over the map what is written on a control goes by what is behind it.
    let inks = [
        ink(ui, move || boxed(at.get().globe)),
        ink(ui, move || boxed(at.get().search)),
        ink(ui, move || boxed(at.get().end)),
        ink(ui, move || boxed(at.get().all.span())),
        ink(ui, move || boxed(at.get().delete.span())),
    ];
    // What is behind the open search bar no longer matters.
    let search_ink = memo(move || mix(inks[1].get(), ui.pal.get().dark, opening.milk()));

    let glass = water(ui, move || {
        let l = at.get();
        let mut drops = Drops {
            line: TOP + HEIGHT * 0.5,
            ..Drops::default()
        };
        let rest = rest();
        drops.pieces[0] = piece(l.globe, HEIGHT, swells[0].get(), rest);
        drops.press[0] = swells[0].press();
        edit_drops(ui, &l, [swells[2], swells[3], swells[4]], rest, &mut drops);
        // The search bar opens downwards, and keeps its corners.
        let ((x, w), h) = (l.search, opening.height());
        if w >= 2.0 {
            let half = (h * 0.5).min(if h > HEIGHT { h } else { w * 0.5 });
            // As a button it answers the pointer like the others.
            let by = looked.get() * (1.0 - ui.wide.get()).clamp(0.0, 1.0);
            drops.pieces[1] = [x + w * 0.5, TOP + h * 0.5, w * 0.5 + by, half + by];
            drops.corner[1] = CORNER + by.max(0.0);
            drops.milk[1] = opening.milk();
            drops.press[1] = looked.press() * (1.0 - opening.milk());
        }
        for (to, from) in drops.inks.iter_mut().zip([0, 1, 2, 4, 3]) {
            *to = inks[from].get();
        }
        drops.inks[1] = search_ink.get();
        drops
    })
    .absolute()
    .left(0.0)
    .top(0.0)
    .right(0.0)
    .dyn_style(move |s| {
        let below = opening.height() - HEIGHT;
        s.h(STRIP + below + 30.0 * opening.milk())
    });

    // The globe turns into the way out while the world view is open.
    let open = follow(
        move || if ui.world.get() { 1.0 } else { 0.0 },
        ui.home(),
    );
    let globe = control(ui, hands[0], move || inks[0].get(), move || at.get().globe)
        .child(
            middle().child(icon(icons::PUBLIC, GLYPH)).dyn_style(move |s| {
                let t = open.get();
                s.opacity(1.0 - step(0.1, 0.6, t))
                    .rotate(t * 60.0)
                    .scale(1.0 - 0.3 * t)
            }),
        )
        .child(middle().child(icon(icons::CLOSE, GLYPH)).dyn_style(move |s| {
            let t = open.get();
            s.opacity(step(0.4, 0.9, t))
                .rotate((t - 1.0) * 60.0)
                .scale(0.7 + 0.3 * t)
        }))
        .access(move |a| {
            a.role(Role::Button).label(if ui.world.get() {
                "Close the world view"
            } else {
                "Open the world view"
            })
        })
        .on_click(move |_| ui.open_world(!ui.world.get_untracked()))
        .dyn_style(move |s| s.opacity(rest()));

    let edits = Edits {
        empty: memo(move || ui.cities.get().is_empty()),
        picked: memo(move || ui.picked.get().len()),
        all_picked: memo(move || ui.all_picked()),
        pick_all: |ui| ui.pick_all(),
        delete: |ui| ui.delete_picked(),
    };
    let ends = edit_buttons(ui, edits, [hands[2], hands[3], hands[4]], [inks[2], inks[3], inks[4]], at, seek);

    div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .right(0.0)
        .bottom(0.0)
        .pointer_events_none()
        .child(glass)
        .child(reachable(press(ui, globe), seek))
        .children(ends)
        .child(search(ui, list, search_ink, opening, look, move || at.get().search))
}

/// What Edit and the buttons that drop out of it are about.
#[derive(Clone, Copy)]
pub struct Edits {
    /// There is nothing to edit.
    pub empty: Memo<bool>,
    pub picked: Memo<usize>,
    pub all_picked: Memo<bool>,
    pub pick_all: fn(Ui),
    pub delete: fn(Ui),
}

/// A piece of glass around a control, bigger by `by` on each side, that is `much` there.
pub fn piece((x, w): Span, h: f32, by: f32, much: f32) -> [f32; 4] {
    if w < 2.0 || much < 0.05 {
        return [0.0; 4];
    }
    // A piece without room for its height gets smaller as a whole.
    let half = (h * 0.5).min(w * 0.5) + by;
    [x + w * 0.5, TOP + HEIGHT * 0.5, (w * 0.5 + by) * much, half * much]
}

/// The glass of Edit, Select all and Delete, in the last pieces: each holds on to the one it drops out
/// of until it is nearly there. How far they swell is in that order as well.
pub fn edit_drops(ui: Ui, l: &Layout, swells: [Feel; 3], much: f32, drops: &mut Drops) {
    (drops.press[2], drops.press[3], drops.press[4]) = (swells[0].press(), swells[2].press(), swells[1].press());
    drops.pieces[2] = piece(l.end, HEIGHT, swells[0].get(), much);
    let most = ui.mats.get().water.merge_distance * NECK;
    if l.delete.out > 0.0 {
        drops.pieces[3] = piece(l.delete.span(), l.delete.h, swells[2].get(), much);
        drops.reach[3] = neck(l.end.0 - l.delete.end(), l.gap, most);
    }
    if l.all.out > 0.0 {
        drops.pieces[4] = piece(l.all.span(), l.all.h, swells[1].get(), much);
        drops.reach[4] = neck(l.delete.x - l.all.end(), l.gap, most);
    }
}

/// Edit, Select all and Delete without their glass, the last two under the first. `seek` is how far
/// something else has taken their place.
pub fn edit_buttons(
    ui: Ui,
    of: Edits,
    hands: [Interaction; 3],
    inks: [Animated<f32>; 3],
    at: Memo<Layout>,
    seek: Animated<f32>,
) -> [Div; 3] {
    let end = control(ui, hands[0], move || inks[0].get(), move || at.get().end)
        .child(
            middle()
                .child("Edit")
                .dyn_style(move |s| s.opacity(1.0 - step(0.0, 0.35, ui.split.get()))),
        )
        .child(
            middle()
                .child("End")
                .dyn_style(move |s| s.opacity(step(0.35, 0.8, ui.split.get()))),
        )
        .dyn_style(move |s| s.opacity(1.0 - step(0.0, 0.5, seek.get())))
        .disabled(move || !ui.editing.get() && of.empty.get())
        .access(move |a| {
            a.role(Role::Button).label(if ui.editing.get() {
                "End editing"
            } else {
                "Edit the list"
            })
        })
        .on_click(move |_| ui.edit(!ui.editing.get_untracked()));

    let small = memo(move || at.get().small);
    // What is written on them shows once there is room for it, and not before that.
    let words = move |part: fn(&Layout) -> Part| {
        div()
            .absolute()
            .inset(0.0_f32)
            .flex()
            .items_center()
            .justify_center()
            .gap(5.0_f32)
            .dyn_style(move |s| s.opacity(step(0.55, 0.95, part(&at.get()).open)))
    };
    let all = control(ui, hands[1], move || inks[1].get(), move || at.get().all.span())
        .child(
            words(|l| l.all)
                .child(
                    div()
                        .child(text(move || {
                            if of.all_picked.get() { "Select none" } else { "Select all" }
                        }))
                        .dyn_style(move |s| if small.get() { s.hidden() } else { s }),
                )
                .child(icon(icons::SELECT_ALL, GLYPH).dyn_style(move |s| {
                    let s = s.opacity(if of.all_picked.get() { 0.6 } else { 1.0_f32 });
                    if small.get() { s } else { s.hidden() }
                })),
        )
        .disabled(move || !ui.editing.get())
        .access(move |a| {
            a.role(Role::Button)
                .label(if of.all_picked.get() { "Select none" } else { "Select all" })
        })
        .on_click(move |_| (of.pick_all)(ui));

    let nothing = memo(move || of.picked.get() == 0);
    let delete = control(ui, hands[2], move || inks[2].get(), move || at.get().delete.span())
        .child(
            words(|l| l.delete)
                .child(
                    icon(icons::DELETE, 18.0)
                        .dyn_style(move |s| dim(s, nothing.get())),
                )
                .child(
                    div()
                        .child(text(move || match of.picked.get() {
                            0 => "Delete".to_string(),
                            n => format!("Delete {n}"),
                        }))
                        .dyn_style(move |s| {
                            if small.get() {
                                s.hidden()
                            } else {
                                dim(s, nothing.get())
                            }
                        }),
                ),
        )
        .disabled(move || !ui.editing.get() || nothing.get())
        .access(move |a| {
            a.role(Role::Button)
                .label(format!("Delete {}", of.picked.get()))
        })
        .on_click(move |_| (of.delete)(ui));
    [
        shown(press(ui, all), ui, move || at.get().all.open, seek),
        shown(press(ui, delete), ui, move || at.get().delete.open, seek),
        reachable(press(ui, end), seek),
    ]
}

/// What the search bar takes the place of can't be pressed under it.
fn reachable(d: Div, seek: Animated<f32>) -> Div {
    d.dyn_style(move |s| {
        if seek.get() > 0.3 {
            s.pointer_events_none()
        } else {
            s.pointer_events_auto()
        }
    })
}

/// The parts that drop out of Edit can be pressed once they are open.
fn shown(d: Div, ui: Ui, open: impl Fn() -> f32 + 'static, seek: Animated<f32>) -> Div {
    d.dyn_style(move |s| {
        let (open, away) = (open(), step(0.0, 0.5, seek.get()));
        if open <= 0.0 || away >= 1.0 {
            return s.hidden();
        }
        let s = s.opacity(1.0 - away);
        if ui.editing.get() && open > 0.5 {
            s.pointer_events_auto()
        } else {
            s.pointer_events_none()
        }
    })
}

fn dim(s: Style, on: bool) -> Style {
    s.opacity(if on { 0.45 } else { 1.0_f32 })
}

type List = Memo<Rc<Vec<&'static City>>>;

/// What the open search bar lists, the best first: all cities until something is typed. While it
/// closes, what was in it last stays.
fn found(ui: Ui) -> List {
    let last = std::cell::RefCell::new(Rc::new(Vec::new()));
    memo(move || {
        if ui.seeking.get() {
            *last.borrow_mut() = Rc::new(cities::list(&ui.query.get()));
        }
        last.borrow().clone()
    })
}

/// How high the list gets with what is in it now.
fn list_height(ui: Ui, list: List) -> f32 {
    let rows = match list.with(|l| l.len()) {
        // What it says instead takes two lines.
        0 => 1.3,
        n => n.min(ROWS) as f32,
    };
    let room = ui.main().1 - TOP - HEIGHT - INSET - ui.floor();
    (rows * ROW + 2.0 * PAD).min(room).max(0.0)
}

/// The search bar, without its glass. Pressing it opens it into the list of cities.
fn search(
    ui: Ui,
    list: List,
    ink: Memo<f32>,
    opening: Opening,
    look: Interaction,
    at: impl Fn() -> Span + Copy + 'static,
) -> Div {
    let input = node_ref();
    let rows = node_ref();
    let narrow = memo(move || at().1 < WRITABLE * 0.7);
    let hover = follow(
        move || if look.hovered() && narrow.get() { 0.08 } else { 0.0 },
        Transition::ms(120).ease_out(),
    );
    let idle = memo(move || ui.query.get().is_empty() && !ui.searching.get());
    // It is closed when the section comes back.
    ui.seek(false);
    effect(move || {
        if !ui.seeking.get() && untrack(|| ui.searching.get()) {
            input.blur();
        }
    });
    let head = div()
        .absolute()
        .left(0.0)
        .right(0.0)
        .top(0.0)
        .h(HEIGHT)
        .flex()
        .items_center()
        .dyn_style(move |s| s.cursor(if narrow.get() { CursorIcon::Pointer } else { CursorIcon::Text }))
        // In the middle of the round button that it is until it is used.
        .child(icon(icons::SEARCH, 18.0).ml((HEIGHT - 18.0) * 0.5))
        // The input's own is too faint to read over glass, so it only shows while writing.
        .child(
            div()
                .absolute()
                .left(33.0)
                .top(0.0)
                .bottom(0.0)
                .flex()
                .items_center()
                .font_weight(FontWeight::MEDIUM)
                .text_size(TEXT)
                .whitespace_nowrap()
                .pointer_events_none()
                .dyn_style(move |s| {
                    if narrow.get() || !idle.get() {
                        s.hidden()
                    } else {
                        s.opacity(0.8_f32)
                    }
                })
                .child(text(move || {
                    if at().1 < WRITABLE { "Search" } else { "Search for a city" }
                })),
        )
        .child(
            text_input()
                .node_ref(input)
                .value(ui.query)
                .placeholder("Search for a city")
                .flex_1()
                .min_w(0.0)
                .ml(6.0)
                .text_size(TEXT)
                .font_weight(FontWeight::MEDIUM)
                .bg(Color::TRANSPARENT)
                .border(0.0_f32)
                .p(0.0_f32)
                .dyn_style(move |s| {
                    let p = ui.pal.get();
                    let s = s
                        .text_color(theme::ink(ink.get()))
                        .caret_color(p.accent)
                        .selection_color(p.accent.with_alpha(0.35));
                    if narrow.get() || idle.get() {
                        s.opacity(0.0_f32)
                    } else {
                        s
                    }
                })
                .access(move |a| {
                    a.label("Search for a city").expanded(ui.seeking.get())
                })
                .on_focus_change(move |on| {
                    ui.searching.set(on);
                    if on {
                        ui.seek(true);
                        return;
                    }
                    // Pressing something in the list takes the focus for a moment.
                    set_timeout(Duration::from_millis(1), move || {
                        if !ui.searching.get_untracked() {
                            ui.seek(false);
                        }
                    });
                })
                .on_key_down(move |e| {
                    match &e.key {
                        Key::Named(NamedKey::Escape) => {
                            if ui.query.get_untracked().is_empty() {
                                ui.seek(false);
                            } else {
                                ui.query.set(String::new());
                            }
                        }
                        Key::Named(NamedKey::ArrowDown) => point(ui, list, rows, 1),
                        Key::Named(NamedKey::ArrowUp) => point(ui, list, rows, -1),
                        Key::Named(NamedKey::Enter) => {
                            let n = ui.pointed.get_untracked();
                            if let Some(c) = untrack(|| list.with(|l| l.get(n).copied())) {
                                take(ui, c);
                            }
                        }
                        _ => return,
                    }
                    e.prevent_default();
                    e.stop_propagation();
                }),
        )
        .child(
            div()
                .size(24.0)
                .mr(6.0)
                .rounded(12.0_f32)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .cursor(CursorIcon::Pointer)
                .child(icon(icons::CLOSE, 16.0))
                .dyn_style(move |s| {
                    let t = step(0.3, 0.8, opening.milk());
                    if t <= 0.0 { s.hidden() } else { s.opacity(t) }
                })
                .access(|a| a.role(Role::Button).label("Close the search"))
                .on_click(move |_| ui.seek(false)),
        );
    div()
        .absolute()
        .top(TOP)
        .rounded(CORNER)
        .pointer_events_auto()
        .overflow_hidden()
        .interaction(look)
        .dyn_style(move |s| {
            let words = theme::ink(ink.get());
            let s = span(s, at()).h(opening.height()).text_color(words).bg(words.with_alpha(hover.get()));
            if at().1 < 20.0 { s.hidden() } else { s }
        })
        .on_pointer_down(move |e| {
            e.stop_propagation();
            ui.edit(false);
            input.focus();
        })
        .child(head)
        .child(show(
            move || opening.milk.get() > 0.01,
            move || results(ui, list, rows, opening),
        ))
}

/// Points at another city with the arrow keys.
fn point(ui: Ui, list: List, rows: NodeRef, by: i32) {
    let n = untrack(|| list.with(|l| l.len())) as i32;
    if n > 0 {
        let to = (ui.pointed.get_untracked() as i32 + by).rem_euclid(n) as usize;
        ui.pointed.set(to);
        scroll_row_into_view(rows, to, ROW);
    }
}

/// What a click on a city or Enter does: it is what was looked for, so the search bar closes.
fn take(ui: Ui, c: &'static City) {
    let new = !ui.world.get_untracked() && !has(&ui.cities.get_untracked(), c);
    ui.choose(c);
    if new {
        // Not before its pin was there to see.
        set_timeout(Duration::from_millis(160), move || ui.seek(false));
    } else {
        ui.seek(false);
    }
}

/// The list in the open search bar. The bar uncovers it: it has its full height from the start.
fn results(ui: Ui, list: List, rows: NodeRef, opening: Opening) -> Div {
    let scrolled = signal(0.0_f32);
    let glide = animated(0.0_f32);
    effect(move || {
        let to = ui.pointed.get() as f32 * ROW;
        glide.to(to, Transition::ms(220).cubic_bezier(0.2, 0.9, 0.2, 1.0));
    });
    // Another list starts at its top, without going there.
    effect(move || {
        list.with(|_| ());
        untrack(|| {
            ui.pointed.set(0);
            glide.set(0.0);
            rows.scroll_to(0.0, 0.0);
        });
    });
    let tall = memo(move || list_height(ui, list));
    let words = move |s: Style| s.text_color(ui.pal.get().muted);
    div()
        .absolute()
        .left(0.0)
        .right(0.0)
        .top(HEIGHT)
        .cursor(CursorIcon::Default)
        .dyn_style(move |s| {
            let s = s.h(tall.get()).opacity(step(0.25, 0.85, opening.milk()));
            if ui.seeking.get() { s } else { s.pointer_events_none() }
        })
        .child(
            div()
                .absolute()
                .left(RULE)
                .right(RULE)
                .top(0.0)
                .h(1.0)
                .dyn_style(move |s| s.bg(ui.pal.get().ink.with_alpha(0.12))),
        )
        .child(
            div()
                .absolute()
                .inset(PAD)
                .overflow_hidden()
                .rounded(CORNER - PAD)
                .child(
                    div()
                        .absolute()
                        .left(0.0)
                        .right(0.0)
                        .h(ROW)
                        .rounded(CORNER - PAD)
                        .dyn_style(move |s| {
                            if list.with(|l| l.is_empty()) {
                                return s.hidden();
                            }
                            s.top(glide.get() - scrolled.get())
                                .bg(ui.pal.get().ink.with_alpha(0.11))
                        }),
                )
                .child(
                    virtual_list(
                        move || list.with(|l| l.len()),
                        ROW,
                        move |n| row(ui, list, n),
                    )
                    .absolute()
                    .inset(0.0)
                    .node_ref(rows)
                    .scrollbar_color(Color::TRANSPARENT)
                    .on_scrolled(move |at| scrolled.set_if_changed(at.y))
                    .access(|a| a.role(Role::ListBox).label("Cities")),
                ),
        )
        .child(show(
            move || list.with(|l| l.is_empty()),
            move || {
                div()
                    .absolute()
                    .inset(0.0)
                    .px(RULE)
                    .flex()
                    .items_center()
                    .text_size(TEXT)
                    .dyn_style(words)
                    .child(text(
                        "No city by that name. Try a bigger one nearby, or its country.",
                    ))
            },
        ))
}

/// A city in the list: pressing its pin keeps it or lets it go, pressing the rest takes it.
fn row(ui: Ui, list: List, n: usize) -> Div {
    let city = memo(move || list.with(|l| l.get(n).copied()));
    let kept = memo(move || city.get().is_some_and(|c| has(&ui.cities.get(), c)));
    let on = memo(move || ui.pointed.get() == n);
    let here = crate::time::here();
    let clock = memo(move || {
        ui.minute.get();
        city.get().map_or(String::new(), |c| {
            let zone = jiff::tz::TimeZone::get(c.zone).unwrap_or(jiff::tz::TimeZone::UTC);
            read(ui.now.get_untracked(), &zone, &here).clock()
        })
    });
    let hand = Interaction::new();
    let shown = follow(
        move || if on.get() || kept.get() { 1.0 } else { 0.0 },
        Spring::from_ratio(700.0, 0.7),
    );
    let pin = div()
        .size(28.0)
        .rounded(14.0_f32)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .interaction(hand)
        .dyn_style(move |s| {
            let (p, t) = (ui.pal.get(), shown.get());
            let under = match (hand.hovered(), on.get()) {
                (true, _) => 0.22,
                (_, true) => 0.12,
                _ => 0.0,
            };
            let s = s
                .text_color(if kept.get() { p.accent } else { p.ink })
                .bg(p.ink.with_alpha(under))
                .opacity(t.clamp(0.0, 1.0))
                .scale(0.5 + 0.5 * t);
            if t <= 0.01 { s.hidden() } else { s }
        })
        .child(icon(icons::KEEP, 18.0).dyn_style(move |s| {
            s.font_axis(b"FILL", if kept.get() { 1.0 } else { 0.0 })
        }))
        .access(move |a| {
            let what = if kept.get() { "Unpin" } else { "Pin" };
            let name = city.get().map_or("", |c| c.name);
            a.role(Role::Button).label(format!("{what} {name}"))
        })
        .on_click(move |e| {
            e.stop_propagation();
            let Some(c) = untrack(|| city.get()) else {
                return;
            };
            if untrack(|| kept.get()) {
                ui.unpin(c);
            } else {
                ui.add(c);
            }
        });
    div()
        .h(ROW)
        .pl(10.0_f32)
        .pr(6.0_f32)
        .flex()
        .items_center()
        .gap(10.0_f32)
        .cursor(CursorIcon::Pointer)
        .on_pointer_move(move |_| ui.pointed.set_if_changed(n))
        .child(
            div()
                .flex_1()
                .min_w(0.0)
                .overflow_hidden()
                .whitespace_nowrap()
                .child(
                    text(move || city.get().map_or("", |c| c.name))
                        .text_size(TEXT)
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    text(move || city.get().map_or("", |c| c.country))
                        .text_size(11.0_f32)
                        .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
                ),
        )
        .child(
            text(move || clock.get())
                .text_size(TEXT)
                .font_weight(FontWeight::MEDIUM),
        )
        // Its place is kept, so the times stay in one column.
        .child(div().w(28.0).h(28.0).flex_none().child(pin))
        .access(move |a| {
            a.role(Role::ListOption)
                .label(city.get().map_or("", |c| c.name))
                .selected(on.get())
        })
        .on_click(move |_| {
            if let Some(c) = untrack(|| city.get()) {
                take(ui, c);
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clear(a: Span, b: Span) -> bool {
        a.1 == 0.0 || b.1 == 0.0 || a.0 + a.1 <= b.0 + 0.01
    }

    const WIDTHS: [i32; 12] = [250, 300, 320, 360, 420, 480, 560, 640, 760, 900, 1120, 1600];

    /// How far the sections are at the bottom in a window this wide.
    fn low(w: f32) -> f32 {
        if w < NARROW { 1.0 } else { 0.0 }
    }

    #[test]
    fn controls_never_overlap_when_still() {
        for w in (250..=2000).map(|w| w as f32) {
            for t in [0.0, APART] {
                let l = layout(w, FIRST, t, 0.0, 0.0, low(w));
                assert!(clear(l.globe, l.search) && clear(l.search, l.end), "{w} {l:?}");
                if t > 0.0 {
                    let (all, delete) = (l.all.span(), l.delete.span());
                    assert!(l.search.1 < 0.01 && clear(l.globe, all), "{w} {l:?}");
                    assert!(clear(all, delete) && clear(delete, l.end), "{w} {l:?}");
                }
                if w >= NARROW {
                    let tabs = tabs(w, t);
                    assert!(clear(l.globe, tabs) && clear(tabs, l.end), "{w} {tabs:?} {l:?}");
                    assert!(if t > 0.0 { clear(tabs, l.all.span()) } else { clear(tabs, l.search) }, "{w} {tabs:?} {l:?}");
                }
            }
        }
    }

    #[test]
    fn the_search_opens_over_the_sections_from_where_its_button_is() {
        for w in [NARROW, 700.0, 760.0, 1120.0, 2000.0] {
            let (shut, open) = (layout(w, FIRST, 0.0, 0.0, 0.0, 0.0), layout(w, FIRST, 0.0, 1.0, 0.0, 0.0));
            let tabs = tabs(w, 0.0);
            assert_eq!(shut.search.1, HEIGHT);
            assert!((shut.search.0 + HEIGHT - open.search.0 - open.search.1).abs() < 0.01, "{w}");
            assert!(open.search.0 <= tabs.0 && clear(open.globe, open.search), "{w} {open:?}");
        }
        // In the middle where there is room.
        assert_eq!(tabs(1120.0, 0.0).0, 406.0);
    }

    #[test]
    fn the_open_search_bar_has_room_for_names() {
        for width in WIDTHS {
            let (w, left) = (width as f32, FIRST);
            let seek = if cramped(w, left) { 1.0 } else { 0.0 };
            let l = layout(w, left, 0.0, 1.0, seek, low(w));
            // It takes all there is after the window buttons, where that is less.
            assert!(l.search.1 >= LEAST.min(w - INSET - FIRST), "{w} {l:?}");
            assert!(l.search.0 + l.search.1 <= w - INSET + 0.01, "{w} {l:?}");
        }
        let l = layout(360.0, FIRST, 0.0, 1.0, 1.0, 1.0);
        assert_eq!(l.search, (l.globe.0, 360.0 - INSET - l.globe.0));
        // Over the world the way out stays free.
        for w in [320.0, 420.0, 600.0] {
            let l = layout(w, FIRST, 0.0, 1.0, 0.0, 1.0);
            assert!(l.search.1 >= 100.0 && clear(l.globe, l.search), "{w} {l:?}");
        }
    }

    #[test]
    fn delete_drops_out_of_edit_and_select_all_out_of_delete() {
        for width in [360.0, 900.0] {
            let start = layout(width, INSET, 0.0, 0.0, 0.0, 1.0);
            assert_eq!((start.delete.out, start.all.out), (0.0, 0.0));
            // Behind the button that they come out of there is nothing of them to see.
            assert!(start.delete.x >= start.end.0 && start.delete.end() <= start.end.0 + HEIGHT);
            let next = layout(width, INSET, NEXT, 0.0, 0.0, 1.0);
            assert!(next.delete.open > 0.8 && next.delete.open < 1.0 && next.all.out == 0.0);
            assert!(next.all.x >= next.delete.x && next.all.end() <= next.delete.x + HEIGHT);
            for n in 0..=40 {
                let l = layout(width, INSET, APART * n as f32 / 40.0, 0.0, 0.0, 1.0);
                // Edit stays as it is, and nothing gets thicker than it.
                assert_eq!(l.end, start.end);
                for p in [l.delete, l.all] {
                    assert!(p.h >= DROP && p.h <= HEIGHT && p.w >= DROP);
                }
            }
            let l = layout(width, INSET, APART, 0.0, 0.0, 1.0);
            assert!((l.end.0 - l.delete.end() - l.gap).abs() < 0.01);
            assert!((l.delete.x - l.all.end() - l.gap).abs() < 0.01);
            assert_eq!((l.delete.h, l.all.h), (HEIGHT, HEIGHT));
        }
    }

    #[test]
    fn the_parts_let_go_of_each_other() {
        for width in [360.0, 900.0] {
            let gap = layout(width, INSET, APART, 0.0, 0.0, 1.0).gap;
            assert_eq!(neck(-HEIGHT, gap, 22.0), 0.0);
            assert!(neck(0.0, gap, 22.0) > 20.0);
            assert_eq!(neck(gap, gap, 22.0), 0.0);
        }
    }
}
