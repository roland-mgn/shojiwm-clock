fn main() {
    let (result, what) = match std::env::args().nth(1).as_deref() {
        // The helper that rings while the window is closed, and what it shows.
        Some("--ringer") => (shojiwm_clock::wait(), "wait for alarms"),
        Some("--ring") => (shojiwm_clock::show_ring(), "show what rings"),
        _ => (shojiwm_clock::run(), "open the window"),
    };
    if let Err(e) = result {
        eprintln!("could not {what}: {e}");
        std::process::exit(1);
    }
}
