//! What the window knows, and how its parts are put together.
//!
//! The sidebar is frosted glass, which ShojiWM draws behind the window. The main section is solid.
//! Its buttons and its search bar are water glass, which bends what is behind it in the window.

use crate::cities::City;
use crate::material::{Flow, Hue, Materials};
use crate::metrics::{INSET, NARROW, SIDEBAR, TABS, TEXT};
use crate::shoji::{Frost, News, Shoji};
use crate::theme::{Palette, Scheme, colour};
use crate::world::Camera;
use crate::{bar, cards, sidebar, store, time, world};
use anti_webui::prelude::*;
use std::time::Duration;

pub const FONT: &str = "Roboto Flex";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Timezones,
    Alarm,
    Stopwatch,
    Timer,
    Pomodoro,
}

impl Section {
    pub const ALL: [Section; 5] = [
        Section::Timezones,
        Section::Alarm,
        Section::Stopwatch,
        Section::Timer,
        Section::Pomodoro,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Section::Timezones => "Timezones",
            Section::Alarm => "Alarm",
            Section::Stopwatch => "Stopwatch",
            Section::Timer => "Timer",
            Section::Pomodoro => "Pomodoro",
        }
    }
}

pub type Cities = Vec<&'static City>;

pub fn has(list: &[&'static City], c: &'static City) -> bool {
    list.iter().any(|l| std::ptr::eq(*l, c))
}

/// The state of the window. Everything in it is a handle, so it is copied around.
#[derive(Clone, Copy)]
pub struct Ui {
    pub mats: Signal<Materials>,
    pub scheme: Signal<Scheme>,
    pub pal: Memo<Palette>,
    /// ShojiWM draws the frosted glass.
    pub glass: Signal<bool>,

    pub size: Signal<(f32, f32)>,
    pub section: Signal<Section>,
    /// The sidebar is wanted: it is there where the window has room for it.
    pub shown: Signal<bool>,
    /// How wide the sidebar is now.
    pub side: Animated<f32>,
    /// The window has no room for the sidebar next to the main section. There it is a bar at the
    /// bottom, which can't be put away.
    pub narrow: Memo<bool>,
    /// How far that bar has come up, 0 to 1.
    pub low: Animated<f32>,

    pub now: Signal<jiff::Timestamp>,
    /// Changes once a minute.
    pub minute: Memo<i64>,
    /// Where the drop of the seconds is and where it comes from, in turns.
    pub second: Animated<f32>,
    pub second_tail: Animated<f32>,

    pub cities: Signal<Cities>,
    /// How far down the cards are scrolled.
    pub scrolled: Signal<f32>,
    /// What was deleted last and where it was, until it can no longer be brought back.
    pub deleted: Signal<Option<Cities>>,

    pub query: Signal<String>,
    /// The search bar has the focus.
    pub searching: Signal<bool>,
    /// The search bar is open, with the list in it.
    pub seeking: Signal<bool>,
    /// Which of the cities that were found Enter takes.
    pub pointed: Signal<usize>,

    pub editing: Signal<bool>,
    pub picked: Signal<Cities>,
    /// How far the cards have changed for picking them, 0 to 1.
    pub split: Animated<f32>,
    /// How long the other buttons have been dropping out of Edit, in milliseconds, up to
    /// `bar::APART`.
    pub apart: Animated<f32>,

    /// The world view is open.
    pub world: Signal<bool>,
    /// How long it has been opening, in milliseconds, up to `world::LAND`.
    pub coming: Animated<f32>,
    /// How visible it is: it fades when it closes.
    pub there: Animated<f32>,
    pub camera: Camera,
    /// A city that was looked up while the world view is open.
    pub visiting: Signal<Option<&'static City>>,
}

impl Ui {
    fn new() -> Self {
        let mats = signal(Materials::load());
        let scheme = signal(Scheme::default());
        let theme = follow(
            move || if scheme.get().dark { 1.0 } else { 0.0 },
            Transition::ms(280).ease_in_out(),
        );
        let pal = memo(move || Palette::new(&mats.get(), &scheme.get(), theme.get()));
        let now = signal(time::now());
        let cities = store::load();
        let look_at = cities.first().map_or((30.0, 10.0), |c| (c.lat, c.lon));
        let turn = turn_of(now.get_untracked());
        let size = signal((0.0, 0.0));
        // Not before the window has a size.
        let narrow = memo(move || (1.0..NARROW).contains(&size.get().0));
        Self {
            mats,
            scheme,
            pal,
            glass: signal(false),
            size,
            section: signal(Section::Timezones),
            shown: signal(true),
            side: animated(SIDEBAR),
            narrow,
            low: animated(0.0),
            now,
            minute: memo(move || now.get().as_second().div_euclid(60)),
            second: animated(turn),
            second_tail: animated(turn),
            cities: signal(cities),
            scrolled: signal(0.0),
            deleted: signal(None),
            query: signal(String::new()),
            searching: signal(false),
            seeking: signal(false),
            pointed: signal(0),
            editing: signal(false),
            picked: signal(Vec::new()),
            split: animated(0.0),
            apart: animated(0.0),
            world: signal(false),
            coming: animated(0.0),
            there: animated(0.0),
            camera: Camera::new(look_at),
            visiting: signal(None),
        }
    }

    /// The size of the main section.
    pub fn main(&self) -> (f32, f32) {
        let (w, h) = self.size.get();
        ((w - self.side.get()).max(1.0), h)
    }

    /// How much of the height of the main section the bar at the bottom is over.
    pub fn floor(&self) -> f32 {
        (TABS + INSET) * self.low.get().clamp(0.0, 1.0)
    }

    /// The size the main section is going to have when nothing moves any more.
    pub fn main_goal(&self) -> (f32, f32) {
        let (w, h) = self.size.get();
        ((w - if self.beside() { SIDEBAR } else { 0.0 }).max(1.0), h)
    }

    /// How far the sidebar has gone away, 0 to 1.
    pub fn away(&self) -> f32 {
        (1.0 - self.side.get() / SIDEBAR).clamp(0.0, 1.0)
    }

    pub fn flow(&self) -> Flow {
        Flow::of(self.mats.get_untracked().water.flow)
    }

    pub fn home(&self) -> Spring {
        self.flow().home()
    }

    /// Whether the sidebar is there, or on its way.
    pub fn beside(&self) -> bool {
        self.shown.get() && !self.narrow.get()
    }

    /// Shows the sidebar or puts it away. As a bar at the bottom it stays.
    pub fn toggle_sidebar(&self) {
        if !untrack(|| self.narrow.get()) {
            self.shown.update(|s| *s = !*s);
        }
    }

    pub fn add(&self, c: &'static City) {
        if !has(&self.cities.get_untracked(), c) {
            self.cities.update(|l| l.push(c));
            self.keep();
        }
    }

    /// Takes a city off the list, which can be undone for a while.
    pub fn unpin(&self, c: &'static City) {
        let now = self.cities.get_untracked();
        // Several in a row come back together.
        let mut before = self.deleted.get_untracked().unwrap_or_else(|| now.clone());
        for c in now {
            if !has(&before, c) {
                before.push(c);
            }
        }
        self.cities.update(|l| l.retain(|l| !std::ptr::eq(*l, c)));
        self.picked.update(|l| l.retain(|l| !std::ptr::eq(*l, c)));
        self.keep();
        self.deleted.set(Some(before));
        if self.cities.get_untracked().is_empty() {
            self.edit(false);
        }
    }

    /// Opens the search bar or closes it.
    pub fn seek(&self, on: bool) {
        self.seeking.set_if_changed(on);
        if !on && !self.query.with_untracked(String::is_empty) {
            self.query.set(String::new());
        }
    }

    pub fn keep(&self) {
        store::save(&self.cities.get_untracked());
    }

    /// Starts or ends picking cities.
    pub fn edit(&self, on: bool) {
        if self.editing.get_untracked() == on {
            return;
        }
        self.editing.set(on);
        self.split
            .to(if on { 1.0 } else { 0.0 }, self.flow().split());
        let to = if on { bar::APART } else { 0.0 };
        let way = (to - self.apart.get_untracked()).abs() / if on { 1.0 } else { bar::BACK };
        self.apart.to(to, Transition::ms(way as u64).linear());
        // Cities are picked in the list, which the world view is over.
        if on {
            self.open_world(false);
        } else {
            self.picked.set(Vec::new());
        }
    }

    pub fn pick(&self, c: &'static City) {
        self.picked.update(|l| match l.iter().position(|p| std::ptr::eq(*p, c)) {
            Some(i) => {
                l.remove(i);
            }
            None => l.push(c),
        });
    }

    pub fn all_picked(&self) -> bool {
        let all = self.cities.get().len();
        all > 0 && self.picked.get().len() == all
    }

    pub fn pick_all(&self) {
        let all = self.all_picked();
        let list = self.cities.get_untracked();
        self.picked.set(if all { Vec::new() } else { list });
    }

    /// Deletes the picked cities, which can be brought back for a while.
    pub fn delete_picked(&self) {
        let picked = self.picked.get_untracked();
        if picked.is_empty() {
            return;
        }
        let before = self.cities.get_untracked();
        self.cities
            .update(|l| l.retain(|c| !has(&picked, c)));
        self.picked.set(Vec::new());
        self.keep();
        self.deleted.set(Some(before));
        if self.cities.get_untracked().is_empty() {
            self.edit(false);
        }
    }

    pub fn undo(&self) {
        if let Some(mut list) = self.deleted.get_untracked() {
            for c in self.cities.get_untracked() {
                if !has(&list, c) {
                    list.push(c);
                }
            }
            self.cities.set(list);
            self.deleted.set(None);
            self.keep();
        }
    }

    pub fn open_world(&self, open: bool) {
        if self.world.get_untracked() == open {
            return;
        }
        self.world.set(open);
        if !open {
            self.there.to(0.0, world::FADE);
            return;
        }
        self.edit(false);
        if self.there.get_untracked() > 0.0 {
            // It was still fading, and comes back as it is.
            self.there.to(1.0, Transition::ms(160).ease_out());
            return;
        }
        self.visiting.set(None);
        self.coming.set(0.0);
        self.there.set(1.0);
        self.coming
            .to(world::LAND, Transition::ms(world::LAND as u64).linear());
    }

    /// What a city that was found is for: a look at it on the open map, or a new clock.
    pub fn choose(&self, c: &'static City) {
        if self.world.get_untracked() {
            self.visiting.set(Some(c));
            self.camera.go(c);
        } else {
            self.add(c);
        }
    }
}

fn turn_of(at: jiff::Timestamp) -> f32 {
    at.as_second().rem_euclid(60) as f32 / 60.0
}

/// Moves the clock on at each whole second.
fn tick(ui: Ui) {
    if std::env::var_os("SHOJIWM_CLOCK_NOW").is_some() {
        return;
    }
    let into = time::now().as_millisecond().rem_euclid(1000) as u64;
    set_timeout(Duration::from_millis(1001 - into), move || {
        let now = time::now();
        ui.now.set(now);
        let from = ui.second.get_untracked();
        // On from where it is, the short way: a computer that slept goes there directly.
        let step = (turn_of(now) - from + 0.5).rem_euclid(1.0) - 0.5;
        // Short, so that it stands still most of the time and costs nothing then.
        ui.second
            .to(from + step, Transition::ms(170).cubic_bezier(0.1, 0.9, 0.2, 1.0));
        ui.second_tail
            .to(from + step, Transition::ms(260).cubic_bezier(0.3, 0.0, 0.2, 1.0));
        tick(ui);
    });
}

/// Reads the materials file again when it changes, so that values can be tried without a build.
fn watch_materials(ui: Ui) {
    let Some(path) = crate::material::path() else {
        return;
    };
    let changed = ui_channel(move |()| ui.mats.set(Materials::load()));
    std::thread::Builder::new()
        .name("materials".into())
        .spawn(move || {
            let stamp = || std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            let mut last = stamp();
            loop {
                std::thread::sleep(Duration::from_secs(2));
                let new = stamp();
                if new != last {
                    last = new;
                    changed.send(());
                }
            }
        })
        .ok();
}

/// Tells ShojiWM which part of the window is frosted glass.
fn frost(ui: Ui) {
    let shoji = Shoji::connect(move |news| match news {
        News::Glass => ui.glass.set(true),
        News::Gone => ui.glass.set(false),
        News::Scheme(s) => ui.scheme.set(s),
    });
    // It is there at once and goes once the sidebar has: the main section covers the rest, so the
    // two never have to meet in the same frame.
    let wide = signal(SIDEBAR);
    effect(move || {
        if ui.beside() {
            wide.set(SIDEBAR);
        } else {
            set_timeout(Duration::from_millis(700), move || {
                if !untrack(|| ui.beside()) {
                    wide.set(0.0);
                }
            });
        }
    });
    effect(move || {
        let m = ui.mats.get();
        let radius = corner(ui);
        shoji.show(&Frost {
            // It goes on a little under the main section.
            width: wide.get() + 24.0,
            radius,
            glass: m.frosted,
            hue: match m.hue {
                Hue::System => None,
                Hue::Pair { deep, pale } => Some((deep, pale)),
            },
        });
    });
}

/// The corners of the window. One on all of the screen has none; a maximized one keeps them, as
/// ShojiWM leaves a gap around it.
pub fn corner(ui: Ui) -> f32 {
    if window_fullscreen() {
        0.0
    } else {
        ui.mats.get().frosted.radius()
    }
}

/// The corners of the main section, on the left and on the right. The left ones are those of the
/// window once the sidebar is gone.
pub fn corners(ui: Ui) -> (f32, f32) {
    let r = corner(ui);
    ((r - ui.side.get()).max(0.0), r)
}

pub fn rounded(mut s: Style, (left, right): (f32, f32)) -> Style {
    s.radius_top_left = Some(left);
    s.radius_bottom_left = Some(left);
    s.radius_top_right = Some(right);
    s.radius_bottom_right = Some(right);
    s
}

fn main_section(ui: Ui) -> Div {
    div()
        .absolute()
        .top(0.0)
        .bottom(0.0)
        .overflow_hidden()
        .dyn_style(move |s| {
            rounded(s, corners(ui))
                .left(ui.side.get())
                .w(ui.main().0)
                .bg(ui.pal.get().ground)
        })
        .child(show(
            move || ui.section.get() == Section::Timezones,
            move || {
                div()
                    .absolute()
                    .inset(0.0)
                    .child(cards::cards(ui))
                    .child(world::panel(ui))
                    .child(bar::bar(ui))
                    .child(cards::undo(ui))
            },
        ))
        .child(show(
            move || ui.section.get() != Section::Timezones,
            move || not_yet(ui),
        ))
}

/// A section that is still to come.
fn not_yet(ui: Ui) -> Div {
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
        .on_pointer_down(sidebar::move_window)
        .child(
            text(move || ui.section.get().name())
                .text_size(22.0_f32)
                .font_weight(FontWeight::SEMIBOLD)
                .font_axis(b"wdth", 112.0),
        )
        .child(
            text("Not built yet. Timezones and the world view work.")
                .text_size(TEXT)
                .text_align(TextAlign::Center)
                .dyn_style(move |s| s.text_color(ui.pal.get().muted)),
        )
}

pub fn root() -> Div {
    let ui = Ui::new();
    tick(ui);
    watch_materials(ui);
    frost(ui);
    // Undo is there for as long as it takes to notice a mistake.
    effect(move || {
        if ui.deleted.get().is_some() {
            set_timeout(Duration::from_secs(8), move || ui.deleted.set(None));
        }
    });
    // The sidebar goes to the bottom when the window gets too narrow for it, and comes back with
    // the room. A window that opens narrow has it there from the start.
    let open = memo(move || ui.size.get().0 >= 1.0);
    let settled = std::cell::Cell::new(false);
    effect(move || {
        let side = if ui.beside() { SIDEBAR } else { 0.0 };
        let low = if ui.narrow.get() { 1.0 } else { 0.0 };
        if !open.get() {
            return;
        }
        if settled.replace(true) {
            // Neither looks in again once it is away.
            let way = Spring::from_ratio(420.0, 1.0);
            ui.side.spring_to(side, way);
            ui.low.spring_to(low, way);
        } else {
            ui.side.set(side);
            ui.low.set(low);
        }
    });
    div()
        .relative()
        .size_full()
        .font_family(FONT)
        .select_none()
        .on_resized(move |w, h| ui.size.set((w, h)))
        .dyn_style(move |s| s.text_color(ui.pal.get().ink))
        .on_key_down(move |e| {
            let ctrl = e.modifiers.ctrl;
            match &e.key {
                Key::Named(NamedKey::Escape) => {
                    if ui.editing.get_untracked() {
                        ui.edit(false);
                    } else if ui.world.get_untracked() {
                        ui.open_world(false);
                    } else {
                        return;
                    }
                }
                Key::Character(c) if ctrl && c == "b" => {
                    ui.toggle_sidebar();
                },
                _ => return,
            }
            e.prevent_default();
        })
        // Without ShojiWM's glass the sidebar is a plain tint.
        .child(div().absolute().top(0.0).bottom(0.0).left(0.0).dyn_style(move |s| {
            // On all of the screen there is nothing behind it to see.
            if (ui.glass.get() && !window_fullscreen()) || ui.side.get() < 0.5 {
                return s.hidden();
            }
            let p = ui.pal.get();
            let tint = colour(p.pale, 1.0)
                .mix(Color::WHITE, 0.62)
                .mix(colour(p.deep, 1.0).mix(p.night, 0.78), p.dark);
            s.w(SIDEBAR + 24.0)
                .rounded(corner(ui))
                .bg(tint.with_alpha(0.93))
        }))
        .child(sidebar::sidebar(ui))
        .child(main_section(ui))
        .child(sidebar::tabs(ui))
        .child(sidebar::chrome(ui))
        .child(edge(ui))
}

/// The fine line inside the edge of the window.
fn edge(ui: Ui) -> Div {
    div()
        .absolute()
        .inset(0.0)
        .border(0.5_f32)
        .pointer_events_none()
        .dyn_style(move |s| {
            if window_fullscreen() {
                return s.hidden();
            }
            let (p, much) = (ui.pal.get(), ui.mats.get().frosted.border / 100.0);
            let line = rgba(0x0000001a).mix(rgba(0xffffff24), p.dark);
            s.rounded(corner(ui))
                .border_color(line.with_alpha(line.a * much))
        })
}
