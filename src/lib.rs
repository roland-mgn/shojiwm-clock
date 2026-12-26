//! A clock for ShojiWM.

mod bar;
mod cards;
mod cities;
mod controls;
mod face;
mod material;
mod metrics;
mod shoji;
mod sidebar;
mod store;
mod theme;
mod time;
mod ui;
mod world;

use anti_webui::core::window::quit;
use anti_webui::prelude::*;

/// What the window shows.
pub fn root() -> Div {
    static FLEX: &[u8] = include_bytes!("../assets/fonts/RobotoFlex.ttf");
    register_font_as(FLEX, ui::FONT).expect("the font comes with the program");
    ui::root()
}

/// Opens the window and stays until it is closed.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    App::new().app_id(shoji::APP_ID).run_shell(|| {
        open_window(
            WindowOptions::new()
                .title("Clock")
                .size(1120, 800)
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
