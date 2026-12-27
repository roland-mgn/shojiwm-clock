fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.first().is_some_and(|w| shojiwm_clock::is_command(w)) {
        match shojiwm_clock::command(&words) {
            Ok(said) => println!("{said}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let (result, what) = match words.first().map(String::as_str) {
        // The helper that rings while the window is closed, and what rings.
        Some("--ringer") => (shojiwm_clock::wait(), "wait for alarms"),
        Some("--ring") => (shojiwm_clock::show_ring(), "ring"),
        // A window to try the toggle and the slider in.
        Some("--controls") => (shojiwm_clock::show_controls(), "show the controls"),
        _ => (shojiwm_clock::run(), "open the window"),
    };
    if let Err(e) = result {
        eprintln!("could not {what}: {e}");
        std::process::exit(1);
    }
}
