//! The city clocks: solid cards in a grid that scrolls under the controls.

use crate::cities::City;
use crate::controls::{icon, press, ringed};
use crate::face::face;
use crate::material::Flow;
use crate::theme::Palette;
use crate::time::read;
use crate::metrics::{CONTROL, TEXT, TOOLBAR};
use crate::sidebar::move_window;
use crate::ui::{Ui, corners, has, rounded};
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;

const GAP: f32 = 16.0;
const NARROWEST: f32 = 232.0;
/// Where the first row starts.
const ABOVE: f32 = TOOLBAR + 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Grid {
    margin: f32,
    columns: usize,
    width: f32,
    disc: f32,
    height: f32,
}

impl Grid {
    fn new(room: f32) -> Self {
        let margin = if room < 400.0 { 12.0 } else { 20.0 };
        let inner = (room - 2.0 * margin).max(120.0);
        let columns = ((inner + GAP) / (NARROWEST + GAP)).floor().max(1.0);
        let width = (inner - GAP * (columns - 1.0)) / columns;
        let disc = (width * 0.64).clamp(80.0, 176.0).round();
        Self {
            margin,
            columns: columns as usize,
            width,
            disc,
            height: 22.0 + disc + 16.0 + 24.0 + 22.0 + 20.0,
        }
    }

    fn at(&self, n: usize) -> (f32, f32) {
        let (column, row) = (n % self.columns, n / self.columns);
        (
            self.margin + column as f32 * (self.width + GAP),
            row as f32 * (self.height + GAP),
        )
    }

    /// Which place the middle of a card at this corner is over.
    fn place(&self, (x, y): (f32, f32), count: usize) -> usize {
        let column = ((x - self.margin + self.width * 0.5) / (self.width + GAP)).floor();
        let row = ((y + self.height * 0.5) / (self.height + GAP)).floor();
        let column = column.clamp(0.0, (self.columns - 1) as f32) as usize;
        (row.max(0.0) as usize * self.columns + column).min(count.saturating_sub(1))
    }

    fn tall(&self, count: usize) -> f32 {
        let rows = count.div_ceil(self.columns) as f32;
        (rows * (self.height + GAP) - GAP).max(0.0)
    }
}

#[derive(ShaderParams, Clone, Copy)]
struct VeilParams {
    color: Color,
    hold: f32,
    strength: f32,
    up: f32,
}

static VEIL: Shader<VeilParams> = Shader::new("veil", include_str!("shaders/veil.wgsl"));

pub fn cards(ui: Ui) -> Div {
    let grid = memo(move || Grid::new(ui.main_goal().0));
    let list = div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .bottom(0.0)
        .overflow_y_scroll()
        // The main section's own corners don't reach what scrolls in here.
        .scrollbar_color(Color::TRANSPARENT)
        .dyn_style(move |s| rounded(s, corners(ui)).w(ui.main().0))
        .child(
            div()
                .relative()
                .dyn_style(move |s| {
                    let tall = grid.get().tall(ui.cities.get().len());
                    s.w(ui.main().0).h(ABOVE + tall + 24.0 + ui.floor())
                })
                .child(
                    for_each(
                        move || ui.cities.get(),
                        |c| std::ptr::from_ref(*c) as usize,
                        move |c| card(ui, c, grid),
                    )
                    .enter(|s| s.opacity(0.0_f32).scale(0.86_f32))
                    .exit(|s| s.opacity(0.0_f32).scale(0.86_f32))
                    .transition(Transition::ms(220).cubic_bezier(0.1, 0.9, 0.2, 1.0)),
                ),
        );

    let veil = move |up: bool, tall: f32| {
        shader(move || {
            VEIL.params(VeilParams {
                color: ui.pal.get().ground,
                hold: if up { 0.1 } else { 0.42 },
                strength: if up { 0.94 } else { 0.9 },
                up: if up { 1.0 } else { 0.0 },
            })
        })
        .absolute()
        .left(0.0)
        .right(0.0)
        .h(tall)
        .pointer_events_none()
    };

    div()
        .absolute()
        .inset(0.0)
        // Under the open world view there is nothing to see or to reach.
        .dyn_style(move |s| {
            if ui.world.get() && ui.lead.get().min(ui.trail.get()) > 0.999 {
                s.hidden()
            } else {
                s
            }
        })
        .child(list)
        .child(veil(false, TOOLBAR + 18.0).top(0.0))
        .child(veil(true, 56.0).bottom(0.0))
        // Over the cards, the window moves by its top edge.
        .child(
            div()
                .absolute()
                .left(0.0)
                .right(0.0)
                .top(0.0)
                .h(TOOLBAR)
                .on_pointer_down(move_window),
        )
        .child(show(
            move || ui.cities.get().is_empty() && !ui.world.get(),
            move || {
                div()
                    .absolute()
                    .inset(0.0)
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(6.0_f32)
                    .px(24.0_f32)
                    .dyn_style(move |s| s.pb(ui.floor()))
                    .pointer_events_none()
                    .child(
                        text("No cities yet")
                            .text_size(22.0_f32)
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        text("Search for one above, then press Enter to add it.")
                            .text_size(TEXT)
                            .text_align(TextAlign::Center)
                            .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
                    )
            },
        ))
}

fn card(ui: Ui, c: &'static City, grid: Memo<Grid>) -> Div {
    let index = memo(move || ui.cities.get().iter().position(|l| std::ptr::eq(*l, c)));
    let picked = memo(move || has(&ui.picked.get(), c));
    let held = signal(false);
    let first = untrack(|| grid.get());
    let place = animated(first.at(untrack(|| index.get()).unwrap_or(0)));
    let width = animated(first.width);

    // To its place in the grid: with the window while that is resized, and on a spring otherwise.
    let last = std::cell::Cell::new(ui.size.get_untracked());
    effect(move || {
        let (g, size) = (grid.get(), ui.size.get());
        let resized = last.replace(size) != size;
        let Some(n) = index.get() else {
            return;
        };
        if held.get() {
            return;
        }
        untrack(|| {
            if resized {
                place.set(g.at(n));
                width.set(g.width);
            } else {
                place.spring_to(g.at(n), ui.home());
                width.spring_to(g.width, ui.home());
            }
        });
    });

    let zone = jiff::tz::TimeZone::get(c.zone).unwrap_or(jiff::tz::TimeZone::UTC);
    let here = crate::time::here();
    let reading = memo(move || {
        ui.minute.get();
        read(ui.now.get_untracked(), &zone, &here)
    });
    let i = Interaction::new();
    let lift = follow(
        move || if held.get() { 1.0 } else { 0.0 },
        Flow::of(ui.mats.get_untracked().flat.flow).held(),
    );
    let from = std::cell::Cell::new((0.0, 0.0));

    let look = move |p: &Palette| {
        if picked.get() || held.get() || (ui.editing.get() && i.hovered()) {
            p.raised
        } else {
            p.card
        }
    };
    let body = div()
        .absolute()
        .flex()
        .flex_col()
        .items_center()
        .whitespace_nowrap()
        .interaction(i)
        .dyn_style(move |s| {
            let ((x, y), g, t) = (place.get(), grid.get(), lift.get());
            let p = ui.pal.get();
            s.left(x)
                .top(y + ABOVE)
                .w(width.get())
                .h(g.height)
                .pt(22.0_f32)
                .rounded(ui.mats.get().flat.radius())
                .bg(look(&p))
                .scale(1.0 + 0.025 * t)
                .z_index(if held.get() || t > 0.01 { 1 } else { 0 })
                .shadow(BoxShadow {
                    offset_x: 0.0,
                    offset_y: 14.0 * t,
                    blur: 34.0 * t,
                    spread: 0.0,
                    color: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.3 * t },
                    inset: false,
                })
        })
        .child(
            face(ui, move || reading.get(), (c.lat, c.lon))
                .flex_none()
                .dyn_style(move |s| s.size(grid.get().disc)),
        )
        .child(
            div()
                .mt(16.0)
                .h(24.0)
                .max_w(Length::Percent(88.0))
                .overflow_hidden()
                .text_size(18.0_f32)
                .line_height(LineHeight::Px(24.0))
                .font_weight(FontWeight::SEMIBOLD)
                .font_axis(b"wdth", 108.0)
                .child(c.name),
        )
        .child(
            div()
                .h(22.0)
                .flex()
                .items_center()
                .gap(7.0_f32)
                .text_size(14.0_f32)
                .line_height(LineHeight::Px(22.0))
                .child(text(move || reading.get().clock()).font_weight(FontWeight::SEMIBOLD))
                .child(
                    text(move || reading.get().difference())
                        .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
                ),
        )
        .child(mark(ui, picked))
        .access(move |a| {
            let r = reading.get();
            let a = a.label(format!("{}, {}, {}", c.name, r.clock(), r.difference()));
            if ui.editing.get() {
                a.role(Role::Checkbox).checked(picked.get())
            } else {
                a.role(Role::Group)
            }
        })
        .on_click(move |_| {
            if ui.editing.get_untracked() {
                ui.pick(c);
            }
        })
        .on_grab(move |e| {
            if !ui.editing.get_untracked() {
                return;
            }
            match e.phase {
                GrabPhase::Start => {
                    from.set(place.get_untracked());
                    held.set(true);
                }
                GrabPhase::Move => {
                    let (x, y) = from.get();
                    let to = (x + e.total.x, y + e.total.y);
                    let flow = Flow::of(ui.mats.get_untracked().flat.flow);
                    place.spring_to(to, flow.held());
                    let n = ui.cities.get_untracked().len();
                    let to = untrack(|| grid.get()).place(to, n);
                    if let Some(now) = untrack(|| index.get()).filter(|now| *now != to) {
                        ui.cities.update(|l| {
                            let c = l.remove(now);
                            l.insert(to, c);
                        });
                    }
                }
                GrabPhase::End | GrabPhase::Cancel => {
                    held.set(false);
                    ui.keep();
                }
            }
        });
    // It is something to press only while pressing it does something.
    let ring = signal(false);
    body.on_focus_visible(move |v| ring.set(v))
        .focusable()
        .dyn_style(move |s| {
            let s = if ui.editing.get() {
                s.cursor(CursorIcon::Pointer)
            } else {
                s
            };
            if ring.get() {
                ringed(s, ui)
            } else {
                s
            }
        })
}

/// Whether a card is picked, while cities can be.
fn mark(ui: Ui, picked: Memo<bool>) -> Div {
    let on = follow(
        move || if picked.get() { 1.0 } else { 0.0 },
        ui.home(),
    );
    div()
        .absolute()
        .top(12.0)
        .right(12.0)
        .size(24.0)
        .rounded(12.0_f32)
        .border(2.0_f32)
        .flex()
        .items_center()
        .justify_center()
        .pointer_events_none()
        .dyn_style(move |s| {
            let (p, t) = (ui.pal.get(), ui.split.get());
            if t <= 0.0 {
                return s.hidden();
            }
            let k = on.get().clamp(0.0, 1.0);
            s.opacity(t)
                .scale(0.6 + 0.4 * t)
                .bg(p.accent.with_alpha(k))
                .border_color(p.muted.mix(p.accent, k))
                .text_color(p.ground)
        })
        .child(icon(icons::CHECK, 16.0).dyn_style(move |s| {
            let k = on.get();
            s.opacity(k.clamp(0.0, 1.0)).scale(0.5 + 0.5 * k)
        }))
}

/// Brings back what was just deleted.
pub fn undo(ui: Ui) -> Show {
    let count = move || {
        let (before, now) = (ui.deleted.get().unwrap_or_default(), ui.cities.get());
        before.iter().filter(|c| !has(&now, c)).count()
    };
    show(
        move || ui.deleted.get().is_some(),
        move || {
            let b = div()
                .h(28.0)
                .px(12.0_f32)
                .rounded(14.0_f32)
                .flex()
                .items_center()
                .font_weight(FontWeight::SEMIBOLD)
                .dyn_style(move |s| {
                    let p = ui.pal.get();
                    s.bg(p.accent).text_color(p.ground)
                })
                .child("Undo")
                .access(|a| a.role(Role::Button))
                .on_click(move |_| ui.undo());
            div()
                .absolute()
                .left(0.0)
                .right(0.0)
                .dyn_style(move |s| s.bottom(16.0 + ui.floor()))
                .flex()
                .justify_center()
                .pointer_events_none()
                .child(
                    div()
                        .h(CONTROL)
                        .pl(16.0_f32)
                        .pr(4.0_f32)
                        .rounded(CONTROL * 0.5)
                        .flex()
                        .items_center()
                        .gap(12.0_f32)
                        .whitespace_nowrap()
                        .text_size(TEXT)
                        .font_weight(FontWeight::MEDIUM)
                        .pointer_events_auto()
                        .shadow(BoxShadow {
                            offset_x: 0.0,
                            offset_y: 8.0,
                            blur: 28.0,
                            spread: 0.0,
                            color: rgba(0x00000052),
                            inset: false,
                        })
                        .dyn_style(move |s| s.bg(ui.pal.get().raised))
                        .child(text(move || match count() {
                            1 => "1 city deleted".to_string(),
                            n => format!("{n} cities deleted"),
                        }))
                        .child(press(ui, b)),
                )
        },
    )
    .enter(|s| s.opacity(0.0_f32).translate_y(16.0_f32))
    .exit(|s| s.opacity(0.0_f32).translate_y(16.0_f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_the_section() {
        for room in [200, 280, 360, 480, 640, 900, 1120, 1700] {
            let g = Grid::new(room as f32);
            let right = g.at(g.columns - 1).0 + g.width;
            assert!((right - (room as f32 - g.margin)).abs() < 0.1, "{room} {g:?}");
            assert!(g.columns == 1 || g.width >= NARROWEST - 0.1);
            assert!(g.disc <= g.width);
        }
        // The window opens with three, as in the sketch.
        assert_eq!(Grid::new(900.0).columns, 3);
    }

    #[test]
    fn a_card_belongs_where_its_middle_is() {
        let g = Grid::new(900.0);
        for n in 0..9 {
            let (x, y) = g.at(n);
            assert_eq!(g.place((x, y), 9), n);
            assert_eq!(g.place((x + g.width * 0.4, y - 20.0), 9), n);
        }
        assert_eq!(g.place((-900.0, 9000.0), 9), 8);
        assert_eq!(g.place((0.0, 0.0), 0), 0);
    }

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&VEIL).unwrap();
    }
}
