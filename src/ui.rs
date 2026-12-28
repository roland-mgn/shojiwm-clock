//! What the window knows, and how its parts are put together.
//!
//! The window is solid. The sections are a bar of water glass with their names at the top, or a bar of it at
//! the bottom of a narrow window. That, the buttons and the search bar bend what is behind them in
//! the window.

use crate::alarm::{self, Alarms};
use crate::cities::City;
use crate::material::{Flow, Hue, Materials};
use crate::metrics::{INSET, NARROW, TABS, TOOLBAR};
use crate::shoji::{Frost, News, Shoji};
use crate::stopwatch::{self, Stopwatch};
use crate::theme::{Palette, Scheme};
use crate::timer::{self, Timers};
use crate::world::Camera;
use crate::{alarm_bar, alarms, bar, cards, store, tabs, time, timers, world};
use anti_webui::prelude::*;
use std::time::Duration;

pub const FONT: &str = "Roboto Flex";
/// The big numbers of the stopwatch, the timers and the alarms.
pub const NUMERALS: &str = "Clock Numerals";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Timezones,
    Alarm,
    Stopwatch,
    Timer,
}

impl Section {
    pub const ALL: [Section; 4] = [
        Section::Timezones,
        Section::Alarm,
        Section::Stopwatch,
        Section::Timer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Section::Timezones => "Timezones",
            Section::Alarm => "Alarm",
            Section::Stopwatch => "Stopwatch",
            Section::Timer => "Timer",
        }
    }
}

/// The planes over the window, for glass that ShojiWM draws. On each is what is on top of its glass. The
/// lowest has the clocks of the cities, the dial of the stopwatch and the drops of the alarms.
pub const FACES: u8 = 1;
/// The world view, and a city card while it is dragged, over the clocks of the others.
pub const OVER: u8 = 2;
/// The clock of that card, and the switch of the world view.
pub const LIFTED: u8 = 3;
/// The sections, the buttons and the search.
pub const CONTROLS: u8 = 4;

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
    /// How solid the window's ground is. ShojiWM draws glass behind the window where it can, which then
    /// shows through.
    pub solid: Signal<f32>,

    pub size: Signal<(f32, f32)>,
    pub section: Signal<Section>,
    /// The window has no room for the names of the sections at the top. There they are a bar at the
    /// bottom.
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
    /// How far the search has got from its button to a bar, 0 to 1 and a little more.
    pub wide: Animated<f32>,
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

    pub alarms: Alarms,
    pub stopwatch: Stopwatch,
    pub timers: Timers,
    /// What has the focus got it from the Tab key.
    pub tabbed: Signal<bool>,
    /// Where the pointer is in the window, for the light that spreads from there in pressed glass.
    pub touch: Signal<(f32, f32)>,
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
            solid: signal(1.0),
            size,
            section: signal(Section::Timezones),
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
            wide: animated(0.0),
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
            alarms: Alarms::new(),
            stopwatch: Stopwatch::new(),
            timers: Timers::new(),
            tabbed: signal(false),
            touch: signal((0.0, 0.0)),
        }
    }

    /// The size of the main section, which is all of the window.
    pub fn main(&self) -> (f32, f32) {
        let (w, h) = self.size.get();
        (w.max(1.0), h)
    }

    /// How much of the height of the main section the bar at the bottom is over.
    pub fn floor(&self) -> f32 {
        (TABS + INSET) * self.low.get().clamp(0.0, 1.0)
    }

    pub fn flow(&self) -> Flow {
        Flow::of(self.mats.get_untracked().water.flow)
    }

    pub fn home(&self) -> Spring {
        self.flow().home()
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
        let way = (to - self.apart.get_untracked()).abs() / bar::APART * bar::TAKES
            / if on { 1.0 } else { bar::BACK };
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
            .to(world::LAND, Transition::ms(world::TAKES).linear());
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

/// Shows what others changed: the helper answers what rings, and there are commands (`cli.rs`).
fn watch_store(ui: Ui) {
    let changed = ui_channel(move |file: String| match &file[..] {
        alarms::FILE => alarm::reload(ui),
        timers::FILE => timer::reload(ui),
        crate::watch::FILE => stopwatch::reload(ui),
        _ => {}
    });
    store::follow(move |file| changed.send(file));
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

/// Tells ShojiWM the corners of the window, and hears about light, dark and the system colour from
/// it. All of the window is frosted glass of the compositor, under its ground.
fn ask(ui: Ui) {
    let shoji = Shoji::connect(move |news| {
        match news {
            News::Scheme(s) => {
                crate::shoji::keep(&s);
                ui.scheme.set(s);
            }
            News::Glass(solid) => ui.solid.set_if_changed(solid),
            News::Gone => ui.solid.set_if_changed(1.0),
        }
    });
    effect(move || {
        let m = ui.mats.get();
        let radius = corner(ui);
        shoji.show(&Frost {
            width: crate::shoji::ALL,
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

fn main_section(ui: Ui) -> Div {
    let timezones = move || ui.section.get() == Section::Timezones;
    let alarms = move || ui.section.get() == Section::Alarm;
    let stopwatch = move || ui.section.get() == Section::Stopwatch;
    let timers = move || ui.section.get() == Section::Timer;
    div()
        .absolute()
        .inset(0.0)
        .overflow_hidden()
        .dyn_style(move |s| {
            s.rounded(corner(ui)).bg(ui.pal.get().ground.with_alpha(ui.solid.get()))
        })
        .child(show(timezones, move || cards::cards(ui)))
        .child(show(timezones, move || world::panel(ui)))
        .child(show(alarms, move || alarm::panel(ui)))
        .child(show(stopwatch, move || stopwatch::panel(ui)))
        .child(show(timers, move || timer::panel(ui)))
        // Over the cards and over the map, the window moves by its top edge.
        .child(
            div()
                .absolute()
                .left(0.0)
                .right(0.0)
                .top(0.0)
                .h(TOOLBAR)
                .on_pointer_down(tabs::move_window),
        )
        // Under the other controls, so that the open search bar is over it.
        .child(tabs::sections(ui).plane(CONTROLS))
        .child(show(timezones, move || bar::bar(ui).plane(CONTROLS)))
        .child(show(timezones, move || cards::undo(ui)))
        .child(show(alarms, move || alarm_bar::bar(ui).plane(CONTROLS)))
        .child(alarm::undo(ui))
        .child(timer::edit(ui))
        .child(timer::undo(ui))
}

/// `SHOJIWM_CLOCK_BENCH=stopwatch:10` opens a section, has things move there for so many seconds and
/// ends, so that `ANTIWEBUI_FRAME_STATS` tells what the frames took.
fn bench(ui: Ui) {
    let Ok(say) = std::env::var("SHOJIWM_CLOCK_BENCH") else {
        return;
    };
    let (name, seconds) = say.split_once(':').unwrap_or((&say, "10"));
    let Some(section) = Section::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(name)) else {
        return;
    };
    ui.section.set(section);
    if section == Section::Alarm {
        fn turn(ui: Ui) {
            set_timeout(Duration::from_millis(900), move || {
                ui.alarms.turn();
                turn(ui);
            });
        }
        turn(ui);
    }
    let seconds = seconds.parse().unwrap_or(10);
    set_timeout(Duration::from_secs(seconds), anti_webui::core::window::quit);
}

/// Has everything compiled before the first frame, so that no section is late when it is first opened.
fn preload() {
    crate::face::preload();
    crate::sky::preload();
    crate::controls::preload();
    crate::edges::preload();
    tabs::preload();
    crate::lens::preload();
    stopwatch::preload();
    alarm::preload();
    timer::preload();
}

pub fn root() -> Div {
    preload();
    let ui = Ui::new();
    tick(ui);
    watch_materials(ui);
    watch_store(ui);
    alarm::follow_it(ui);
    stopwatch::follow_it(ui);
    timer::follow_it(ui);
    ask(ui);
    bench(ui);
    // Undo is there for as long as it takes to notice a mistake.
    effect(move || {
        if ui.deleted.get().is_some() {
            set_timeout(Duration::from_secs(8), move || ui.deleted.set(None));
        }
    });
    // The sections go to the bottom when the window gets too narrow for their names, and come back with
    // the room. A window that opens narrow has them there from the start.
    let open = memo(move || ui.size.get().0 >= 1.0);
    let settled = std::cell::Cell::new(false);
    effect(move || {
        let low = if ui.narrow.get() { 1.0 } else { 0.0 };
        if !open.get() {
            return;
        }
        if settled.replace(true) {
            // It doesn't look in again once it is away.
            ui.low.spring_to(low, Spring::from_ratio(420.0, 1.0));
        } else {
            ui.low.set(low);
        }
    });
    div()
        .relative()
        .size_full()
        .font_family(FONT)
        .select_none()
        .on_resized(move |w, h| ui.size.set((w, h)))
        .on_pointer_move(move |e| {
            let scale = window_scale().as_f32();
            ui.touch.set_if_changed((e.position.x / scale, e.position.y / scale));
        })
        .dyn_style(move |s| s.text_color(ui.pal.get().ink))
        .on_key_down(move |e| {
            if e.key == Key::Named(NamedKey::Tab) {
                ui.tabbed.set(true);
            }
            if ui.section.get_untracked() == Section::Stopwatch && stopwatch::key(ui, e) {
                e.prevent_default();
            }
            if e.key != Key::Named(NamedKey::Escape) {
                return;
            }
            if ui.editing.get_untracked() {
                ui.edit(false);
            } else if ui.world.get_untracked() {
                ui.open_world(false);
            } else if !ui.alarms.escape() && !ui.timers.escape() {
                return;
            }
            e.prevent_default();
        })
        .child(main_section(ui))
        .child(tabs::window_buttons(ui))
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
