fn main() {
    if let Err(e) = shojiwm_clock::run() {
        eprintln!("could not open the window: {e}");
        std::process::exit(1);
    }
}
