//! The clock from a terminal, a launcher or a key binding: `shojiwm-clock timer 10m tea`. It changes the
//! same files as the window and the helper, which both follow them, so nothing has to be open.

use crate::alarms::{self, Alarm, NAME};
use crate::timers::{self, MOST, State, Timer, clock};
use crate::watch::{self, Watch};
use crate::{ring, time};

const HELP: &str = "\
shojiwm-clock                            opens the window, or brings it back
shojiwm-clock timer 10m tea              starts a timer: 10m, 1h30m, 90s, 1:30, or 10 for minutes
shojiwm-clock timer list
shojiwm-clock timer pause|resume|add|stop [id]
                                         add is one minute more; without an id it is the one that ends next
shojiwm-clock stopwatch [start|stop|lap|reset]
shojiwm-clock alarm 7:30 wake up         sets an alarm that rings once; also \"tea in 20 min\"
shojiwm-clock stop                       stops what rings
shojiwm-clock snooze                     snoozes an alarm that rings, and repeats a timer";

/// Whether this is a command and not the window or the helper.
pub fn is_one(word: &str) -> bool {
    !word.starts_with("--") || word == "--help"
}

pub fn run(words: &[String]) -> Result<String, String> {
    let words: Vec<&str> = words.iter().flat_map(|w| w.split_whitespace()).collect();
    let now = timers::now();
    match &words[..] {
        ["timer", "list"] | ["timer"] => Ok(told(&timers::load(), now)),
        ["timer", what @ ("pause" | "resume" | "add" | "stop"), rest @ ..] => {
            let id = match rest {
                [] => None,
                [id] => Some(id.parse().map_err(|_| format!("{id} is not the number of a timer"))?),
                _ => return Err(format!("only one timer at a time: timer {what} [id]")),
            };
            let mut list = timers::load();
            let said = change(&mut list, what, id, now)?;
            timers::save(&list);
            Ok(said)
        }
        ["timer", rest @ ..] => {
            let (length, name) = typed(rest).ok_or("no time in that, try: timer 10m tea")?;
            let mut list = timers::load();
            let id = list.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            let mut timer = Timer::new(id, length, now);
            timer.name = name;
            let said = line(&timer, now);
            list.insert(0, timer);
            timers::used(length);
            timers::save(&list);
            Ok(said)
        }
        ["stopwatch", rest @ ..] => {
            let what = match rest {
                [] => "",
                [what] => what,
                _ => return Err(String::from("only one at a time: stopwatch start|stop|lap|reset")),
            };
            let mut w = watch::load();
            let was = w.clone();
            let said = press(&mut w, what, now)?;
            if w != was {
                watch::save(&w);
            }
            Ok(said)
        }
        ["alarm", rest @ ..] => {
            let zoned = time::now().to_zoned(time::here());
            let minute = i16::from(zoned.hour()) * 60 + i16::from(zoned.minute());
            let (name, at) = alarms::read_typed(&rest.join(" "), minute).ok_or("no time in that, try: alarm 7:30 wake up")?;
            let mut list = alarms::load();
            if list.len() >= crate::alarm::MOST {
                return Err(String::from("there are too many alarms already"));
            }
            let id = list.iter().map(|a| a.id).max().unwrap_or(0) + 1;
            let alarm = Alarm::new(id, name, at, now);
            let day = alarm.weekday(now, &time::here());
            let said = format!("{}  {}  {day}", alarm.clock(), alarm.named());
            list.push(alarm);
            alarms::save(&list);
            Ok(said)
        }
        ["stop"] => ring::press(false).ok_or(String::from("nothing rings")),
        ["snooze"] => ring::press(true).ok_or(String::from("nothing rings")),
        ["help" | "--help"] => Ok(String::from(HELP)),
        _ => Err(format!("there is no such command\n\n{HELP}")),
    }
}

fn unit(word: &str) -> Option<i64> {
    Some(match &word.to_lowercase()[..] {
        "h" | "hr" | "hour" | "hours" => 3600,
        "m" | "min" | "mins" | "minute" | "minutes" => 60,
        "s" | "sec" | "secs" | "second" | "seconds" => 1,
        _ => return None,
    })
}

/// The seconds of "10m", "1h30m", "90s", "1:30", "1:00:00" or "10", which is in minutes.
fn seconds(text: &str) -> Option<i64> {
    if text.contains(':') {
        let parts: Vec<&str> = text.split(':').collect();
        // Of all but the first there are less than 60, in two digits.
        let fine = |(n, p): (usize, &&str)| {
            (1..=2).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()) && (n == 0 || p.len() == 2 && **p < *"60")
        };
        return (parts.len() <= 3 && parts.iter().enumerate().all(fine))
            .then(|| parts.iter().fold(0, |sum, p| sum * 60 + p.parse::<i64>().unwrap_or(0)));
    }
    if text.bytes().all(|b| b.is_ascii_digit()) {
        return text.parse::<i64>().ok()?.checked_mul(60);
    }
    let (mut sum, mut rest) = (0_i64, text);
    while !rest.is_empty() {
        let digits = rest.find(|c: char| !c.is_ascii_digit())?;
        let (count, after) = rest.split_at(digits);
        let letters = after.find(|c: char| c.is_ascii_digit()).unwrap_or(after.len());
        let (word, next) = after.split_at(letters);
        sum = sum.checked_add(count.parse::<i64>().ok()?.checked_mul(unit(word)?)?)?;
        rest = next;
    }
    Some(sum)
}

/// How long and what for: "10m tea", "1 h 30 min laundry". Without a time that a timer can have there is
/// none.
fn typed(words: &[&str]) -> Option<(i64, String)> {
    let number = |w: &&str| w.bytes().all(|b| b.is_ascii_digit());
    let (mut sum, mut n) = (0_i64, 0);
    while let Some(word) = words.get(n) {
        let (part, next) = match words.get(n + 1) {
            Some(u) if number(word) && unit(u).is_some() => (seconds(&format!("{word}{u}")), n + 2),
            // After "10m", a number alone belongs to the name.
            _ if n > 0 && number(word) => (None, n),
            _ => (seconds(word), n + 1),
        };
        let Some(part) = part else { break };
        (sum, n) = (sum.checked_add(part)?, next);
    }
    let name: String = words[n..].join(" ").chars().take(NAME).collect();
    (1..=MOST).contains(&sum).then_some((sum, name))
}

fn line(t: &Timer, now: i64) -> String {
    let state = match t.state {
        State::Ready => "ready",
        State::Runs(at) if at <= now => "over",
        State::Runs(_) => "runs",
        State::Waits(_) => "paused",
        State::Over(_) => "over",
    };
    format!("{}  {}  {}  {state}", t.id, clock(t.shown(now)), t.named())
}

fn told(list: &[Timer], now: i64) -> String {
    if list.is_empty() {
        return String::from("no timers");
    }
    list.iter().map(|t| line(t, now)).collect::<Vec<_>>().join("\n")
}

/// Pauses a timer, has it go on, gives it a minute or stops it: the one with this number, or of those that
/// this can be done to the one with the least left.
fn change(list: &mut [Timer], what: &str, id: Option<u64>, now: i64) -> Result<String, String> {
    let rings = |t: &Timer| matches!(t.state, State::Over(_)) || t.is_due(now);
    let can = |t: &Timer| match what {
        "pause" | "add" => t.runs() && !rings(t),
        "resume" => matches!(t.state, State::Waits(_)),
        _ => t.state != State::Ready,
    };
    let found = match id {
        Some(id) => list.iter_mut().find(|t| t.id == id).ok_or(format!("there is no timer {id}"))?,
        None => (list.iter_mut().filter(|t| can(t)).min_by_key(|t| t.left(now))).ok_or(format!("no timer to {what}"))?,
    };
    if !can(found) {
        return Err(format!("timer {} can't {what}: {}", found.id, line(found, now)));
    }
    match what {
        "pause" | "resume" => found.press(now),
        "add" => found.press_other(now),
        _ => {
            found.ring_if_due(now);
            if found.runs() {
                found.press(now);
            }
            // From paused with Reset, and from over with Stop.
            if matches!(found.state, State::Waits(_)) {
                found.press_other(now);
            } else {
                found.press(now);
            }
        }
    }
    Ok(line(found, now))
}

fn press(w: &mut Watch, what: &str, now: i64) -> Result<String, String> {
    match what {
        "" => {}
        "start" if !w.running() => w.toggle(now),
        "stop" if w.running() => w.toggle(now),
        "start" | "stop" => {}
        "lap" if w.running() => {
            w.lap(now);
            return Ok(format!("lap {}  {}", w.laps.len(), watch::full(w.laps[w.laps.len() - 1])));
        }
        "lap" => return Err(String::from("the stopwatch doesn't run")),
        "reset" => *w = Watch::default(),
        _ => return Err(format!("the stopwatch can't {what}, only start, stop, lap and reset")),
    }
    let state = if w.running() { "runs" } else { "stopped" };
    Ok(format!("{}  {state}", watch::full(w.total(now))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<(i64, String)> {
        typed(&text.split_whitespace().collect::<Vec<_>>())
    }

    #[test]
    fn understands_how_long() {
        for (text, long, name) in [
            ("10m tea", 600, "tea"),
            ("10 tea", 600, "tea"),
            ("1h30m", 5400, ""),
            ("1 h 30 min big laundry", 5400, "big laundry"),
            ("90s", 90, ""),
            ("1:30 eggs", 90, "eggs"),
            ("1:00:00", 3600, ""),
            ("10m 4 eggs", 600, "4 eggs"),
            ("24h", 86_400, ""),
        ] {
            assert_eq!(read(text), Some((long, name.into())), "{text}");
        }
        for text in ["", "tea", "0", "25h", "10x", "1:75", "1:5", "-5m", "99999999999999999999h", "tea 10m", "é5m"] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn changes_the_timer_that_is_meant() {
        let mut list = vec![Timer::new(1, 600, 0), Timer::new(2, 60, 0)];
        // Without a number it is the one that ends first.
        change(&mut list, "pause", None, 0).unwrap();
        assert_eq!(list[1].state, State::Waits(60_000));
        change(&mut list, "add", None, 0).unwrap();
        assert_eq!(list[0].state, State::Runs(660_000));
        assert!(change(&mut list, "add", Some(2), 0).is_err());
        change(&mut list, "resume", None, 0).unwrap();
        change(&mut list, "stop", Some(1), 0).unwrap();
        assert_eq!(list[0].state, State::Ready);
        // One that is over and rings.
        change(&mut list, "stop", None, 70_000).unwrap();
        assert_eq!(list[1].state, State::Ready);
        assert!(change(&mut list, "stop", None, 70_000).is_err());
        assert!(change(&mut list, "pause", Some(9), 0).is_err());
    }

    #[test]
    fn the_stopwatch_does_what_it_is_told() {
        let mut w = Watch::default();
        assert!(press(&mut w, "lap", 0).is_err());
        press(&mut w, "start", 1000).unwrap();
        press(&mut w, "start", 2000).unwrap();
        assert_eq!(press(&mut w, "lap", 4000).unwrap(), "lap 1  00:03.00");
        press(&mut w, "stop", 5000).unwrap();
        assert_eq!((w.total(9000), w.running()), (4000, false));
        press(&mut w, "reset", 9000).unwrap();
        assert!(w.is_new());
        assert!(press(&mut w, "dance", 0).is_err());
    }
}
