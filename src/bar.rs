//! The controls over the main section, in water glass: the globe, the search bar, and Edit, which
//! splits into three.

use crate::cities::{self, City};
use crate::controls::{Drops, icon, press, swell, water};
use crate::metrics::{AFTER_LIGHTS, CONTROL, GAP, GLYPH, INSET, TEXT, TOOLBAR};
use crate::material::{Flow, mix, step};
use crate::time::read;
use crate::theme;
use crate::ui::{Ui, has};
use crate::world::ink;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;

const TOP: f32 = INSET;
const HEIGHT: f32 = CONTROL;
/// Edit and End are the same button and equally wide, so nothing about it changes when the others
/// come out of it.
const EDIT: f32 = 56.0;
const ALL: f32 = 92.0;
const DELETE: f32 = 92.0;
/// The tallest the glass and its shadow get.
const STRIP: f32 = TOOLBAR + 40.0;
const SEARCH: f32 = 320.0;
/// A search bar narrower than this is only its icon, until it is used.
const WRITABLE: f32 = 150.0;

/// Between controls that would not fit otherwise.
const CLOSE: f32 = 8.0;

/// How far the parts of Edit reach for each other, times the merge distance.
const NECK: f32 = 2.4;

/// The left edge and the width of a control. One without a width isn't there.
type Span = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    globe: Span,
    search: Span,
    end: Span,
    /// These two slide out from behind End as they are. The part that is still behind it isn't
    /// counted, so they get wider until they are out.
    all: Span,
    delete: Span,
    /// How wide they are when they are out.
    full: (f32, f32),
    /// Select all and Delete have no room for words.
    small: bool,
    /// Between the parts when they are out.
    gap: f32,
}

/// Where the globe is while the sidebar is `away`: after the window buttons and the button of the
/// sidebar, when those are in the main section. That button isn't there when the sidebar is `low`,
/// at the bottom of the window.
fn globe_at(away: f32, low: f32) -> f32 {
    mix(INSET, AFTER_LIGHTS + (CONTROL + GAP) * (1.0 - low), away)
}

fn first(ui: Ui) -> f32 {
    globe_at(ui.away(), ui.low.get().clamp(0.0, 1.0))
}

/// Where the globe button is, and the world view starts: left, top, right, bottom.
pub fn globe(ui: Ui) -> [f32; 4] {
    let x = first(ui);
    [x, TOP, x + HEIGHT, TOP + HEIGHT]
}

/// Where the controls are in a main section this wide, with the first of them at `left`. `split`
/// is how far Edit has come apart, and `seek` how far the search bar has taken over a bar that is
/// too narrow for both.
fn layout(width: f32, left: f32, split: f32, seek: f32) -> Layout {
    let right = width - INSET;
    let from = left + HEIGHT + GAP;
    // End stays where Edit was, so the same place starts and ends it.
    let end = (right - EDIT, EDIT);
    // The words of Select all and Delete go first where there is little room, then the search.
    let small = end.0 - ALL - DELETE - 3.0 * GAP - HEIGHT < from;
    let (all, delete) = if small { (HEIGHT, HEIGHT) } else { (ALL, DELETE) };
    let gap = if small { CLOSE } else { GAP };
    let delete = (end.0 - gap - delete, delete);
    let all = (delete.0 - gap - all, all);
    // In the narrowest windows the globe makes room for the parts of Edit.
    let stays = if all.0 < left + HEIGHT + 4.0 { 1.0 - split.clamp(0.0, 1.0) } else { 1.0 };
    let globe = (left, HEIGHT * stays);
    let search = |left_of: f32| {
        let mut from = from;
        let mut room = left_of - GAP - from;
        if room < HEIGHT {
            // Closer to the others it may still fit.
            from = left + HEIGHT + CLOSE;
            room = left_of - CLOSE - from;
        }
        if room < HEIGHT {
            return (from, 0.0);
        }
        let w = SEARCH.min(room);
        // Alone it is only as wide as its icon.
        let w = if w < 96.0 { HEIGHT } else { w };
        // In the middle of the section where there is room for that.
        let x = (width * 0.5 - w * 0.5).min(from + room - w).max(from);
        (x, w)
    };
    let go = |a: Span, b: Span, t: f32| (mix(a.0, b.0, t), mix(a.1, b.1, t).max(0.0));
    // They start behind End, and come out through it to the left.
    let out = |to: Span| {
        let x = mix(end.0, to.0, split);
        (x, to.1.min(end.0 + end.1 - x))
    };
    let still = go(search(end.0), search(all.0), split);
    Layout {
        globe,
        search: go(still, (left, (right - left).max(HEIGHT)), seek),
        end,
        all: out(all),
        delete: out(delete),
        full: (all.1, delete.1),
        small,
        gap,
    }
}

/// How far a piece reaches for the next one, where this is the room between them and `gap` is what
/// that ends up as: not at all while they are one, more the further they get apart, and no longer
/// once they have let go.
fn neck(room: f32, gap: f32, most: f32) -> f32 {
    most * step(-HEIGHT, -HEIGHT * 0.35, room) * (1.0 - step(gap * 0.5, gap * 0.95, room))
}

fn span(s: Style, (x, w): Span) -> Style {
    s.left(x).w(w)
}

fn boxed((x, w): Span) -> [f32; 4] {
    [x, TOP, w, HEIGHT]
}

/// A control without its glass: where it is pressed and what is on it.
fn control(i: Interaction, ink: Animated<f32>, at: impl Fn() -> Span + 'static) -> Div {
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
            let words = theme::ink(ink.get());
            let hover = if i.hovered() { 0.08 } else { 0.0 };
            s.text_color(words).bg(words.with_alpha(hover))
        })
}

/// One of the things that a control shows in turn, in its middle.
fn middle() -> Div {
    div()
        .absolute()
        .inset(0.0_f32)
        .flex()
        .items_center()
        .justify_center()
}

pub fn bar(ui: Ui) -> Div {
    // In a narrow window the search bar takes the place of the others while it is used.
    let cramped = memo(move || {
        let l = layout(ui.main_goal().0, first(ui), 0.0, 0.0);
        l.search.1 < WRITABLE
    });
    let seek = follow(
        move || {
            let used = ui.searching.get() || !ui.query.get().is_empty();
            if used && cramped.get() { 1.0 } else { 0.0 }
        },
        Spring::from_ratio(420.0, 1.0),
    );
    let at = memo(move || {
        let seek = seek.get().clamp(0.0, 1.0);
        layout(ui.main().0, first(ui), ui.split.get(), seek)
    });
    // The ones it takes the place of.
    let rest = move || 1.0 - step(0.0, 0.5, seek.get());
    let hands: [Interaction; 5] = std::array::from_fn(|_| Interaction::new());
    let swells = hands.map(|i| swell(ui, i));
    // The search bar swells while it is used, whatever the pointer does.
    let using = follow(
        move || {
            let on = ui.searching.get();
            if on { 1.5 * Flow::of(ui.mats.get().water.flow).loose() } else { 0.0 }
        },
        ui.home(),
    );

    // Over the map what is written on a control goes by what is behind it.
    let inks = [
        ink(ui, move || boxed(at.get().globe)),
        ink(ui, move || boxed(at.get().search)),
        ink(ui, move || boxed(at.get().end)),
        ink(ui, move || boxed(at.get().all)),
        ink(ui, move || boxed(at.get().delete)),
    ];

    let glass = water(ui, move || {
        let l = at.get();
        let t = ui.split.get();
        let mut drops = Drops {
            line: TOP + HEIGHT * 0.5,
            ..Drops::default()
        };
        let pieces = &mut drops.pieces;
        let mut put = |n: usize, (x, w): Span, by: f32, much: f32| {
            if w < 2.0 || much < 0.05 {
                return;
            }
            // A piece without room for its height gets smaller as a whole.
            let half = (HEIGHT * 0.5).min(w * 0.5) + by;
            pieces[n] = [
                x + w * 0.5,
                TOP + HEIGHT * 0.5,
                (w * 0.5 + by) * much,
                half * much,
            ];
        };
        let rest = rest();
        put(0, l.globe, swells[0].get(), rest);
        put(1, l.search, using.get(), 1.0);
        put(2, l.end, swells[2].get(), rest);
        if t > 0.0 {
            put(3, l.delete, swells[4].get(), rest);
            put(4, l.all, swells[3].get(), rest);
            // Each holds on to the one it comes out of until it is nearly there.
            let most = ui.mats.get().water.merge_distance * NECK;
            drops.reach[3] = neck(l.end.0 - l.delete.0 - l.delete.1, l.gap, most);
            drops.reach[4] = neck(l.delete.0 - l.all.0 - l.all.1, l.gap, most);
        }
        for (to, from) in drops.inks.iter_mut().zip([0, 1, 2, 4, 3]) {
            *to = inks[from].get();
        }
        drops
    })
    .absolute()
    .left(0.0)
    .top(0.0)
    .right(0.0)
    .h(STRIP);

    // The globe turns into the way out while the world view is open.
    let open = follow(
        move || if ui.world.get() { 1.0 } else { 0.0 },
        ui.home(),
    );
    let globe = control(hands[0], inks[0], move || at.get().globe)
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

    let end = control(hands[2], inks[2], move || at.get().end)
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
        .dyn_style(move |s| s.opacity(rest()))
        .disabled(move || !ui.editing.get() && ui.cities.get().is_empty())
        .access(move |a| {
            a.role(Role::Button).label(if ui.editing.get() {
                "End editing"
            } else {
                "Edit the list"
            })
        })
        .on_click(move |_| ui.edit(!ui.editing.get_untracked()));

    let small = memo(move || at.get().small);
    // What is written on them moves along with them, and shows once they are out.
    let words = move |part: fn(&Layout) -> (Span, f32)| {
        div()
            .absolute()
            .left(0.0)
            .top(0.0)
            .bottom(0.0)
            .flex()
            .items_center()
            .justify_center()
            .gap(5.0_f32)
            .dyn_style(move |s| {
                let l = at.get();
                let ((x, _), full) = part(&l);
                s.w(full).opacity(step(0.6, 0.95, (l.end.0 - x) / full))
            })
    };
    let all = control(hands[3], inks[3], move || at.get().all)
        .child(
            words(|l| (l.all, l.full.0))
                .child(
                    div()
                        .child(text(move || {
                            if ui.all_picked() { "Select none" } else { "Select all" }
                        }))
                        .dyn_style(move |s| if small.get() { s.hidden() } else { s }),
                )
                .child(icon(icons::SELECT_ALL, GLYPH).dyn_style(move |s| {
                    let s = s.opacity(if ui.all_picked() { 0.6 } else { 1.0_f32 });
                    if small.get() { s } else { s.hidden() }
                })),
        )
        .disabled(move || !ui.editing.get())
        .access(move |a| {
            a.role(Role::Button)
                .label(if ui.all_picked() { "Select none" } else { "Select all" })
        })
        .on_click(move |_| ui.pick_all());

    let nothing = memo(move || ui.picked.get().is_empty());
    let delete = control(hands[4], inks[4], move || at.get().delete)
        .child(
            words(|l| (l.delete, l.full.1))
                .child(
                    icon(icons::DELETE, 18.0)
                        .dyn_style(move |s| dim(s, nothing.get())),
                )
                .child(
                    div()
                        .child(text(move || match ui.picked.get().len() {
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
                .label(format!("Delete {}", ui.picked.get().len()))
        })
        .on_click(move |_| ui.delete_picked());

    div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .right(0.0)
        .h(STRIP)
        .pointer_events_none()
        .child(glass)
        .child(reachable(press(ui, globe), seek))
        .child(search(ui, inks[1], move || at.get().search))
        .child(shown(press(ui, all), ui))
        .child(shown(press(ui, delete), ui))
        .child(reachable(press(ui, end), seek))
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

/// The parts that Edit splits into can be pressed once they are out.
fn shown(d: Div, ui: Ui) -> Div {
    d.dyn_style(move |s| {
        if ui.editing.get() {
            s.pointer_events_auto()
        } else {
            s.pointer_events_none()
        }
    })
}

fn dim(s: Style, on: bool) -> Style {
    s.opacity(if on { 0.45 } else { 1.0_f32 })
}

/// What the search finds, and which of it Enter takes.
fn found(ui: Ui) -> Memo<Vec<&'static City>> {
    memo(move || cities::search(&ui.query.get(), 6))
}

fn search(ui: Ui, ink: Animated<f32>, at: impl Fn() -> Span + Copy + 'static) -> Div {
    let input = node_ref();
    let list = found(ui);
    let narrow = memo(move || at().1 < WRITABLE * 0.7);
    let idle = memo(move || ui.query.get().is_empty() && !ui.searching.get());
    div()
        .absolute()
        .top(TOP)
        .h(HEIGHT)
        .rounded(HEIGHT * 0.5)
        .flex()
        .items_center()
        .pointer_events_auto()
        .cursor(CursorIcon::Text)
        .overflow_hidden()
        .dyn_style(move |s| {
            let s = span(s, at()).text_color(theme::ink(ink.get()));
            if at().1 < 20.0 { s.hidden() } else { s }
        })
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| {
            // Too narrow to write in while Edit is split: that ends first.
            if untrack(|| narrow.get()) {
                ui.edit(false);
            }
            input.focus();
        })
        // In the middle of the round button that is left where there is little room.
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
                .access(|a| a.label("Search for a city"))
                .on_focus_change(move |on| ui.searching.set(on))
                .on_key_down(move |e| {
                    match &e.key {
                        Key::Named(NamedKey::Escape) => {
                            if ui.query.get_untracked().is_empty() {
                                input.blur();
                            } else {
                                ui.query.set(String::new());
                            }
                        }
                        Key::Named(NamedKey::ArrowDown) => pointed(ui, list, 1),
                        Key::Named(NamedKey::ArrowUp) => pointed(ui, list, -1),
                        Key::Named(NamedKey::Enter) => {
                            let list = untrack(|| list.get());
                            if let Some(c) = list.get(ui.pointed.get_untracked()) {
                                ui.choose(c);
                            }
                        }
                        _ => return,
                    }
                    e.prevent_default();
                    e.stop_propagation();
                }),
        )
        .child(
            show(
                move || !ui.query.get().is_empty(),
                move || {
                    let b = div()
                        .size(24.0)
                        .mr(6.0)
                        .rounded(12.0_f32)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(icons::CLOSE, 16.0))
                        .access(|a| a.role(Role::Button).label("Clear the search"))
                        .on_click(move |_| ui.query.set(String::new()));
                    press(ui, b)
                },
            ),
        )
}

fn pointed(ui: Ui, list: Memo<Vec<&'static City>>, by: i32) {
    let n = untrack(|| list.get()).len() as i32;
    if n > 0 {
        let to = (ui.pointed.get_untracked() as i32 + by).rem_euclid(n);
        ui.pointed.set(to as usize);
    }
}

/// The cities that were found, on a solid sheet under the search bar.
pub fn results(ui: Ui) -> Show {
    const ROW: f32 = 40.0;
    let list = found(ui);
    effect(move || {
        ui.query.get();
        ui.pointed.set(0);
    });
    show(
        move || !ui.query.get().trim().is_empty(),
        move || {
            let here = crate::time::here();
            let rows = for_each(
                move || list.get(),
                |c| (c.name, c.zone, c.lat.to_bits()),
                move |c| {
                    let zone = jiff::tz::TimeZone::get(c.zone).unwrap_or(jiff::tz::TimeZone::UTC);
                    let here = here.clone();
                    let index =
                        memo(move || list.get().iter().position(|l| std::ptr::eq(*l, c)));
                    div()
                        .h(ROW)
                        .px(10.0_f32)
                        .rounded(8.0_f32)
                        .flex()
                        .items_center()
                        .gap(10.0_f32)
                        .cursor(CursorIcon::Pointer)
                        .dyn_style(move |s| {
                            let on = index.get() == Some(ui.pointed.get());
                            let p = ui.pal.get();
                            s.bg(if on { p.raised } else { p.card })
                        })
                        .on_pointer_move(move |_| {
                            if let Some(i) = untrack(|| index.get()) {
                                ui.pointed.set_if_changed(i);
                            }
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w(0.0)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(text(c.name).text_size(TEXT).font_weight(FontWeight::SEMIBOLD))
                                .child(
                                    text(c.country)
                                        .text_size(11.0_f32)
                                        .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
                                ),
                        )
                        .child(
                            text(move || {
                                ui.minute.get();
                                read(ui.now.get_untracked(), &zone, &here).clock()
                            })
                            .text_size(TEXT)
                            .font_weight(FontWeight::MEDIUM),
                        )
                        .child(
                            icon(icons::CHECK, 16.0).dyn_style(move |s| {
                                let on = has(&ui.cities.get(), c);
                                let s = s.text_color(ui.pal.get().accent);
                                if on { s } else { s.hidden() }
                            }),
                        )
                        .access(move |a| a.role(Role::ListOption).label(c.name))
                        .on_click(move |_| ui.choose(c))
                },
            );
            div()
                .absolute()
                .top(TOOLBAR)
                .p(5.0_f32)
                .rounded(13.0_f32)
                .overflow_y_scroll()
                .shadow(BoxShadow {
                    offset_x: 0.0,
                    offset_y: 12.0,
                    blur: 36.0,
                    spread: 0.0,
                    color: rgba(0x00000052),
                    inset: false,
                })
                .on_pointer_down(|e| e.stop_propagation())
                .dyn_style(move |s| {
                    let (w, h) = ui.main();
                    let at = layout(w, first(ui), ui.split.get(), 0.0).search;
                    // Never narrower than its names need.
                    let wide = at.1.max(300.0).min((w - 2.0 * INSET).max(80.0));
                    let x = at.0 + (at.1 - wide) * 0.5;
                    s.left(x.min(w - INSET - wide).max(INSET))
                        .w(wide)
                        .max_h((h - TOOLBAR - INSET - ui.floor()).max(60.0))
                        .bg(ui.pal.get().card)
                })
                .child(rows)
                .child(show(
                    move || list.get().is_empty(),
                    move || {
                        div()
                            .px(10.0_f32)
                            .py(10.0_f32)
                            .text_size(TEXT)
                            .dyn_style(move |s| s.text_color(ui.pal.get().muted))
                            .child(text(
                                "No city by that name. Try a bigger one nearby, or its country.",
                            ))
                    },
                ))
        },
    )
    .enter(|s| s.opacity(0.0_f32).translate_y(-6.0_f32))
    .exit(|s| s.opacity(0.0_f32).translate_y(-6.0_f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clear(a: Span, b: Span) -> bool {
        a.1 == 0.0 || b.1 == 0.0 || a.0 + a.1 <= b.0 + 0.01
    }

    #[test]
    fn controls_never_overlap_when_still() {
        for width in [250, 300, 320, 360, 420, 480, 560, 640, 760, 900, 1120, 1600] {
            // Without the sidebar, with it, and with it at the bottom.
            for (away, low) in [(1.0, 0.0), (0.0, 0.0), (1.0, 1.0)] {
                let (w, left) = (width as f32, globe_at(away, low));
                let l = layout(w, left, 0.0, 0.0);
                assert!(clear(l.globe, l.search) && clear(l.search, l.end), "{w} {l:?}");
                let l = layout(w, left, 1.0, 0.0);
                assert!(clear(l.globe, l.search) && clear(l.search, l.all), "{w} {l:?}");
                assert!(clear(l.all, l.delete) && clear(l.delete, l.end), "{w} {l:?}");
                assert!(clear(l.globe, l.all), "{w} {l:?}");
            }
        }
    }

    #[test]
    fn the_search_bar_is_in_the_middle_when_it_fits() {
        let l = layout(1000.0, INSET, 0.0, 0.0);
        assert_eq!(l.search, (340.0, SEARCH));
    }

    #[test]
    fn a_used_search_bar_takes_all_of_a_narrow_window() {
        let l = layout(360.0, globe_at(1.0, 1.0), 0.0, 1.0);
        assert_eq!(l.search, (l.globe.0, 360.0 - INSET - l.globe.0));
        assert!(l.search.1 >= WRITABLE);
    }

    #[test]
    fn the_parts_come_out_of_edit_without_changing_it() {
        for width in [360.0, 900.0] {
            let l = layout(width, INSET, 0.0, 0.0);
            let right = l.end.0 + l.end.1;
            for n in 0..=20 {
                let l2 = layout(width, INSET, n as f32 / 20.0, 0.0);
                assert_eq!(l2.end, l.end);
                for (part, full) in [(l2.all, l2.full.0), (l2.delete, l2.full.1)] {
                    // What is out is whole, and what isn't out yet doesn't look out on the right.
                    assert!(part.0 <= l.end.0 && part.0 + part.1 <= right + 0.01);
                    assert!(part.1 <= full && (part.1 == full || part.0 + full >= right - 0.01));
                }
            }
        }
    }

    #[test]
    fn the_parts_let_go_of_each_other() {
        for width in [360.0, 900.0] {
            let gap = layout(width, INSET, 1.0, 0.0).gap;
            assert_eq!(neck(-HEIGHT, gap, 24.0), 0.0);
            assert!(neck(0.0, gap, 24.0) > 20.0);
            assert_eq!(neck(gap, gap, 24.0), 0.0);
        }
    }
}
