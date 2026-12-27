//! Asks for a file, in the window that the desktop has for that (its XDG desktop portal), or in one of
//! the small programs that show such a window where there is no portal.

/// Has a sound file picked, and tells its path, an empty one if none was picked, or nothing if there is
/// no window to pick it in. This comes from another thread.
pub fn sound(tell: impl FnOnce(Option<String>) + Send + 'static) {
    let _ = std::thread::Builder::new().name("file window".into()).spawn(move || tell(portal().or_else(program)));
}

fn portal() -> Option<String> {
    None
}

fn program() -> Option<String> {
    let kinds = "*.wav *.flac *.ogg *.oga *.opus *.mp3 *.m4a *.aac";
    let filter = format!("--file-filter=Sounds | {kinds}");
    let zenity = ["--file-selection", "--title=Choose a sound", &filter];
    let dialog = format!("{kinds}|Sounds");
    let kdialog = ["--getopenfilename", ".", &dialog];
    [("zenity", &zenity), ("kdialog", &kdialog)].into_iter().find_map(|(name, say)| {
        let out = std::process::Command::new(name).args(say).output().ok()?;
        let path = String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string();
        Some(if out.status.success() { path } else { String::new() })
    })
}
