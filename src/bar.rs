//! The controls over the main section, in water glass: the globe, the search bar, and Edit, which
//! splits into three.

use crate::cities::{self, City};
use crate::controls::{PIECES, icon, press, swell, water};
use crate::time::read;
use crate::theme;
use crate::ui::{Ui, has};
use crate::world::ink;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;

const LEFT: f32 = 24.0;
const TOP: f32 = 20.0;
const HEIGHT: f32 = 48.0;
const GAP: f32 = 12.0;
const EDIT: f32 = 76.0;
const END: f32 = 72.0;
const ALL: f32 = 120.0;
const DELETE: f32 = 112.0;
/// The tallest the glass and its shadow get.
const STRIP: f32 = 128.0;
const SEARCH: f32 = 400.0;

pub const BOTTOM: f32 = TOP + HEIGHT;
/// Where the globe button is, and the world view starts: left, top, right, bottom.
pub const GLOBE: [f32; 4] = [LEFT, TOP, LEFT + HEIGHT, TOP + HEIGHT];

/// The left edge and the width of a control.
type Span = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    globe: Span,
    search: Span,
    end: Span,
    all: Span,
    delete: Span,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Where the controls are in a main section this wide, `split` of the way from Edit to its three
/// parts.
fn layout(width: f32, split: f32) -> Layout {
    let right = width - LEFT;
    let gap = if width < 500.0 { 8.0 } else { GAP };
    let globe = (LEFT, HEIGHT);
    let edit = (right - EDIT, EDIT);
    // End stays where Edit was, so the same place starts and ends it.
    let end = (right - END, END);
    let delete = (end.0 - gap - DELETE, DELETE);
    let all = (delete.0 - gap - ALL, ALL);
    let search = |left_of: f32| {
        let (from, to) = (globe.0 + globe.1 + gap, left_of - gap);
        let w = SEARCH.min(to - from).max(HEIGHT);
        // In the middle of the section where there is room for that.
        let x = (width * 0.5 - w * 0.5).min(to - w).max(from);
        (x, w)
    };
    let go = |a: Span, b: Span| (mix(a.0, b.0, split), mix(a.1, b.1, split));
    // All three come out of Edit. Inside it they are a little smaller, so its outline stays.
    let inside = (edit.0 + 2.0, EDIT - 4.0);
    Layout {
        globe,
        search: go(search(edit.0), search(all.0)),
        end: go(edit, end),
        all: go(inside, all),
        delete: go(inside, delete),
    }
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
        .text_size(15.0_f32)
        .font_weight(FontWeight::MEDIUM)
        .interaction(i)
        .dyn_style(move |s| span(s, at()))
        .on_pointer_down(|e| e.stop_propagation())
        .dyn_style(move |s| s.text_color(theme::ink(ink.get())))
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

fn step(from: f32, to: f32, t: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn bar(ui: Ui) -> Div {
    let at = memo(move || layout(ui.main().0, ui.split.get()));
    let hands: [Interaction; 5] = std::array::from_fn(|_| Interaction::new());
    let swells = hands.map(|i| swell(ui, i));
    // The search bar swells while it is used, whatever the pointer does.
    let using = follow(
        move || if ui.searching.get() { 2.0 } else { 0.0 },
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
        let mut pieces = [[0.0; 4]; PIECES];
        let mut put = |n: usize, (x, w): Span, by: f32| {
            let half = HEIGHT * 0.5 + by;
            pieces[n] = [x + w * 0.5, TOP + HEIGHT * 0.5, w * 0.5 + by, half];
        };
        put(0, l.globe, swells[0].get());
        put(1, l.search, using.get());
        put(2, l.end, swells[2].get());
        if t > 0.0 {
            put(3, l.all, swells[3].get());
            put(4, l.delete, swells[4].get());
        }
        // They hold on to each other while they split, and are crisp when they are done.
        let mut on = [0.0; PIECES];
        on.iter_mut().zip(inks).for_each(|(o, i)| *o = i.get());
        (pieces, on, (1.0 - step(0.8, 1.0, t)) * step(0.0, 0.05, t))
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
            middle().child(icon(icons::PUBLIC, 24.0)).dyn_style(move |s| {
                let t = open.get();
                s.opacity(1.0 - step(0.1, 0.6, t))
                    .rotate(t * 60.0)
                    .scale(1.0 - 0.3 * t)
            }),
        )
        .child(middle().child(icon(icons::CLOSE, 24.0)).dyn_style(move |s| {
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
        .on_click(move |_| ui.open_world(!ui.world.get_untracked()));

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
        .disabled(move || !ui.editing.get() && ui.cities.get().is_empty())
        .access(move |a| {
            a.role(Role::Button).label(if ui.editing.get() {
                "End editing"
            } else {
                "Edit the list"
            })
        })
        .on_click(move |_| ui.edit(!ui.editing.get_untracked()));

    let all = control(hands[3], inks[3], move || at.get().all)
        .dyn_style(move |s| parts(s, ui))
        .child(text(move || {
            if ui.all_picked() {
                "Select none"
            } else {
                "Select all"
            }
            .to_string()
        }))
        .disabled(move || !ui.editing.get())
        .access(|a| a.role(Role::Button))
        .on_click(move |_| ui.pick_all());

    let nothing = memo(move || ui.picked.get().is_empty());
    let delete = control(hands[4], inks[4], move || at.get().delete)
        .dyn_style(move |s| parts(s, ui))
        .gap(6.0_f32)
        .child(icon(icons::DELETE, 20.0).dyn_style(move |s| dim(s, nothing.get())))
        .child(
            text(move || match ui.picked.get().len() {
                0 => "Delete".to_string(),
                n => format!("Delete {n}"),
            })
            .dyn_style(move |s| dim(s, nothing.get())),
        )
        .disabled(move || !ui.editing.get() || nothing.get())
        .access(|a| a.role(Role::Button))
        .on_click(move |_| ui.delete_picked());

    div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .right(0.0)
        .h(STRIP)
        .pointer_events_none()
        .child(glass)
        .child(press(ui, globe).pointer_events_auto())
        .child(search(ui, inks[1], move || at.get().search))
        .child(shown(press(ui, all), ui))
        .child(shown(press(ui, delete), ui))
        .child(press(ui, end).pointer_events_auto())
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

fn parts(s: Style, ui: Ui) -> Style {
    s.opacity(step(0.35, 0.85, ui.split.get()))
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
    let narrow = memo(move || at().1 < 150.0);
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
        .dyn_style(move |s| span(s, at()).text_color(theme::ink(ink.get())))
        .on_pointer_down(|e| e.stop_propagation())
        .on_click(move |_| {
            // Too narrow to write in while Edit is split: that ends first.
            if untrack(|| narrow.get()) {
                ui.edit(false);
            }
            input.focus();
        })
        .child(icon(icons::SEARCH, 22.0).ml(13.0))
        // The input's own is too faint to read over glass, so it only shows while writing.
        .child(
            div()
                .absolute()
                .left(45.0)
                .top(0.0)
                .bottom(0.0)
                .flex()
                .items_center()
                .font_weight(FontWeight::MEDIUM)
                .text_size(15.0_f32)
                .whitespace_nowrap()
                .pointer_events_none()
                .dyn_style(move |s| {
                    if narrow.get() || !idle.get() {
                        s.hidden()
                    } else {
                        s.opacity(0.8_f32)
                    }
                })
                .child("Search for a city"),
        )
        .child(
            text_input()
                .node_ref(input)
                .value(ui.query)
                .placeholder("Search for a city")
                .flex_1()
                .min_w(0.0)
                .ml(10.0)
                .text_size(15.0_f32)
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
                        .size(32.0)
                        .mr(8.0)
                        .rounded(16.0_f32)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(icons::CLOSE, 18.0))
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
    const ROW: f32 = 52.0;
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
                        .px(14.0_f32)
                        .rounded(18.0_f32)
                        .flex()
                        .items_center()
                        .gap(12.0_f32)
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
                                .child(text(c.name).text_size(15.0_f32).font_weight(FontWeight::SEMIBOLD))
                                .child(
                                    text(c.country)
                                        .text_size(13.0_f32)
                                        .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
                                ),
                        )
                        .child(
                            text(move || {
                                ui.minute.get();
                                read(ui.now.get_untracked(), &zone, &here).clock()
                            })
                            .text_size(15.0_f32)
                            .font_weight(FontWeight::MEDIUM),
                        )
                        .child(
                            icon(icons::CHECK, 20.0).dyn_style(move |s| {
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
                .top(BOTTOM + 10.0)
                .p(8.0_f32)
                .rounded(26.0_f32)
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
                    let (w, l) = (ui.main().0, layout(ui.main().0, ui.split.get()));
                    // Never narrower than its names need.
                    let wide = l.search.1.max(320.0).min(w - 2.0 * LEFT);
                    let x = (l.search.0 + (l.search.1 - wide) * 0.5).clamp(LEFT, w - LEFT - wide);
                    s.left(x).w(wide).bg(ui.pal.get().card)
                })
                .child(rows)
                .child(show(
                    move || list.get().is_empty(),
                    move || {
                        div()
                            .px(14.0_f32)
                            .py(14.0_f32)
                            .text_size(15.0_f32)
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
        a.0 + a.1 <= b.0 + 0.01
    }

    #[test]
    fn controls_never_overlap_when_still() {
        for width in [480, 560, 640, 760, 872, 1040, 1600] {
            let w = width as f32;
            let l = layout(w, 0.0);
            assert!(clear(l.globe, l.search) && clear(l.search, l.end), "{w} {l:?}");
            let l = layout(w, 1.0);
            assert!(clear(l.globe, l.search) && clear(l.search, l.all), "{w} {l:?}");
            assert!(clear(l.all, l.delete) && clear(l.delete, l.end), "{w} {l:?}");
        }
    }

    #[test]
    fn the_search_bar_is_in_the_middle_when_it_fits() {
        let l = layout(1000.0, 0.0);
        assert_eq!(l.search.0 + l.search.1 * 0.5, 500.0);
    }

    #[test]
    fn edit_holds_all_three_parts() {
        let l = layout(872.0, 0.0);
        for part in [l.all, l.delete] {
            assert!(part.0 >= l.end.0 && part.0 + part.1 <= l.end.0 + l.end.1);
        }
        // And ends where it started.
        let open = layout(872.0, 1.0);
        assert_eq!(open.end.0 + open.end.1, l.end.0 + l.end.1);
    }
}
