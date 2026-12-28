//! The city clocks: solid cards in a grid that scrolls under the controls. In a narrow window they
//! are wide and low, one below the other, with the clock on the left.

use crate::cities::City;
use crate::controls::{icon, press, ringed};
use crate::edges::{Melt, cut, melting};
use crate::face::face;
use crate::material::{Flow, mix, step};
use crate::sky::{self, Place};
use crate::theme::on_sky;
use crate::time::{Reading, read};
use crate::metrics::{CONTROL, TEXT, TOOLBAR};
use crate::ui::{CONTROLS, FACES, FONT, LIFTED, OVER, Ui, corner, has};
use crate::world::LAND;
use anti_webui::core::svg::measure_text;
use anti_webui::prelude::*;
use anti_webui_symbols_outlined as icons;

/// How narrow a card gets, in a window up to 1120 wide and in a very wide one: with more room there are
/// not only more of them, but bigger ones.
const NARROWEST: (f32, f32) = (232.0, 340.0);
/// Where the first row starts.
pub const ABOVE: f32 = TOOLBAR + 8.0;

/// Around the clock in a low card.
const PAD: f32 = 12.0;
/// From there to the words, and right of the time. The second is for small cards.
const BESIDE: (f32, f32) = (14.0, 10.0);
const END: (f32, f32) = (18.0, 14.0);
/// The size of the mark of a picked card.
pub const MARK: f32 = 24.0;
/// How strong the thin light line along the edge of a card is.
const EDGE: f32 = 0.1;
/// Behind white words. The sky is light where they are by day, and with this they can still be read.
const SHADE: f32 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    /// Where they start, and what is left free at the right.
    pub left: f32,
    margin: f32,
    gap: f32,
    columns: usize,
    pub width: f32,
    disc: f32,
    pub height: f32,
}

pub fn margin(room: f32) -> f32 {
    if room < 400.0 { 12.0 } else { 20.0 }
}

impl Grid {
    /// Tall cards, with the clock above the words.
    pub fn tall(room: f32) -> Self {
        let (margin, gap) = (margin(room), 16.0);
        let inner = (room - 2.0 * margin).max(120.0);
        let least = mix(NARROWEST.0, NARROWEST.1, ((room - 1120.0) / 900.0).clamp(0.0, 1.0));
        let columns = ((inner + gap) / (least + gap)).floor().max(1.0);
        let width = (inner - gap * (columns - 1.0)) / columns;
        let disc = (width * 0.64).clamp(80.0, 216.0).round();
        Self {
            left: margin,
            margin,
            gap,
            columns: columns as usize,
            width,
            disc,
            height: 22.0 + disc + 16.0 + 24.0 + 22.0 + 20.0,
        }
    }

    /// Low cards as wide as there is room, with the clock on the left.
    fn low(room: f32) -> Self {
        let margin = margin(room);
        let width = (room - 2.0 * margin).max(120.0);
        let disc = (width * 0.19).clamp(48.0, 64.0).round();
        Self {
            left: margin,
            margin,
            gap: 10.0,
            columns: 1,
            width,
            disc,
            height: disc + 2.0 * PAD,
        }
    }

    pub fn at(&self, n: usize) -> (f32, f32) {
        let (column, row) = (n % self.columns, n / self.columns);
        (
            self.left + column as f32 * (self.width + self.gap),
            row as f32 * (self.height + self.gap),
        )
    }

    /// Which place the middle of a card at this corner is over.
    pub fn place(&self, (x, y): (f32, f32), count: usize) -> usize {
        let column = ((x - self.left + self.width * 0.5) / (self.width + self.gap)).floor();
        let row = ((y + self.height * 0.5) / (self.height + self.gap)).floor();
        let column = column.clamp(0.0, (self.columns - 1) as f32) as usize;
        (row.max(0.0) as usize * self.columns + column).min(count.saturating_sub(1))
    }

    /// How high this many cards are together.
    pub fn all(&self, count: usize) -> f32 {
        let rows = count.div_ceil(self.columns) as f32;
        (rows * (self.height + self.gap) - self.gap).max(0.0)
    }

    fn small(&self) -> bool {
        self.width < 300.0
    }

    /// The size of the time in a low card.
    fn time(&self) -> f32 {
        if self.small() { 20.0 } else { 26.0 }
    }

    /// How far from the clock the words in a low card start, and from the right edge they end.
    fn words(&self) -> (f32, f32) {
        if self.small() {
            (BESIDE.1, END.1)
        } else {
            (BESIDE.0, END.0)
        }
    }

    /// Whether a low card has room for both the time and the mark of a picked one. Without it the
    /// mark takes the place of the time.
    fn roomy(&self) -> bool {
        self.width >= 400.0
    }
}

/// The tall cards and the low ones. While the window gets narrow the cards are between the two.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Grids {
    tall: Grid,
    low: Grid,
    narrow: bool,
}

impl Grids {
    fn of(ui: Ui) -> Self {
        let window = ui.main().0;
        Self {
            tall: Grid::tall(window),
            low: Grid::low(window),
            narrow: ui.narrow.get(),
        }
    }

    /// The one that the cards are in, or on their way to.
    fn now(&self) -> Grid {
        if self.narrow { self.low } else { self.tall }
    }

    fn at(&self, n: usize, t: f32) -> (f32, f32) {
        let (a, b) = (self.tall.at(n), self.low.at(n));
        (mix(a.0, b.0, t), mix(a.1, b.1, t))
    }

    fn mixed(&self, of: fn(&Grid) -> f32, t: f32) -> f32 {
        mix(of(&self.tall), of(&self.low), t)
    }
}

/// Where the clock is in a card this wide: its left edge, its top and its size. `t` is how low the
/// card is.
fn disc_in(g: &Grids, width: f32, t: f32) -> (f32, f32, f32) {
    let size = g.mixed(|g| g.disc, t);
    (mix((width - size) * 0.5, PAD, t), mix(22.0, PAD, t), size)
}

/// A clock as it is in its card, in the main section.
#[derive(Clone, Copy)]
pub struct Disc {
    pub city: &'static City,
    pub middle: (f32, f32),
    pub size: f32,
    /// How far down its card it is, and how high that is.
    pub down: f32,
    pub tall: f32,
}

/// Where the clocks are now, those first that are in view.
pub fn discs(ui: Ui) -> Vec<Disc> {
    untrack(|| {
        let (g, t) = (Grids::of(ui), ui.low.get());
        let (scrolled, h) = (ui.scrolled.get(), ui.main().1);
        let (x, y, size) = disc_in(&g, g.mixed(|g| g.width, t), t);
        let tall = g.mixed(|g| g.height, t);
        let mut all: Vec<Disc> = (ui.cities.get().into_iter().enumerate())
            .map(|(n, city)| {
                let at = g.at(n, t);
                let top = at.1 + ABOVE - scrolled + y;
                // Those out of view come from just outside.
                let middle = (top + size * 0.5).clamp(-size, h + size);
                Disc {
                    city,
                    middle: (at.0 + x + size * 0.5, middle),
                    size,
                    down: y,
                    tall,
                }
            })
            .collect();
        all.sort_by_key(|d| d.middle.1 < 0.0 || d.middle.1 > h);
        all
    })
}

pub fn cards(ui: Ui) -> Div {
    let grid = memo(move || Grids::of(ui));
    let tall = memo(move || {
        let (g, n) = (grid.get(), ui.cities.get().len());
        ABOVE + mix(g.tall.all(n), g.low.all(n), ui.low.get()) + 24.0 + ui.floor()
    });
    let melt = memo(move || Melt::of(ui, ui.scrolled.get(), tall.get(), 0.0));
    let list = div()
        .absolute()
        .left(0.0)
        .top(0.0)
        .bottom(0.0)
        .overflow_y_scroll()
        .on_scrolled(move |at| ui.scrolled.set_if_changed(at.y))
        // The main section's own corners don't reach what scrolls in here.
        .scrollbar_color(Color::TRANSPARENT)
        .dyn_style(move |s| s.rounded(corner(ui)).w(ui.main().0))
        .child(
            div()
                .relative()
                .dyn_style(move |s| s.w(ui.main().0).h(tall.get()))
                .child(
                    for_each(
                        move || ui.cities.get(),
                        |c| std::ptr::from_ref(*c) as usize,
                        move |c| card(ui, c, grid, melt),
                    )
                    .enter(|s| s.opacity(0.0_f32).scale(0.86_f32))
                    .exit(|s| s.opacity(0.0_f32).scale(0.86_f32))
                    .transition(Transition::ms(220).cubic_bezier(0.1, 0.9, 0.2, 1.0)),
                ),
        );

    div()
        .absolute()
        .inset(0.0)
        // Under the open world view there is nothing to see or to reach.
        .dyn_style(move |s| {
            // The world view covers them as soon as its ground is there.
            if ui.world.get() && ui.there.get() >= 1.0 && ui.coming.get() > 200.0 {
                s.hidden()
            } else {
                s
            }
        })
        .child(melting(list, move || melt.get()))
        .child(empty(
            ui,
            move || ui.cities.get().is_empty() && !ui.world.get(),
            "No cities yet",
            "Search for one above, then press Enter to add it.",
        ))
}

/// What a list says that has nothing in it.
pub fn empty(
    ui: Ui,
    there: impl Fn() -> bool + 'static,
    what: &'static str,
    how: &'static str,
) -> Show {
    show(
        there,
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
                    text(what)
                        .text_size(22.0_f32)
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(
                    text(how)
                        .text_size(TEXT)
                        .text_align(TextAlign::Center)
                        .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
                )
        },
    )
}

/// The words of a card, for measuring them too.
pub fn name_text(size: f32) -> Style {
    Style::default()
        .font_family(FONT)
        .text_size(size)
        .font_weight(FontWeight::SEMIBOLD)
        .font_axis(b"wdth", 108.0)
}

fn time_text(size: f32) -> Style {
    Style::default()
        .font_family(FONT)
        .text_size(size)
        .font_weight(FontWeight::SEMIBOLD)
}

fn note_text(size: f32) -> Style {
    Style::default()
        .font_family(FONT)
        .text_size(size)
        .font_weight(FontWeight::MEDIUM)
}

/// As much of `text` as there is room for.
pub fn fit(text: &str, room: f32, style: &Style) -> String {
    if measure_text(text, style).0 <= room {
        return text.to_string();
    }
    let mut part: Vec<char> = text.chars().collect();
    while part.pop().is_some() {
        let short = format!("{}…", part.iter().collect::<String>().trim_end());
        if measure_text(&short, style).0 <= room {
            return short;
        }
    }
    String::new()
}

/// What a card says and how wide that is: in a tall card and in a low one.
#[derive(Clone, PartialEq)]
struct Words {
    name: String,
    clock: String,
    note: String,
    name_wide: f32,
    clock_wide: (f32, f32),
    note_wide: f32,
}

/// The sizes of the name, the time and the difference in a tall card, and of the first and the last
/// in a low one.
const NAME: f32 = 18.0;
const LINE: f32 = 14.0;
const LOW_NAME: f32 = 17.0;
const LOW_LINE: f32 = 13.0;

impl Words {
    fn new(c: &City, r: &Reading, g: &Grids) -> Self {
        let clock = r.clock();
        let wide = |size: f32| measure_text(&clock, &time_text(size)).0;
        let clock_wide = (wide(LINE), wide(g.low.time()));
        let (name, note) = if g.narrow {
            let mark = if g.low.roomy() { MARK + PAD } else { 0.0 };
            let (start, end) = g.low.words();
            let room =
                g.low.width - PAD - g.low.disc - start - 8.0 - clock_wide.1 - end - mark;
            let style = note_text(LOW_LINE);
            let note = [r.difference(), r.short_difference()]
                .into_iter()
                .find(|n| measure_text(n, &style).0 <= room)
                .unwrap_or_else(|| r.hours());
            (fit(c.name, room, &name_text(LOW_NAME)), note)
        } else {
            let room = g.tall.width * 0.88;
            let style = note_text(LINE);
            (
                fit(c.name, room, &name_text(NAME)),
                fit(&r.difference(), room - clock_wide.0 - 7.0, &style),
            )
        };
        Self {
            name_wide: measure_text(&name, &name_text(NAME)).0,
            note_wide: measure_text(&note, &note_text(LINE)).0,
            clock_wide,
            name,
            clock,
            note,
        }
    }
}

/// One line of words that starts at `x`, with its middle at `y`.
fn line(s: Style, (x, y): (f32, f32), size: f32) -> Style {
    let high = (size * 1.36).round();
    s.left(x)
        .top(y - high * 0.5)
        .h(high)
        .text_size(size)
        .line_height(LineHeight::Px(high))
}

fn card(ui: Ui, c: &'static City, grid: Memo<Grids>, melt: Memo<Melt>) -> Div {
    let index = memo(move || ui.cities.get().iter().position(|l| std::ptr::eq(*l, c)));
    let picked = memo(move || has(&ui.picked.get(), c));
    let held = signal(false);
    let (first, t) = untrack(|| (grid.get(), ui.low.get()));
    let place = animated(first.at(untrack(|| index.get()).unwrap_or(0), t));
    let width = animated(first.mixed(|g| g.width, t));

    // To its place in the grid: with the window while that is resized or getting narrow, and on a
    // spring otherwise.
    let last = std::cell::Cell::new((ui.size.get_untracked(), t));
    effect(move || {
        let (g, t) = (grid.get(), ui.low.get());
        let size = (ui.size.get(), t);
        let resized = last.replace(size) != size;
        let Some(n) = index.get() else {
            return;
        };
        if held.get() {
            return;
        }
        untrack(|| {
            if resized {
                place.set(g.at(n, t));
                width.set(g.mixed(|g| g.width, t));
            } else {
                place.spring_to(g.at(n, t), ui.home());
                width.spring_to(g.mixed(|g| g.width, t), ui.home());
            }
        });
    });

    let zone = jiff::tz::TimeZone::get(c.zone).unwrap_or(jiff::tz::TimeZone::UTC);
    let here = crate::time::here();
    let reading = memo(move || {
        ui.minute.get();
        read(ui.now.get_untracked(), &zone, &here)
    });
    let words = memo(move || Words::new(c, &reading.get(), &grid.get()));
    // Where the clock is: its left edge, its top and its size.
    let disc = move || {
        disc_in(&grid.get(), width.get(), ui.low.get())
    };
    // The words stay with it, below or beside it. They change places while they can't be seen, as
    // they would cross the clock and each other otherwise.
    let low = memo(move || ui.low.get() > 0.45);
    let seen = move || {
        let t = ui.low.get();
        1.0 - step(0.0, 0.3, t) + step(0.6, 0.95, t)
    };

    let i = Interaction::new();
    let lift = follow(
        move || if held.get() { 1.0 } else { 0.0 },
        Flow::of(ui.mats.get_untracked().flat.flow).held(),
    );
    let from = std::cell::Cell::new((0.0, 0.0));

    // The clock is on its way to its city in the world view.
    let away = memo(move || ui.world.get() && ui.coming.get() < LAND);
    let over = sky::over(ui, (c.lat, c.lon));
    // The words and the hands are dark where the sky behind them is pale.
    let hands = sky::ink(move || {
        let ((_, y, size), t) = (disc_in(&grid.get(), 0.0, ui.low.get()), ui.low.get());
        over.get().ink((y + size * 0.5) / grid.get().mixed(|g| g.height, t))
    });
    let written = sky::ink(move || over.get().ink(if low.get() { 0.5 } else { 0.86 }));
    let lighter = follow(
        move || {
            let up = picked.get() || held.get() || (ui.editing.get() && i.hovered());
            if up { 1.0 } else { 0.0 }
        },
        Transition::ms(140).ease_out(),
    );
    // Dragged, it is over the clocks of the others.
    let up = memo(move || held.get() || lift.get() > 0.01);
    // The clock is a disc of glass on the sky.
    let clock = move || {
        let (x, y, size) = disc();
        if !glass_available() || away.get() || size < 1.0 {
            return Vec::new();
        }
        let (left, top) = place.get();
        let corner = (left + x, top + ABOVE + y - ui.scrolled.get());
        let piece = GlassPiece { rect: [0.0, 0.0, size, size], radius: size * 0.5, ink: 1.0 - hands.get(), ..GlassPiece::default() };
        let mut glass = Glass::new("clear", [piece]);
        glass.clip = (!up.get()).then(|| cut(ui, melt.get(), corner));
        vec![glass]
    };
    let body = div()
        .absolute()
        .plane_when(move || up.get().then_some(OVER))
        .whitespace_nowrap()
        .interaction(i)
        .dyn_style(move |s| {
            let ((x, y), g, t) = (place.get(), grid.get(), lift.get());
            s.left(x)
                .top(y + ABOVE)
                .w(width.get())
                .h(g.mixed(|g| g.height, ui.low.get()))
                .rounded(ui.mats.get().flat.radius())
                .text_color(on_sky(written.get()))
                .text_shadow(TextShadow {
                    offset_x: 0.0,
                    offset_y: 0.5,
                    blur: 2.5,
                    color: Color::BLACK.with_alpha(SHADE * (1.0 - written.get())),
                })
                .scale(1.0 + 0.025 * t)
                .z_index(if held.get() || t > 0.01 { 1 } else { 0 })
                .shadows(vec![
                    BoxShadow {
                        offset_x: 0.0,
                        offset_y: 0.0,
                        blur: 0.0,
                        spread: 1.0,
                        color: on_sky(written.get()).with_alpha(EDGE),
                        inset: true,
                    },
                    BoxShadow {
                        offset_x: 0.0,
                        offset_y: 14.0 * t,
                        blur: 34.0 * t,
                        spread: 0.0,
                        color: Color { r: 0.0, g: 0.0, b: 0.0, a: 0.3 * t },
                        inset: false,
                    },
                ])
        })
        .fill(move || {
            let (x, y, size) = disc();
            sky::paint(
                ui,
                &over.get(),
                Place {
                    above: 0.0,
                    tall: grid.get().mixed(|g| g.height, ui.low.get()),
                    middle: (x + size * 0.5, y + size * 0.5),
                    radius: if away.get() || glass_available() { 0.0 } else { size * 0.5 },
                    grain: 1.0,
                    lift: 0.08 * lighter.get(),
                },
            )
        })
        .child(
            face(ui, move || reading.get(), move || hands.get())
                .plane_when(move || Some(if up.get() { LIFTED } else { FACES }))
                .glass(clock)
                .absolute()
                .dyn_style(move |s| {
                    let (x, y, size) = disc();
                    let s = s.size(size).left(x).top(y);
                    if away.get() { s.hidden() } else { s }
                }),
        )
        .child(
            text(move || words.get().name)
                .absolute()
                .dyn_style(move |_| {
                    let (w, (x, y, size)) = (words.get(), disc());
                    let (at, size) = if low.get() {
                        let x = x + size + grid.get().low.words().0;
                        ((x, y + size * 0.5 - 10.5), LOW_NAME)
                    } else {
                        let x = (width.get() - w.name_wide) * 0.5;
                        ((x, y + size + 28.0), NAME)
                    };
                    line(name_text(size), at, size).opacity(seen())
                }),
        )
        .child(
            text(move || words.get().clock)
                .absolute()
                .dyn_style(move |_| {
                    let (w, g, (_, y, size)) = (words.get(), grid.get().low, disc());
                    let (at, size, there) = if low.get() {
                        let split = ui.split.get().clamp(0.0, 1.0);
                        // It makes room for the mark, or makes way for it.
                        let (aside, there) = if g.roomy() {
                            ((MARK + PAD) * split, 1.0)
                        } else {
                            (0.0, 1.0 - (split * 1.6).min(1.0))
                        };
                        let x = width.get() - g.words().1 - w.clock_wide.1 - aside;
                        ((x, y + size * 0.5), g.time(), there)
                    } else {
                        let both = w.clock_wide.0 + 7.0 + w.note_wide;
                        let x = (width.get() - both) * 0.5;
                        ((x, y + size + 51.0), LINE, 1.0)
                    };
                    line(time_text(size), at, size).opacity(seen() * there)
                }),
        )
        .child(
            text(move || words.get().note)
                .absolute()
                .dyn_style(move |_| {
                    let (w, (x, y, size)) = (words.get(), disc());
                    let (at, size) = if low.get() {
                        let x = x + size + grid.get().low.words().0;
                        ((x, y + size * 0.5 + 11.0), LOW_LINE)
                    } else {
                        let x = (width.get() + w.clock_wide.0 + 7.0 - w.note_wide) * 0.5;
                        ((x, y + size + 51.0), LINE)
                    };
                    line(note_text(size), at, size).opacity(seen())
                }),
        )
        .child({
            // In a tall card it is near the top, and in a low one in the middle.
            let ink = sky::ink(move || over.get().ink(if ui.low.get() > 0.5 { 0.5 } else { 0.1 }));
            mark(
                ui,
                picked,
                move || {
                    let (low, g) = (ui.low.get(), grid.get().low);
                    (mix(12.0, (g.height - MARK) * 0.5, low), mix(12.0, g.words().1, low))
                },
                move || {
                    let ink = ink.get();
                    (on_sky(ink), ui.pal.get().accent_on_sky(ink), on_sky(1.0 - ink))
                },
            )
        })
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
                    let to = untrack(|| grid.get()).now().place(to, n);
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

/// Whether a card is picked, while cards can be. `at` is how far it is from the top and from the right,
/// and `inks` are the colours of its line, of its ground once it is picked, and of the check on that.
pub fn mark(
    ui: Ui,
    picked: Memo<bool>,
    at: impl Fn() -> (f32, f32) + 'static,
    inks: impl Fn() -> (Color, Color, Color) + 'static,
) -> Div {
    let on = follow(
        move || if picked.get() { 1.0 } else { 0.0 },
        ui.home(),
    );
    div()
        .absolute()
        .size(MARK)
        .rounded(MARK * 0.5)
        .border(2.0_f32)
        .flex()
        .items_center()
        .justify_center()
        .pointer_events_none()
        .dyn_style(move |s| {
            let t = ui.split.get();
            if t <= 0.0 {
                return s.hidden();
            }
            let k = on.get().clamp(0.0, 1.0);
            let ((top, right), (line, ground, check)) = (at(), inks());
            s.top(top)
                .right(right)
                .opacity(t)
                .scale(0.6 + 0.4 * t)
                .bg(ground.with_alpha(k))
                .border_color(line.with_alpha(0.8).mix(ground, k))
                .text_color(check)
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
    undoing(
        ui,
        move || ui.deleted.get().is_some(),
        move || match count() {
            1 => "1 city removed".to_string(),
            n => format!("{n} cities removed"),
        },
        move || ui.undo(),
    )
}

/// The offer to undo something while `there`.
pub fn undoing(
    ui: Ui,
    there: impl Fn() -> bool + 'static,
    says: impl Fn() -> String + Copy + 'static,
    undo: impl Fn() + Copy + 'static,
) -> Show {
    show(
        there,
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
                .on_click(move |_| undo());
            div()
                .absolute()
                .plane(CONTROLS)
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
                        .child(text(says))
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
    use crate::metrics::NARROW;

    #[test]
    fn fills_the_section() {
        // Only windows with the sections at the top have them.
        for room in [NARROW as i32, 760, 900, 1120, 1700] {
            let g = Grid::tall(room as f32);
            assert_eq!(g.at(0).0, 20.0);
            let right = g.at(g.columns - 1).0 + g.width;
            assert!((right - (room as f32 - g.margin)).abs() < 0.1, "{room} {g:?}");
            assert!(g.columns == 1 || g.width >= NARROWEST.0 - 0.1);
            assert!(g.disc <= g.width);
        }
        // The window opens with three, as in the sketch.
        assert_eq!(Grid::tall(900.0).columns, 3);
    }

    #[test]
    fn low_cards_are_one_below_the_other() {
        for room in [250, 320, 420, 639] {
            let g = Grid::low(room as f32);
            assert_eq!(g.at(1).0, g.margin);
            assert!((g.margin * 2.0 + g.width - room as f32).abs() < 0.1);
            assert!(g.width > g.height * 2.4, "{room} {g:?}");
            assert_eq!(g.place((g.margin, g.at(2).1 + g.height * 0.4), 9), 2);
        }
    }

    #[test]
    fn a_card_belongs_where_its_middle_is() {
        let g = Grid::tall(900.0);
        for n in 0..9 {
            let (x, y) = g.at(n);
            assert_eq!(g.place((x, y), 9), n);
            assert_eq!(g.place((x + g.width * 0.4, y - 20.0), 9), n);
        }
        assert_eq!(g.place((-900.0, 9000.0), 9), 8);
        assert_eq!(g.place((0.0, 0.0), 0), 0);
    }
}
