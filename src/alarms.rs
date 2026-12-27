//! The alarms and when each of them rings, kept in `~/.local/state/shojiwm-clock/alarms.json`. The
//! window shows and changes them, and the helper (`--ringer`) waits for them, so both only go by what
//! is in there:
//!
//! `[{ "id": 3, "name": "Tea", "time": "14:40", "days": ["mon", "thu"], "on": true, "sound": "drip",`
//! `"snooze": true, "nap": 9, "since": 1798369013000 }]`
//!
//! `days` is empty for one that rings once. `sound` is one of `SOUNDS` or the path of a file. `nap` is
//! how long it snoozes, in minutes. It rings at the first of its times after `since`, which is when it
//! was last set or answered, so one that came while the computer slept is still due. One that snoozes
//! has `again`, which is when it rings again, and one that rang once and is done has `rang`. Moments
//! are in milliseconds since 1970.

use jiff::civil::{Date, Time};
use jiff::{Timestamp, ToSpan, tz::TimeZone};
use serde_json::{Value, json};

/// The sounds that come with the clock.
pub const SOUNDS: [&str; 6] = ["Drip", "Glass", "Bell", "Tide", "Chime", "Pulse"];
pub const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
/// The minutes of a day.
pub const DAY: i16 = 1440;
/// One that is found this much too late, in milliseconds, was missed, and is only shown.
pub const LATE: i64 = 60_000;
/// How long the names of alarms can get.
pub const NAME: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub enum Sound {
    /// Which one of `SOUNDS`.
    Made(usize),
    File(String),
}

impl Sound {
    pub fn name(&self) -> String {
        match self {
            Sound::Made(n) => SOUNDS[*n].to_string(),
            Sound::File(path) => path.rsplit('/').next().unwrap_or(path).to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alarm {
    pub id: u64,
    pub name: String,
    /// In minutes after midnight.
    pub time: i16,
    /// The days it rings on, from Monday. None of them is once.
    pub days: [bool; 7],
    pub on: bool,
    pub sound: Sound,
    pub snooze: bool,
    /// In minutes.
    pub nap: i64,
    pub since: i64,
    pub again: Option<i64>,
    pub rang: Option<i64>,
}

/// The date of a moment.
fn date(at: i64, zone: &TimeZone) -> Date {
    let at = Timestamp::from_millisecond(at).unwrap_or_default();
    at.to_zoned(zone.clone()).date()
}

impl Alarm {
    /// One that rings once, the next time it is that late.
    pub fn new(id: u64, name: String, time: i16, now: i64) -> Self {
        Self {
            id,
            name,
            time: time.rem_euclid(DAY),
            days: [false; 7],
            on: true,
            sound: Sound::Made(0),
            snooze: true,
            nap: 9,
            since: now,
            again: None,
            rang: None,
        }
    }

    pub fn once(&self) -> bool {
        self.days == [false; 7]
    }

    pub fn clock(&self) -> String {
        clock(self.time)
    }

    pub fn named(&self) -> String {
        if self.name.is_empty() { String::from("Alarm") } else { self.name.clone() }
    }

    /// The first of its times after a moment, whether it is on or not. In the hour that is skipped in
    /// spring it is an hour later, and in the one that comes twice in autumn it is the first.
    fn after(&self, moment: i64, zone: &TimeZone) -> i64 {
        let time = Time::constant((self.time / 60) as i8, (self.time % 60) as i8, 0, 0);
        let mut day = date(moment, zone);
        loop {
            let weekday = day.weekday().to_monday_zero_offset() as usize;
            if (self.once() || self.days[weekday])
                && let Ok(at) = day.to_datetime(time).to_zoned(zone.clone())
                && at.timestamp().as_millisecond() > moment
            {
                return at.timestamp().as_millisecond();
            }
            match day.checked_add(1.day()) {
                Ok(next) => day = next,
                Err(_) => return i64::MAX,
            }
        }
    }

    /// When it rings next, or since when it should.
    pub fn next(&self, zone: &TimeZone) -> Option<i64> {
        self.on
            .then(|| self.again.unwrap_or_else(|| self.after(self.since, zone)))
    }

    /// When it would ring next, for the order of the list and what it says, also where it is off.
    pub fn would(&self, now: i64, zone: &TimeZone) -> i64 {
        match self.again {
            Some(at) if self.on => at,
            _ => self.after(now, zone),
        }
    }

    /// The last time it should have rung, if it is due.
    pub fn due(&self, now: i64, zone: &TimeZone) -> Option<i64> {
        let mut at = self.next(zone).filter(|at| *at <= now)?;
        if self.once() || self.again.is_some() {
            return Some(at);
        }
        loop {
            let next = self.after(at, zone);
            if next > now {
                return Some(at);
            }
            at = next;
        }
    }

    /// Turns it on or off.
    pub fn turn(&mut self, on: bool, now: i64) {
        (self.on, self.since) = (on, now);
        (self.again, self.rang) = (None, None);
    }

    pub fn set_time(&mut self, time: i16, now: i64) {
        self.time = time.rem_euclid(DAY);
        self.turn(true, now);
    }

    /// Other days leave it on or off as it was.
    pub fn toggle_day(&mut self, day: usize, now: i64) {
        self.days[day] = !self.days[day];
        self.turn(self.on, now);
    }

    /// Longer or shorter: by a minute up to 10, then by 5, up to an hour.
    pub fn stretch_nap(&mut self, longer: bool) {
        self.nap = match (self.nap, longer) {
            (n, true) if n < 10 => n + 1,
            (n, true) => (n + 5).min(60),
            (n, false) if n > 10 => n - 5,
            (n, false) => (n - 1).max(1),
        };
    }

    /// It rang and was stopped. One that rings once is done.
    pub fn stop(&mut self, now: i64) {
        self.turn(!self.once(), now);
        if self.once() {
            self.rang = Some(now);
        }
    }

    pub fn snooze(&mut self, now: i64) {
        self.since = now;
        self.again = Some(now + self.nap * 60_000);
    }

    /// Whether it rang on another day than today and can go.
    pub fn is_old(&self, now: i64, zone: &TimeZone) -> bool {
        !self.on && self.rang.is_some_and(|at| date(at, zone) < date(now, zone))
    }

    /// The days in words.
    pub fn repeats(&self) -> String {
        let [week, end] = [&self.days[..5], &self.days[5..]].map(|d| {
            let all = d.iter().all(|d| *d);
            (all, !all && d.iter().all(|d| !d))
        });
        let picked: Vec<&str> = (0..7).filter(|d| self.days[*d]).map(|d| DAYS[d]).collect();
        match (week, end, &picked[..]) {
            (_, _, []) => String::from("Once"),
            ((true, _), (true, _), _) => String::from("Every day"),
            ((true, _), (_, true), _) => String::from("Weekdays"),
            ((_, true), (true, _), _) => String::from("Weekends"),
            (_, _, [one]) => format!("Every {one}"),
            _ => picked.iter().map(|d| &d[..3]).collect::<Vec<_>>().join(", "),
        }
    }

    /// When it rings, in words: "in 2 h 5 min", "tomorrow", "on Tuesday".
    pub fn says(&self, now: i64, zone: &TimeZone) -> String {
        if !self.on {
            return String::from(if self.rang.is_some() { "Rang today" } else { "Off" });
        }
        let at = self.would(now, zone);
        // A minute that has begun counts.
        let minutes = (at - now + 59_999) / 60_000;
        if self.again.is_some() {
            return format!("snoozed, {minutes} min left");
        }
        match (minutes / 60, minutes % 60) {
            (0, m) => format!("in {m} min"),
            (h @ ..24, 0) => format!("in {h} h"),
            (h @ ..24, m) => format!("in {h} h {m} min"),
            (24, 0) => String::from("in 24 h"),
            _ => match self.days_away(now, zone) {
                1 => String::from("tomorrow"),
                _ => format!("on {}", self.weekday(now, zone)),
            },
        }
    }

    /// How many days after today it rings next.
    pub fn days_away(&self, now: i64, zone: &TimeZone) -> i32 {
        (date(self.would(now, zone), zone) - date(now, zone)).get_days()
    }

    /// The day it rings next.
    pub fn weekday(&self, now: i64, zone: &TimeZone) -> &'static str {
        DAYS[date(self.would(now, zone), zone).weekday().to_monday_zero_offset() as usize]
    }

    /// Whether it rings within a day.
    pub fn is_near(&self, now: i64, zone: &TimeZone) -> bool {
        self.would(now, zone) - now <= i64::from(DAY) * 60_000
    }

    fn read(v: &Value) -> Option<Self> {
        let text = |key: &str| v.get(key).and_then(Value::as_str);
        let flag = |key: &str, or: bool| v.get(key).and_then(Value::as_bool).unwrap_or(or);
        let int = |key: &str| v.get(key).and_then(Value::as_i64);
        let mut days = [false; 7];
        for d in v.get("days").and_then(Value::as_array).into_iter().flatten() {
            let d = d.as_str()?.to_lowercase();
            if let Some(n) = DAYS.iter().position(|day| day[..3].to_lowercase() == d) {
                days[n] = true;
            }
        }
        let sound = text("sound").unwrap_or_default();
        Some(Self {
            id: v.get("id")?.as_u64()?,
            name: text("name").unwrap_or_default().to_string(),
            time: read_clock(text("time")?)?,
            days,
            on: flag("on", true),
            sound: match SOUNDS.iter().position(|s| s.eq_ignore_ascii_case(sound)) {
                None if sound.contains('/') => Sound::File(sound.to_string()),
                n => Sound::Made(n.unwrap_or(0)),
            },
            snooze: flag("snooze", true),
            nap: int("nap").unwrap_or(9).clamp(1, 60),
            since: int("since")?,
            again: int("again"),
            rang: int("rang"),
        })
    }

    fn write(&self) -> Value {
        let days = (0..7).filter(|d| self.days[*d]);
        let mut v = json!({
            "id": self.id,
            "name": self.name,
            "time": self.clock(),
            "days": days.map(|d| DAYS[d][..3].to_lowercase()).collect::<Vec<_>>(),
            "on": self.on,
            "sound": match &self.sound {
                Sound::Made(n) => SOUNDS[*n].to_lowercase(),
                Sound::File(path) => path.clone(),
            },
            "snooze": self.snooze,
            "nap": self.nap,
            "since": self.since,
        });
        for (key, at) in [("again", self.again), ("rang", self.rang)] {
            if let Some(at) = at {
                v[key] = json!(at);
            }
        }
        v
    }
}

pub fn clock(time: i16) -> String {
    format!("{:02}:{:02}", time / 60, time % 60)
}

/// The minutes after midnight of "14:40", "14.40", "1440", "9" or "7:15pm".
pub fn read_clock(text: &str) -> Option<i16> {
    let text = text.trim().to_lowercase();
    let (digits, half) = match (text.strip_suffix("am"), text.strip_suffix("pm")) {
        (Some(t), _) => (t.trim_end(), Some(0)),
        (_, Some(t)) => (t.trim_end(), Some(12)),
        _ => (&text[..], None),
    };
    let split = digits.split_once([':', '.']);
    let joined = (digits.len() == 4 && digits.is_ascii()).then(|| digits.split_at(2));
    let (h, m) = split.or(joined).unwrap_or((digits, "00"));
    let number = |s: &str, long: std::ops::RangeInclusive<usize>| {
        (long.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<i16>().ok())?
    };
    let (h, m) = (number(h, 1..=2)?, number(m, 2..=2)?);
    let h = match half {
        Some(half) if (1..=12).contains(&h) => h % 12 + half,
        Some(_) => return None,
        None => h,
    };
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// What was typed, as a name and a time: "14:40 tea", "stretch at 9", "tea in 20 min". `now` is in
/// minutes after midnight. The name starts with a capital and can be empty.
pub fn read_typed(text: &str, now: i16) -> Option<(String, i16)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let is = |n: usize, w: &str| words.get(n).is_some_and(|x| x.eq_ignore_ascii_case(w));
    let half = |n: usize| is(n, "am") || is(n, "pm");
    // The words that are the time, and the time.
    let mut found: Option<(std::ops::Range<usize>, i16)> = None;
    for n in 0..words.len() {
        if !is(n, "in") {
            continue;
        }
        let Some(next) = words.get(n + 1) else { continue };
        let digits = next.len() - next.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let (count, unit) = next.split_at(digits);
        let (unit, end) = if unit.is_empty() {
            (words.get(n + 2).copied().unwrap_or_default(), n + 3)
        } else {
            (unit, n + 2)
        };
        let scale = match &unit.to_lowercase()[..] {
            "m" | "min" | "mins" | "minute" | "minutes" => 1,
            "h" | "hr" | "hour" | "hours" => 60,
            _ => continue,
        };
        if let Ok(count) = count.parse::<i16>()
            && (1..=i16::from(DAY) / scale).contains(&count)
        {
            found = Some((n..end, (now + count * scale) % DAY));
            break;
        }
    }
    let time = |n: usize| {
        let end = if half(n + 1) { n + 2 } else { n + 1 };
        let at = read_clock(&words[n..end].concat())?;
        let start = if n > 0 && is(n - 1, "at") { n - 1 } else { n };
        Some((start..end, at))
    };
    // "14:40" is a time wherever it is. A number alone only is one first, last or after "at".
    let sure = |n: &usize| words[*n].contains([':', '.']) || words[*n].len() > 2 || half(n + 1);
    let maybe = |n: &usize| *n == 0 || n + 1 == words.len() || is(n - 1, "at");
    let (range, at) = found
        .or_else(|| (0..words.len()).filter(sure).find_map(time))
        .or_else(|| (0..words.len()).filter(maybe).find_map(time))?;
    let rest: Vec<&str> = (words.iter().enumerate())
        .filter(|(n, _)| !range.contains(n))
        .map(|(_, w)| *w)
        .collect();
    let rest = rest.join(" ");
    let mut letters = rest.chars().take(NAME);
    let name = letters.next().into_iter().flat_map(char::to_uppercase).chain(letters);
    Some((name.collect(), at))
}

pub const FILE: &str = "alarms.json";

fn parse(text: &str) -> Option<Vec<Alarm>> {
    let list: Value = serde_json::from_str(text).ok()?;
    let mut all: Vec<Alarm> = Vec::new();
    for a in list.as_array()?.iter().filter_map(Alarm::read) {
        if !all.iter().any(|o| o.id == a.id) {
            all.push(a);
        }
    }
    Some(all)
}

fn write(list: &[Alarm]) -> String {
    format!("{:#}", Value::from(list.iter().map(Alarm::write).collect::<Vec<_>>()))
}

pub fn load() -> Vec<Alarm> {
    crate::store::read(FILE).and_then(|t| parse(&t)).unwrap_or_default()
}

pub fn save(list: &[Alarm]) {
    crate::store::keep(FILE, &write(list));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rome() -> TimeZone {
        TimeZone::get("Europe/Rome").unwrap()
    }
    /// A moment in Rome.
    fn at(s: &str) -> i64 {
        let t: jiff::civil::DateTime = s.parse().unwrap();
        t.to_zoned(rome()).unwrap().timestamp().as_millisecond()
    }
    fn alarm(time: &str, days: &[usize], since: &str) -> Alarm {
        let mut a = Alarm::new(1, "Tea".into(), read_clock(time).unwrap(), at(since));
        days.iter().for_each(|d| a.days[*d] = true);
        a
    }

    #[test]
    fn rings_at_the_next_of_its_times() {
        let z = rome();
        // 27 December 2026 is a Sunday.
        let next = |a: &Alarm| a.next(&z).unwrap();
        assert_eq!(next(&alarm("12:30", &[], "2026-12-27T11:40")), at("2026-12-27T12:30"));
        assert_eq!(next(&alarm("07:00", &[], "2026-12-27T11:40")), at("2026-12-28T07:00"));
        // At the very minute it is tomorrow's.
        assert_eq!(next(&alarm("11:40", &[], "2026-12-27T11:40")), at("2026-12-28T11:40"));
        assert_eq!(next(&alarm("21:00", &[1], "2026-12-27T11:40")), at("2026-12-29T21:00"));
        assert_eq!(next(&alarm("11:00", &[6], "2026-12-27T11:40")), at("2027-01-03T11:00"));
        assert_eq!(next(&alarm("00:00", &[0], "2026-12-27T23:59")), at("2026-12-28T00:00"));
        let mut off = alarm("12:30", &[], "2026-12-27T11:40");
        off.turn(false, at("2026-12-27T11:41"));
        assert_eq!(off.next(&z), None);
    }

    #[test]
    fn keeps_to_the_clock_when_summer_time_changes() {
        let z = rome();
        let every: Vec<usize> = (0..7).collect();
        let hours = |a: Alarm| (a.next(&z).unwrap() - a.since) as f64 / 3_600_000.0;
        assert_eq!(hours(alarm("07:00", &every, "2026-03-28T07:00")), 23.0);
        assert_eq!(hours(alarm("07:00", &every, "2026-10-24T07:00")), 25.0);
        // 02:30 doesn't exist on 29 March and is there twice on 25 October.
        let a = alarm("02:30", &every, "2026-03-29T00:00");
        assert_eq!(a.next(&z), Some(at("2026-03-29T03:30")));
        let mut a = alarm("02:30", &every, "2026-10-25T00:00");
        let first = a.next(&z).unwrap();
        assert_eq!(hours(a.clone()), 2.5);
        a.stop(first);
        assert_eq!(a.next(&z), Some(at("2026-10-26T02:30")));
    }

    #[test]
    fn follows_the_time_zone_it_is_in() {
        let a = alarm("20:00", &[], "2026-12-27T11:40");
        let london = TimeZone::get("Europe/London").unwrap();
        assert_eq!(a.next(&london).unwrap() - a.next(&rome()).unwrap(), 3_600_000);
    }

    #[test]
    fn is_still_due_after_a_sleep() {
        let z = rome();
        let every: Vec<usize> = (0..7).collect();
        let mut a = alarm("14:00", &every, "2026-12-24T09:00");
        assert_eq!(a.due(at("2026-12-24T13:59"), &z), None);
        assert_eq!(a.due(at("2026-12-24T14:00"), &z), Some(at("2026-12-24T14:00")));
        // Only the last one it missed is told.
        let now = at("2026-12-27T11:40");
        assert_eq!(a.due(now, &z), Some(at("2026-12-26T14:00")));
        a.stop(now);
        assert!(a.on);
        assert_eq!((a.due(now, &z), a.next(&z)), (None, Some(at("2026-12-27T14:00"))));
    }

    #[test]
    fn snoozes_and_is_done_after_ringing_once() {
        let z = rome();
        let mut a = alarm("14:00", &[], "2026-12-27T11:40");
        let now = at("2026-12-27T14:00");
        a.snooze(now + 5_000);
        assert_eq!(a.next(&z), Some(now + 5_000 + 9 * 60_000));
        assert_eq!(a.says(now + 5_000, &z), "snoozed, 9 min left");
        a.stop(now + 600_000);
        assert_eq!((a.next(&z), &a.says(now, &z)[..]), (None, "Rang today"));
        assert!(!a.is_old(at("2026-12-27T23:59"), &z));
        assert!(a.is_old(at("2026-12-28T00:00"), &z));
        // Used again it stays.
        a.turn(true, now + 700_000);
        assert!(!a.is_old(at("2026-12-28T00:00"), &z));
    }

    #[test]
    fn says_when_and_how_often() {
        let z = rome();
        let now = at("2026-12-27T11:40");
        let says = |time, days: &[usize]| alarm(time, days, "2026-12-27T11:40").says(now, &z);
        assert_eq!(says("12:30", &[]), "in 50 min");
        assert_eq!(says("13:45", &[]), "in 2 h 5 min");
        assert_eq!(says("13:40", &[]), "in 2 h");
        assert_eq!(says("11:40", &[]), "in 24 h");
        assert_eq!(says("16:00", &[0, 3]), "tomorrow");
        assert_eq!(says("21:00", &[1]), "on Tuesday");
        let a = alarm("12:30", &[], "2026-12-27T11:40");
        assert_eq!(a.says(now + 1000, &z), "in 50 min");
        assert_eq!(a.says(now + 49 * 60_000 + 59_000, &z), "in 1 min");
        let repeats = |days: &[usize]| alarm("12:30", days, "2026-12-27T11:40").repeats();
        assert_eq!(repeats(&[]), "Once");
        assert_eq!(repeats(&[0, 1, 2, 3, 4, 5, 6]), "Every day");
        assert_eq!(repeats(&[0, 1, 2, 3, 4]), "Weekdays");
        assert_eq!(repeats(&[5, 6]), "Weekends");
        assert_eq!(repeats(&[6]), "Every Sunday");
        assert_eq!(repeats(&[0, 1, 2, 3, 4, 6]), "Mon, Tue, Wed, Thu, Fri, Sun");
    }

    #[test]
    fn understands_what_is_typed() {
        let typed = |s| read_typed(s, 700).map(|(n, t)| (n, clock(t)));
        let is = |s, name: &str, time: &str| assert_eq!(typed(s), Some((name.into(), time.into())), "{s}");
        is("14:40 tea", "Tea", "14:40");
        is("stretch 9", "Stretch", "09:00");
        is("Call mum at 18.15", "Call mum", "18:15");
        is("buy 2 eggs 17:30", "Buy 2 eggs", "17:30");
        is("buy 2 eggs at 5pm", "Buy 2 eggs", "17:00");
        is("7:15 am run", "Run", "07:15");
        is("tea in 20 min", "Tea", "12:00");
        is("in 2h leave now", "Leave now", "13:40");
        is("in 13 hours", "", "00:40");
        is("dinner in rome 20:00", "Dinner in rome", "20:00");
        is("21", "", "21:00");
        for s in ["", "tea", "25:00 tea", "12:60", "13pm", "in 0 min", "buy 2 eggs"] {
            assert_eq!(typed(s), None, "{s}");
        }
    }

    #[test]
    fn naps_get_longer_in_bigger_steps() {
        let mut a = alarm("12:30", &[], "2026-12-27T11:40");
        let mut up = vec![a.nap];
        for _ in 0..13 {
            a.stretch_nap(true);
            up.push(a.nap);
        }
        assert_eq!(up, [9, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 60, 60]);
        (0..30).for_each(|_| a.stretch_nap(false));
        assert_eq!(a.nap, 1);
    }

    #[test]
    fn is_kept_as_it_was() {
        let mut list = vec![alarm("12:30", &[0, 6], "2026-12-27T11:40"), alarm("00:05", &[], "2026-12-27T11:40")];
        list[1].id = 2;
        list[1].sound = Sound::File("/home/me/my song.mp3".into());
        list[1].snooze(at("2026-12-27T11:41"));
        list.push(Alarm { id: 3, sound: Sound::Made(4), rang: Some(9), on: false, ..list[0].clone() });
        assert_eq!(parse(&write(&list)), Some(list));
        assert_eq!(parse("{"), None);
        assert_eq!(parse(r#"[{"id":1,"time":"9:00"},{"id":2,"time":"25:00","since":0},{"id":3,"time":"9:00","since":0}]"#).unwrap().len(), 1);
    }
}
