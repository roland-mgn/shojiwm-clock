//! What the window knows, and how its parts are put together.
//!
//! The sidebar is frosted glass, which ShojiWM draws behind the window. The main section is solid.
//! Its buttons and its search bar are water glass, which bends what is behind it in the window.

use crate::cities::City;
use crate::material::{Flow, Hue, Materials, SPLIT};
use crate::shoji::{Frost, News, Shoji};
use crate::theme::{Palette, Scheme, colour};
use crate::world::Camera;
use crate::{bar, cards, sidebar, store, time, world};
use anti_webui::prelude::*;
use std::time::Duration;

pub const FONT: &str = "Roboto Flex";
pub const SIDE: f32 = 248.0;
/// The sidebar when it is folded: room for the window buttons and an icon.
pub const RAIL: f32 = 80.0;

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
    pub folded: Signal<bool>,
    /// How wide the sidebar is now.
    pub side: Animated<f32>,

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

/// The motion of the world view: that of the live activities in shoji-bar-4 (`feel` in its
/// `liquid.rs`), so both open and close alike.
mod feel {
    use anti_webui::prelude::Spring;

    pub fn lead() -> Spring {
        Spring::from_ratio(260.0, 0.80)
    }
    pub fn trail() -> Spring {
        Spring::from_ratio(170.0, 0.92)
    }
    pub fn home() -> Spring {
        Spring::from_ratio(620.0, 1.0)
    }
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
        Self {
            mats,
            scheme,
            pal,
            glass: signal(false),
            size: signal((0.0, 0.0)),
            section: signal(Section::Timezones),
            folded: signal(false),
            side: animated(SIDE),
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
        ((w - self.side.get()).max(1.0), h)
    }

    /// The size the main section is going to have when nothing moves any more.
    pub fn main_goal(&self) -> (f32, f32) {
        let (w, h) = self.size.get();
        let side = if self.folded.get() { RAIL } else { SIDE };
        ((w - side).max(1.0), h)
    }

    pub fn home(&self) -> Spring {
        Flow::of(self.mats.get_untracked().water.flow).home()
    }

    pub fn fold(&self, folded: bool) {
        self.folded.set(folded);
        let to = if folded { RAIL } else { SIDE };
        self.side.spring_to(to, self.home());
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
        self.split.to(if on { 1.0 } else { 0.0 }, SPLIT);
        if !on {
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
        self.world.set(open);
        if open {
            self.lead.spring_to(1.0, feel::lead());
            self.trail.spring_to(1.0, feel::trail());
        } else {
            self.lead.spring_to(0.0, feel::home());
            self.trail.spring_to(0.0, feel::home());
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
    // It unfolds at once and folds once the sidebar has: the main section covers the rest, so the
    // two never have to meet in the same frame.
    let wide = signal(SIDE);
    effect(move || {
        if ui.folded.get() {
            set_timeout(Duration::from_millis(900), move || wide.set(RAIL));
        } else {
            wide.set(SIDE);
        }
    });
    effect(move || {
        let m = ui.mats.get();
        let radius = corner(ui);
        shoji.show(&Frost {
            width: wide.get() + radius.max(24.0) + 12.0,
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

#[derive(ShaderParams, Clone, Copy)]
struct FlatParams {
    sheet: [f32; 4],
    head: [f32; 4],
    tail: [f32; 4],
    /// The corner of the sheet, the corner of the tab, how far they reach for each other, and how
    /// far the tab reaches for its tail.
    shape: [f32; 4],
    feather: f32,
    color: Color,
}

static FLAT: Shader<FlatParams> = Shader::new("flat", include_str!("shaders/flat.wgsl"));

/// The left edge of the main section, run together with the selected part of the sidebar.
fn sheet(ui: Ui, tab: sidebar::Tab) -> Div {
    const PAST: f32 = 90.0;
    shader(move || {
        let (w, h) = ui.size.get();
        let side = ui.side.get();
        let flat = ui.mats.get().flat;
        let (head, tail) = tab.pieces(side);
        FLAT.params(FlatParams {
            // It goes on to the right, under the main section.
            sheet: [side + w, h * 0.5, w, h * 0.5],
            head,
            tail,
            shape: [
                corner_of_main(ui),
                sidebar::ITEM * 0.5,
                flat.merge_distance * 0.7,
                18.0,
            ],
            feather: flat.feather(),
            color: ui.pal.get().ground,
        })
    })
    .absolute()
    .left(0.0)
    .top(0.0)
    .h_full()
    .pointer_events_none()
    .dyn_style(move |s| s.w(ui.side.get() + PAST))
}

pub fn corner_of_main(ui: Ui) -> f32 {
    if window_fullscreen() {
        0.0
    } else {
        ui.mats.get().flat.radius()
    }
}

fn main_section(ui: Ui) -> Div {
    div()
        .absolute()
        .top(0.0)
        .bottom(0.0)
        .right(0.0)
        .overflow_hidden()
        .dyn_style(move |s| {
            s.left(ui.side.get())
                .rounded(corner_of_main(ui))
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
                    .child(bar::results(ui))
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
        .gap(8.0_f32)
        .on_pointer_down(|e| {
            if e.button == Some(PointerButton::Primary) {
                start_window_move();
            }
        })
        .child(
            text(move || ui.section.get().name())
                .text_size(28.0_f32)
                .font_weight(FontWeight::SEMIBOLD)
                .font_axis(b"wdth", 112.0),
        )
        .child(
            text("Not built yet. Timezones and the world view work.")
                .text_size(15.0_f32)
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
    let tab = sidebar::Tab::new(ui);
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
                Key::Character(c) if ctrl && c == "b" => ui.fold(!ui.folded.get_untracked()),
                _ => return,
            }
            e.prevent_default();
        })
        // Without ShojiWM's glass the sidebar is a plain tint.
        .child(div().absolute().top(0.0).bottom(0.0).left(0.0).dyn_style(move |s| {
            // On all of the screen there is nothing behind it to see.
            if ui.glass.get() && !window_fullscreen() {
                return s.hidden();
            }
            let p = ui.pal.get();
            let tint = colour(p.pale, 1.0)
                .mix(Color::WHITE, 0.62)
                .mix(colour(p.deep, 1.0).mix(p.night, 0.78), p.dark);
            s.w(ui.side.get() + 80.0)
                .rounded(corner(ui))
                .bg(tint.with_alpha(0.93))
        }))
        .child(sheet(ui, tab))
        .child(main_section(ui))
        .child(sidebar::sidebar(ui))
}
