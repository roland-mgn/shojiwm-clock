//! Asks for a file, in the window that the desktop has for that (its XDG desktop portal), or in one of
//! the small programs that show such a window where there is no portal.

use std::collections::HashMap;
use std::path::PathBuf;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

const KINDS: [&str; 8] = ["*.wav", "*.flac", "*.ogg", "*.oga", "*.opus", "*.mp3", "*.m4a", "*.aac"];

/// Has a sound file picked, and tells its path, an empty one if none was picked, or nothing if there is
/// no window to pick it in. This comes from another thread.
pub fn sound(tell: impl FnOnce(Option<String>) + Send + 'static) {
    let ask = move || tell(portal().ok().or_else(program));
    let _ = std::thread::Builder::new().name("file window".into()).spawn(ask);
}

fn portal() -> Result<String, Box<dyn std::error::Error>> {
    let bus = Connection::session()?;
    let own = bus.unique_name().ok_or("no name")?.trim_start_matches(':').replace('.', "_");
    let token = format!("shojiwm_clock_{}", std::process::id());
    // It answers here, and may do so before the call is back.
    let at = format!("/org/freedesktop/portal/desktop/request/{own}/{token}");
    let request = Proxy::new(&bus, "org.freedesktop.portal.Desktop", at.as_str(), "org.freedesktop.portal.Request")?;
    let mut answers = request.receive_signal("Response")?;
    let chooser = Proxy::new(
        &bus,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.FileChooser",
    )?;
    let globs: Vec<(u32, &str)> = KINDS.iter().map(|k| (0, *k)).collect();
    let options: HashMap<&str, Value> = HashMap::from([
        ("handle_token", Value::from(token.as_str())),
        ("accept_label", Value::from("Choose")),
        ("filters", Value::from(vec![("Sounds", globs)])),
    ]);
    let _: OwnedObjectPath = chooser.call("OpenFile", &("", "Choose a sound", options))?;
    let answer = answers.next().ok_or("no answer")?;
    let (code, mut results): (u32, HashMap<String, OwnedValue>) = answer.body().deserialize()?;
    if code == 1 {
        return Ok(String::new());
    }
    let uris: Vec<String> = results.remove("uris").ok_or("no file")?.try_into()?;
    Ok(uris.first().and_then(|u| file(u)).ok_or("not a file")?)
}

/// The path in "file:///home/me/My%20song.mp3".
fn file(uri: &str) -> Option<String> {
    let bytes = uri.strip_prefix("file://")?.as_bytes();
    let mut path = Vec::new();
    let mut n = 0;
    while n < bytes.len() {
        let hex = bytes.get(n + 1..n + 3).filter(|_| bytes[n] == b'%');
        let code = hex.and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        path.push(code.unwrap_or(bytes[n]));
        n += if code.is_some() { 3 } else { 1 };
    }
    let path = String::from_utf8(path).ok()?;
    path.starts_with('/').then_some(path)
}

fn program() -> Option<String> {
    let kinds = KINDS.join(" ");
    let filter = format!("--file-filter=Sounds | {kinds}");
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let home = home.to_string_lossy();
    let zenity = ["--file-selection", "--title=Choose a sound", &filter];
    let dialog = format!("{kinds}|Sounds");
    let kdialog = ["--getopenfilename", &home, &dialog];
    [("zenity", &zenity), ("kdialog", &kdialog)].into_iter().find_map(|(name, say)| {
        let out = std::process::Command::new(name).args(say).output().ok()?;
        let path = String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string();
        Some(if out.status.success() { path } else { String::new() })
    })
}

#[cfg(test)]
#[test]
fn reads_where_a_file_is() {
    assert_eq!(file("file:///home/me/My%20song.mp3").as_deref(), Some("/home/me/My song.mp3"));
    assert_eq!(file("file:///a/100%.ogg").as_deref(), Some("/a/100%.ogg"));
    assert_eq!(file("https://example.org/a.mp3"), None);
}
