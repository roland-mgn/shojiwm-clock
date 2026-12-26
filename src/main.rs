use anti_webui::prelude::*;

fn main() {
    App::new()
        .title("Clock")
        .app_id("shojiwm-clock")
        .run(div)
        .expect("could not open the window");
}
