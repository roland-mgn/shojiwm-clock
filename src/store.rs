//! The cities that were picked, kept in `~/.local/state/shojiwm-clock/cities.json`.

use crate::cities::{self, City};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// What a new clock starts with, after the city of this computer's own time zone.
const FIRST: [(&str, &str); 5] = [
    ("New York", "America/New_York"),
    ("London", "Europe/London"),
    ("Tokyo", "Asia/Tokyo"),
    ("Sydney", "Australia/Sydney"),
    ("São Paulo", "America/Sao_Paulo"),
];

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/state")))?;
    Some(base.join("shojiwm-clock/cities.json"))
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

fn write(path: &Path, list: &[&'static City]) -> std::io::Result<()> {
    let list: Vec<Value> = list
        .iter()
        .map(|c| json!({ "name": c.name, "zone": c.zone }))
        .collect();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Written beside it first, so a crash never leaves half a list.
    let new = path.with_extension("new");
    std::fs::write(&new, serde_json::to_string_pretty(&list)?)?;
    std::fs::rename(new, path)
}

/// The kept cities, or the ones to start with where nothing was kept yet.
pub fn load() -> Vec<&'static City> {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| parse(&t))
        .unwrap_or_else(|| first(crate::time::here().iana_name()))
}

pub fn save(list: &[&'static City]) {
    let Some(path) = path() else {
        return;
    };
    if let Err(e) = write(&path, list) {
        eprintln!("could not keep the cities in {}: {e}", path.display());
    }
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
        write(&file, &list).unwrap();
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
