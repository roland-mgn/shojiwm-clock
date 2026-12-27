//! A clock for ShojiWM.

mod alarm;
mod alarm_bar;
mod alarm_set;
mod alarms;
mod bar;
mod cards;
mod choose;
mod cities;
mod controls;
mod edges;
mod face;
mod fall;
mod material;
mod metrics;
mod rail;
mod ringer;
mod shoji;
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

fn font() {
    static FLEX: &[u8] = include_bytes!("../assets/fonts/RobotoFlex.ttf");
    register_font_as(FLEX, ui::FONT).expect("the font comes with the program");
}

/// What the window shows.
pub fn root() -> Div {
    font();
    ui::root()
}

/// What is shown when something rings.
pub fn ring() -> Div {
    fall::root()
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

/// Shows what rings now, until it is answered.
pub fn show_ring() -> Result<(), Box<dyn std::error::Error>> {
    fall::run()
}

/// Opens the window and stays until it is closed.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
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
