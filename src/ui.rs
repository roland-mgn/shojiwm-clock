//! What the window knows, and how its parts are put together.
//!
//! The sidebar is frosted glass, which ShojiWM draws behind the window. The main section is solid.
//! Its buttons and its search bar are water glass, which bends what is behind it in the window.

use crate::cities::City;
use crate::material::{Flow, Hue, Materials};
use crate::metrics::{NARROW, SIDEBAR, TEXT};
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
    /// The sidebar is there, or on its way.
    pub shown: Signal<bool>,
    /// How wide the sidebar is now.
    pub side: Animated<f32>,
    /// The window has no room for the sidebar next to the main section. There it goes away by
    /// itself, and pushes the main section aside while it is shown.
    pub narrow: Memo<bool>,
    /// How much it pushes instead of taking room, 0 to 1.
    push: Animated<f32>,

    pub now: Signal<jiff::Timestamp>,
    /// Changes once a minute.
    pub minute: Memo<i64>,
    /// Where the drop of the seconds is and where it comes from, in turns.
    pub second: Animated<f32>,
    pub second_tail: Animated<f32>,

    pub cities: Signal<Cities>,
    /// What was deleted last and where it was, until it can no longer be brought back.
    pub deleted: Signal<Option<Cities>>,

    pub query: Signal<String>,
    pub searching: Signal<bool>,
    /// Which of the cities that were found Enter takes.
    pub pointed: Signal<usize>,

    pub editing: Signal<bool>,
    pub picked: Signal<Cities>,
    /// How far Edit has split, 0 to 1.
    pub split: Animated<f32>,

    /// The world view is open.
    pub world: Signal<bool>,
    /// Its edges on their way from the globe button to where they belong: the ones that go away
    /// from the button, and the ones that stay near it and let go later.
    pub lead: Animated<f32>,
    pub trail: Animated<f32>,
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
        let push = follow(
            move || if narrow.get() { 1.0 } else { 0.0 },
            Flow::of(mats.get_untracked().water.flow).home(),
        );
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
            push,
            now,
            minute: memo(move || now.get().as_second().div_euclid(60)),
            second: animated(turn),
            second_tail: animated(turn),
            cities: signal(cities),
            deleted: signal(None),
            query: signal(String::new()),
            searching: signal(false),
            pointed: signal(0),
            editing: signal(false),
            picked: signal(Vec::new()),
            split: animated(0.0),
            world: signal(false),
            lead: animated(0.0),
            trail: animated(0.0),
            camera: Camera::new(look_at),
            visiting: signal(None),
        }
    }

    /// The size of the main section.
    pub fn main(&self) -> (f32, f32) {
        let (w, h) = self.size.get();
        let taken = self.side.get() * (1.0 - self.push.get().clamp(0.0, 1.0));
        ((w - taken).max(1.0), h)
    }

    /// How much of the main section is in the window: less than all while it is pushed aside.
    pub fn visible(&self) -> f32 {
        (self.size.get().0 - self.side.get()).max(1.0)
    }

    /// The size the main section is going to have when nothing moves any more.
    pub fn main_goal(&self) -> (f32, f32) {
        let (w, h) = self.size.get();
        let taken = self.shown.get() && !self.narrow.get();
        ((w - if taken { SIDEBAR } else { 0.0 }).max(1.0), h)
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

    pub fn show_sidebar(&self, on: bool) {
        self.shown.set(on);
        // Put away it stays away: nothing of it looks in again.
        let way = Spring::from_ratio(420.0, 1.0);
        self.side.spring_to(if on { SIDEBAR } else { 0.0 }, way);
    }

    pub fn add(&self, c: &'static City) {
        if !has(&self.cities.get_untracked(), c) {
            self.cities.update(|l| l.push(c));
            self.keep();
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
        if open {
            self.edit(false);
            self.lead.spring_to(1.0, self.flow().lead());
            self.trail.spring_to(1.0, self.flow().trail());
        } else {
            let home = Spring::from_ratio(620.0, 1.0);
            self.lead.spring_to(0.0, home);
            self.trail.spring_to(0.0, home);
            self.visiting.set(None);
        }
    }

    /// What a city that was found is for: a look at it on the open map, or a new clock.
    pub fn choose(&self, c: &'static City) {
        if self.world.get_untracked() {
            self.visiting.set(Some(c));
            self.camera.go(c);
        } else {
            self.add(c);
        }
        self.query.set(String::new());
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
        if ui.shown.get() {
            wide.set(SIDEBAR);
        } else {
            set_timeout(Duration::from_millis(700), move || {
                if !ui.shown.get_untracked() {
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
                .w(ui.visible())
                .bg(ui.pal.get().ground)
        })
        .child(show(
            move || ui.section.get() == Section::Timezones,
            move || {
                div()
                    .absolute()
                    .left(0.0)
                    .top(0.0)
                    .bottom(0.0)
                    .dyn_style(move |s| s.w(ui.main().0))
                    .child(cards::cards(ui))
                    .child(world::panel(ui))
                    .child(bar::bar(ui))
                    .child(bar::results(ui))
                    .child(cards::undo(ui))
            },
        ))
        .child(show(
            move || ui.section.get() != Section::Timezones,
            move || not_yet(ui),
        ))
        // Pushed aside, a press on it brings it back.
        .child(show(
            move || ui.narrow.get() && ui.shown.get(),
            move || {
                div()
                    .absolute()
                    .inset(0.0)
                    .bg(rgba(0x00000000))
                    .on_pointer_down(|e| e.stop_propagation())
                    .on_click(move |_| ui.show_sidebar(false))
            },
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
    // It goes away when the window gets too narrow for it, and comes back with the room if it was
    // there before.
    let was = std::cell::Cell::new(true);
    let last = std::cell::Cell::new(false);
    effect(move || {
        let narrow = ui.narrow.get();
        if last.replace(narrow) != narrow {
            if narrow {
                was.set(ui.shown.get_untracked());
                ui.show_sidebar(false);
            } else if was.get() {
                ui.show_sidebar(true);
            }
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
                    ui.show_sidebar(!ui.shown.get_untracked());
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
