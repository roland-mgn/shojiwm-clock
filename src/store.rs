//! What the app keeps, in `~/.local/state/shojiwm-clock`: the cities that were picked in `cities.json`,
//! and what others write there with `keep`. The window and the helper that rings are two programs that
//! share these files, so each hears of what the other writes.

use crate::cities::{self, City};
use rustix::event::{PollFd, PollFlags, poll};
use rustix::fs::inotify;
use serde_json::{Value, json};
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};

/// What a new clock starts with, after the city of this computer's own time zone.
const FIRST: [(&str, &str); 5] = [
    ("New York", "America/New_York"),
    ("London", "Europe/London"),
    ("Tokyo", "Asia/Tokyo"),
    ("Sydney", "Australia/Sydney"),
    ("São Paulo", "America/Sao_Paulo"),
];

const CITIES: &str = "cities.json";

/// The folder that all of it is in.
pub fn folder() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/state")))?;
    Some(base.join("shojiwm-clock"))
}

fn path(file: &str) -> Option<PathBuf> {
    Some(folder()?.join(file))
}

/// Tells of files that are written in a folder or moved into it, as an inotify watch that can be polled
/// and doesn't block.
pub fn changes(folder: &Path) -> rustix::io::Result<OwnedFd> {
    use inotify::{CreateFlags, WatchFlags};
    let watch = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK)?;
    inotify::add_watch(&watch, folder, WatchFlags::CLOSE_WRITE | WatchFlags::MOVED_TO)?;
    Ok(watch)
}

/// Calls this from another thread with the name of each file that is written from now on, as the window
/// and the helper both change them.
pub fn follow(tell: impl Fn(String) + Send + 'static) {
    let Some(folder) = folder() else { return };
    let run = move || -> std::io::Result<()> {
        std::fs::create_dir_all(&folder)?;
        let watch = changes(&folder)?;
        let mut buffer = [std::mem::MaybeUninit::uninit(); 4096];
        loop {
            poll(&mut [PollFd::new(&watch, PollFlags::IN)], None)?;
            let mut names = inotify::Reader::new(&watch, &mut buffer);
            while let Ok(event) = names.next() {
                if let Some(name) = event.file_name().and_then(|n| n.to_str().ok()) {
                    tell(name.to_string());
                }
            }
        }
    };
    let _ = std::thread::Builder::new().name("store".into()).spawn(run);
}

/// Takes a file that only one program can have, for as long as what this gives is kept. `None` if another
/// one has it.
pub fn lock(file: &str) -> std::io::Result<Option<std::fs::File>> {
    let path = path(file).ok_or(std::io::ErrorKind::NotFound)?;
    std::fs::create_dir_all(path.parent().unwrap_or(&path))?;
    let file = std::fs::File::create(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

/// What is in one of the files, if it is there.
pub fn read(file: &str) -> Option<String> {
    std::fs::read_to_string(path(file)?).ok()
}

/// Replaces what is in one of the files.
pub fn keep(file: &str, text: &str) {
    if let Some(path) = path(file)
        && let Err(e) = replace(&path, text)
    {
        eprintln!("could not write {}: {e}", path.display());
    }
}

pub fn forget(file: &str) {
    if let Some(path) = path(file) {
        let _ = std::fs::remove_file(path);
    }
}

pub fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Written beside it first, so a crash never leaves half a file.
    let new = path.with_extension(format!("{}.new", std::process::id()));
    std::fs::write(&new, text)?;
    std::fs::rename(new, path)
}

pub fn first(here: Option<&str>) -> Vec<&'static City> {
    let mut list: Vec<&'static City> = here.and_then(cities::of_zone).into_iter().collect();
    for (name, zone) in FIRST {
        if let Some(c) = cities::find(name, zone)
            && !list.iter().any(|l| std::ptr::eq(*l, c))
        {
            list.push(c);
        }
    }
    list
}

fn parse(text: &str) -> Option<Vec<&'static City>> {
    let list: Value = serde_json::from_str(text).ok()?;
    Some(
        list.as_array()?
            .iter()
            .filter_map(|c| cities::find(c.get("name")?.as_str()?, c.get("zone")?.as_str()?))
            .collect(),
    )
}

fn write(list: &[&'static City]) -> String {
    let list: Vec<Value> = list
        .iter()
        .map(|c| json!({ "name": c.name, "zone": c.zone }))
        .collect();
    format!("{:#}", Value::from(list))
}

/// The kept cities, or the ones to start with where nothing was kept yet.
pub fn load() -> Vec<&'static City> {
    read(CITIES)
        .and_then(|t| parse(&t))
        .unwrap_or_else(|| first(crate::time::here().iana_name()))
}

pub fn save(list: &[&'static City]) {
    keep(CITIES, &write(list));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_the_city_here() {
        let list = first(Some("Europe/Rome"));
        assert_eq!(list[0].name, "Rome");
        assert_eq!(list.len(), 6);
        // The city here isn't there twice.
        assert_eq!(first(Some("Asia/Tokyo")).len(), 5);
        assert_eq!(first(None).len(), 5);
    }

    #[test]
    fn keeps_cities_and_their_order() {
        let dir = std::env::temp_dir().join(format!("shojiwm-clock-{}", std::process::id()));
        let file = dir.join("cities.json");
        let mut list = first(Some("Europe/Rome"));
        list.reverse();
        replace(&file, &write(&list)).unwrap();
        let back = parse(&std::fs::read_to_string(&file).unwrap()).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(back, list);
    }

    #[test]
    fn an_empty_list_stays_empty_and_a_broken_one_starts_over() {
        assert_eq!(parse("[]"), Some(vec![]));
        assert_eq!(parse("{"), None);
        assert_eq!(parse(r#"[{"name":"Atlantis","zone":"Sea/Deep"}]"#), Some(vec![]));
    }
}
