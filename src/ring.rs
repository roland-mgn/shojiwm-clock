//! What happens when an alarm or a timer rings, whether the window is open or not: a program of its own
//! without a window, `shojiwm-clock --ring`, which the helper starts. It plays the sound, and shoji-bar-4
//! shows what rings, from `ringing.json`. Without that bar it is a notification with the same buttons. It goes by the files that the window writes and answers in them, so it
//! is gone as soon as the alarm was answered somewhere else.

use crate::alarms::{self, LATE, Sound, clock};
use crate::sound::{self, Playing};
use crate::timers::{self, State};
use crate::{store, time};
use serde_json::json;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::Value;

/// How long after it is shown the sound starts, in milliseconds.
const SOUND: u64 = 380;
/// It is quiet after this many milliseconds, and stays there until it is answered.
const QUIET: i64 = 5 * 60_000;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    Alarm(u64),
    Timer(u64),
}

/// Something that rings, or should have.
#[derive(Clone, Debug, PartialEq)]
struct Due {
    which: Which,
    at: i64,
    name: String,
    /// The big words.
    time: String,
    sound: Sound,
    /// How long it snoozes, where it does.
    nap: Option<i64>,
}

/// All that ring or should have by now.
fn due(now: i64) -> Vec<Due> {
    let zone = time::here();
    let alarms = alarms::load().into_iter().filter_map(|a| {
        Some(Due {
            which: Which::Alarm(a.id),
            at: a.due(now, &zone)?,
            name: a.named(),
            time: clock(a.time),
            nap: a.snooze.then_some(a.nap),
            sound: a.sound,
        })
    });
    let timers = timers::load().into_iter().filter_map(|t| match t.state {
        State::Runs(at) | State::Over(at) if at <= now => Some(Due {
            which: Which::Timer(t.id),
            at,
            name: t.named(),
            time: String::from("0:00"),
            sound: sound::TIMER,
            nap: None,
        }),
        _ => None,
    });
    alarms.chain(timers).collect()
}

/// The one to show: what is there stays while it still sounds. Then come those that still sound, the
/// first one first, and then those that don't, the last one first.
fn front(all: &[Due], there: Option<Which>, now: i64) -> Option<Due> {
    let sounds = |d: &&Due| now - d.at < QUIET;
    let there = all.iter().find(|d| Some(d.which) == there);
    (there.filter(sounds))
        .or_else(|| all.iter().filter(sounds).min_by_key(|d| d.at))
        .or(there)
        .or_else(|| all.iter().max_by_key(|d| d.at))
        .cloned()
}

/// Stops it, or has it snooze or run again.
fn answer(which: Which, other: bool) {
    match which {
        Which::Alarm(id) => {
            let mut list = alarms::load();
            if let Some(a) = list.iter_mut().find(|a| a.id == id) {
                let now = timers::now();
                if other { a.snooze(now) } else { a.stop(now) }
                alarms::save(&list);
            }
        }
        Which::Timer(id) => {
            let mut list = timers::load();
            if let Some(t) = list.iter_mut().find(|t| t.id == id) {
                t.ring();
                if other { t.press_other(timers::now()) } else { t.press(timers::now()) }
                timers::save(&list);
            }
        }
    }
}

/// Answers what rings now, and says what that was.
pub fn press(other: bool) -> Option<String> {
    let now = timers::now();
    let due = front(&due(now), None, now)?;
    if other && due.nap.is_none() && matches!(due.which, Which::Alarm(_)) {
        return Some(format!("{} doesn't snooze", due.name));
    }
    answer(due.which, other);
    Some(format!("{}  {}", due.time, due.name))
}

/// How long ago that was, in words, from a minute on.
fn ago(ms: i64) -> Option<String> {
    let minutes = ms / 60_000;
    Some(match (minutes / 1440, minutes / 60, minutes) {
        (0, 0, 0) => return None,
        (0, 0, m) => format!("{m} min ago"),
        (0, h, _) => format!("{h} h ago"),
        (1, ..) => String::from("yesterday"),
        (d, ..) => format!("{d} days ago"),
    })
}

/// What the program is told while it waits.
enum Told {
    /// One of the files changed.
    File,
    /// A button of the notification with this number was pressed. Whether it was the second one.
    Pressed(u32, bool),
}

/// Where notifications are shown.
struct Notes(Connection);

const NOTES: &str = "org.freedesktop.Notifications";

/// What is kept while something rings, for the bar.
const RINGING: &str = "ringing.json";
/// How often the bar is asked whether it is still there.
const ASKS: Duration = Duration::from_secs(3);

/// Whether shoji-bar-4 is there and shows what rings.
fn bar_shows() -> bool {
    let ask = || -> Option<bool> {
        let folder = std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
        let display = std::env::var("WAYLAND_DISPLAY").ok()?;
        let mut bar = UnixStream::connect(folder.join(format!("shoji-bar-4.{display}.sock"))).ok()?;
        bar.set_read_timeout(Some(Duration::from_secs(1))).ok()?;
        writeln!(bar, "clock").ok()?;
        let mut answer = String::new();
        BufReader::new(bar).read_line(&mut answer).ok()?;
        Some(answer.trim() == "ok")
    };
    ask().unwrap_or(false)
}

/// What is said of one that rings: a note under its name, and what its second button does.
fn words(due: &Due, now: i64) -> (String, Option<String>) {
    match (ago(now - due.at).filter(|_| now - due.at > LATE), due.which, due.nap) {
        (Some(ago), ..) => (format!("Missed, {ago}"), None),
        (_, Which::Timer(_), _) => (String::new(), Some(String::from("Repeat"))),
        (_, _, nap) => (String::new(), nap.map(|nap| format!("Snooze {nap} min"))),
    }
}

fn keep(due: &Due, now: i64) {
    let (note, other) = words(due, now);
    let v = json!({
        "key": format!("{:?}:{}", due.which, due.at),
        "name": due.name,
        "time": due.time,
        "note": note,
        "other": other,
        "timer": matches!(due.which, Which::Timer(_)),
    });
    store::keep(RINGING, &v.to_string());
}

impl Notes {
    fn proxy(bus: &Connection) -> zbus::Result<Proxy<'static>> {
        Proxy::new(bus, NOTES, "/org/freedesktop/Notifications", NOTES)
    }

    fn new(tell: &Sender<Told>) -> zbus::Result<Self> {
        let bus = Connection::session()?;
        let pressed = Self::proxy(&bus)?.receive_signal("ActionInvoked")?;
        let closed = Self::proxy(&bus)?.receive_signal("NotificationClosed")?;
        let (a, b) = (tell.clone(), tell.clone());
        std::thread::spawn(move || {
            for m in pressed {
                if let Ok((id, key)) = m.body().deserialize::<(u32, String)>() {
                    let _ = a.send(Told::Pressed(id, key == "other"));
                }
            }
        });
        std::thread::spawn(move || {
            for m in closed {
                // 2 is that someone put it away, which stops it.
                if let Ok((id, 2)) = m.body().deserialize::<(u32, u32)>() {
                    let _ = b.send(Told::Pressed(id, false));
                }
            }
        });
        Ok(Self(bus))
    }

    fn show(&self, due: &Due, now: i64) -> zbus::Result<u32> {
        let (note, other) = words(due, now);
        let missed = !note.is_empty();
        let body = match due.which {
            _ if missed => format!("{}. {note}", due.time),
            Which::Timer(_) => String::from("Time is up"),
            Which::Alarm(_) => due.time.clone(),
        };
        let mut actions = vec!["stop", if missed { "OK" } else { "Stop" }];
        if let Some(other) = &other {
            actions.extend(["other", other]);
        }
        // Critical ones stay until they are answered, and also come while others are kept quiet.
        let hints: HashMap<&str, Value> = HashMap::from([
            ("urgency", Value::from(2_u8)),
            ("category", Value::from("alarm")),
            ("suppress-sound", Value::from(true)),
            ("desktop-entry", Value::from(crate::shoji::APP_ID)),
        ]);
        let words = ("Clock", 0_u32, "alarm-symbolic", &due.name, &body, actions, hints, 0_i32);
        Self::proxy(&self.0)?.call("Notify", &words)
    }

    fn close(&self, id: u32) {
        let _: zbus::Result<()> = Self::proxy(&self.0).and_then(|p| p.call("CloseNotification", &(id,)));
    }
}

/// Opens the window, where nothing else can show what rings.
fn open_window() {
    if let Ok(program) = std::env::current_exe() {
        let _ = std::process::Command::new(program).spawn();
    }
}

/// Rings until everything that rings now is answered.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let (tell, told) = channel();
    let files = tell.clone();
    store::follow(move |file| {
        if file.ends_with(".json") {
            let _ = files.send(Told::File);
        }
    });
    let notes = Notes::new(&tell).ok();
    let mut there: Option<Due> = None;
    let mut note = None;
    // It came while the computer slept, and is only shown.
    let mut missed = false;
    // The window was opened for it, as nothing else could show it.
    let mut opened = false;
    let mut playing: Option<Playing> = None;
    let mut beat = Instant::now();
    let mut ask = Instant::now();
    loop {
        let now = timers::now();
        let next = front(&due(now), there.as_ref().map(|t| t.which), now);
        let Some(next) = next else {
            break;
        };
        if there.as_ref().is_none_or(|t| (t.which, t.at) != (next.which, next.at)) {
            playing = None;
            missed = now - next.at > LATE;
            if let (Some(notes), Some(id)) = (&notes, note.take()) {
                notes.close(id);
            }
            keep(&next, now);
            (ask, opened) = (Instant::now(), false);
            beat = Instant::now() + Duration::from_millis(SOUND);
        }
        // The bar may also go while it shows it.
        if note.is_none() && !opened && Instant::now() >= ask {
            ask = Instant::now() + ASKS;
            if !bar_shows() {
                note = notes.as_ref().and_then(|n| n.show(&next, now).ok());
                opened = note.is_none();
                if opened {
                    open_window();
                }
            }
        }
        let sounds = !missed && now - next.at < QUIET;
        if sounds && Instant::now() >= beat {
            // A file is played to its end before it starts again.
            let still = matches!(next.sound, Sound::File(_)) && playing.as_mut().is_some_and(|p| !p.is_over());
            if !still {
                drop(playing.take());
                playing = Playing::start(&next.sound);
            }
            beat = Instant::now() + Duration::from_millis(sound::EVERY);
        } else if !sounds {
            playing = None;
        }
        let which = next.which;
        there = Some(next);
        let wait = beat.saturating_duration_since(Instant::now());
        // Another one may come while this one is there.
        let wait = if wait.is_zero() { Duration::from_secs(1) } else { wait.min(Duration::from_secs(1)) };
        if let Ok(Told::Pressed(id, other)) = told.recv_timeout(wait)
            && Some(id) == note
        {
            answer(which, other);
        }
    }
    if let (Some(notes), Some(id)) = (&notes, note) {
        notes.close(id);
    }
    store::forget(RINGING);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(id: u64, at: i64) -> Due {
        let time = String::from("14:40");
        Due { which: Which::Alarm(id), at, name: "Tea".into(), time, sound: Sound::Made(0), nap: Some(9) }
    }

    #[test]
    fn one_after_the_other() {
        let now = 100 * 60_000;
        let ago = |id: u64, minutes: i64| at(id, now - minutes * 60_000);
        let first = |all: &[Due], there: Option<u64>| front(all, there.map(Which::Alarm), now).map(|d| d.which);
        assert_eq!(first(&[], Some(1)), None);
        // Two that ring together: the one that is there stays, and the other one is next.
        let both = [ago(1, 1), ago(2, 1)];
        assert_eq!(first(&both, None), Some(Which::Alarm(1)));
        assert_eq!(first(&both, Some(2)), Some(Which::Alarm(2)));
        assert_eq!(first(&both[1..], Some(1)), Some(Which::Alarm(2)));
        // One that rings goes before those that only hang there.
        let old = [ago(1, 50), ago(2, 0), ago(3, 20)];
        assert_eq!(first(&old, Some(1)), Some(Which::Alarm(2)));
        assert_eq!(first(&[ago(1, 50), ago(3, 20)], None), Some(Which::Alarm(3)));
        assert_eq!(first(&[ago(1, 50), ago(3, 20)], Some(1)), Some(Which::Alarm(1)));
    }

    #[test]
    fn says_how_long_ago() {
        assert_eq!(ago(59_000), None);
        assert_eq!(ago(12 * 60_000).unwrap(), "12 min ago");
        assert_eq!(ago(125 * 60_000).unwrap(), "2 h ago");
        assert_eq!(ago(1500 * 60_000).unwrap(), "yesterday");
    }
}
