//! A clock for ShojiWM.

mod alarm;
mod alarm_bar;
mod alarm_set;
mod alarms;
mod bar;
mod cards;
mod choose;
mod cities;
mod cli;
mod controls;
mod edges;
mod face;
mod lens;
mod material;
mod metrics;
mod tabs;
mod ring;
mod ringer;
mod shoji;
mod show;
mod sky;
mod sound;
mod stopwatch;
mod store;
mod theme;
mod time;
mod timer;
mod timers;
mod ui;
mod watch;
mod world;

use anti_webui::core::window::quit;
use anti_webui::prelude::*;

pub(crate) fn font() {
    static FLEX: &[u8] = include_bytes!("../assets/fonts/RobotoFlex.ttf");
    register_font_as(FLEX, ui::FONT).expect("the font comes with the program");
    static ROUND: &[u8] = include_bytes!("../assets/fonts/ClockNumerals.ttf");
    register_font_as(ROUND, ui::NUMERALS).expect("the font comes with the program");
}

/// What the window shows.
pub fn root() -> Div {
    font();
    ui::root()
}

/// What the window of `show_controls` shows.
pub fn controls() -> Div {
    font();
    show::root()
}

/// Opens a window to try the toggle and the slider in.
pub fn show_controls() -> Result<(), Box<dyn std::error::Error>> {
    App::new().app_id(shoji::APP_ID).run_shell(|| {
        open_window(
            WindowOptions::new()
                .title("Controls")
                .size(show::SIZE.0, show::SIZE.1)
                .background(Color::TRANSPARENT)
                .decorations(DecorationMode::Client)
                .top_level(),
            || {
                on_cleanup(quit);
                controls()
            },
        );
    })
}

/// How big the window opens. `SHOJIWM_CLOCK_SIZE=420x560` tries another size.
fn size() -> (i32, i32) {
    std::env::var("SHOJIWM_CLOCK_SIZE")
        .ok()
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1120, 800))
}

/// Waits for alarms and timers without a window, until it is stopped.
pub fn wait() -> Result<(), Box<dyn std::error::Error>> {
    ringer::run()
}

/// Rings what rings now, until it is answered.
pub fn show_ring() -> Result<(), Box<dyn std::error::Error>> {
    ring::run()
}

pub use cli::{is_one as is_command, run as command};

/// Opens the window and stays until it is closed. Where one is open already that comes to the front.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Two would write over what the other keeps. It is held until the program ends.
    let lock = store::lock("window.lock");
    if matches!(lock, Ok(None)) {
        return shoji::activate();
    }
    let size = size();
    ringer::see_to_it();
    App::new().app_id(shoji::APP_ID).run_shell(move || {
        open_window(
            WindowOptions::new()
                .title("Clock")
                .size(size.0, size.1)
                .background(Color::TRANSPARENT)
                .decorations(DecorationMode::Client)
                .top_level(),
            || {
                // The program is this window.
                on_cleanup(quit);
                root()
            },
        );
    })
}
