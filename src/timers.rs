//! The timers and what they count, kept in `~/.local/state/shojiwm-clock/timers.json`. One that runs
//! only knows when it ends, so it goes on while the window is closed and while the computer sleeps, and
//! others can show it too:
//!
//! `[{ "id": 3, "name": "Tea", "colour": "system", "length": 240, "turn": 300, "ends": 1798369013000 }]`
//!
//! `length` is what it was set to and `turn` what its dial shows all the way round, in seconds. One that
//! runs has `ends`, one that waits `left` in milliseconds, and one that is over `over`, which is when,
//! in milliseconds since 1970 like `ends`. One that is ready has none of them.

use serde_json::{Value, json};

/// What a timer can be set to at most.
pub const MOST: i64 = 86_400;

/// Of a dial: the seconds of a whole turn, of a click, and from one number to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub turn: i64,
    pub click: i64,
    pub number: i64,
}

const fn scale(turn: i64, click: i64, number: i64) -> Scale {
    Scale { turn, click, number }
}

pub const SCALES: [Scale; 9] = [
    scale(60, 1, 10),
    scale(300, 5, 60),
    scale(900, 15, 180),
    scale(1800, 30, 300),
    scale(3600, 60, 300),
    scale(7200, 120, 1200),
    scale(10_800, 300, 3600),
    scale(43_200, 900, 3600),
    scale(MOST, 1800, 7200),
];

impl Scale {
    /// The first one that this many seconds fit on.
    pub fn of(seconds: i64) -> Self {
        let fits = SCALES.into_iter().find(|s| s.turn >= seconds);
        fits.unwrap_or(SCALES[SCALES.len() - 1])
    }

    /// What is written at so many seconds.
    pub fn word(&self, at: i64) -> String {
        match self.turn {
            60 => at.to_string(),
            ..=7200 => (at / 60).to_string(),
            _ if at == 0 => String::from("0"),
            _ => format!("{}h", at / 3600),
        }
    }
}

/// The colours there are to pick from, in the light theme and in the dark one. The first is the one of
/// the system, which has no values here.
pub const COLOURS: [(&str, u32, u32); 8] = [
    ("System", 0, 0),
    ("Red", 0xd70015, 0xff4245),
    ("Orange", 0xb84300, 0xff9230),
    ("Yellow", 0x856200, 0xffd600),
    ("Green", 0x0b7337, 0x30d158),
    ("Teal", 0x0f766e, 0x00d2e0),
    ("Blue", 0x0064d2, 0x0091ff),
    ("Pink", 0xd30f45, 0xff375f),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Ready,
    /// Until this moment.
    Runs(i64),
    /// With so many milliseconds left.
    Waits(i64),
    /// Since this moment.
    Over(i64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Timer {
    pub id: u64,
    /// Empty for one that is named by its time.
    pub name: String,
    /// Which one of `COLOURS`.
    pub colour: usize,
    /// In seconds.
    pub length: i64,
    pub turn: i64,
    pub state: State,
}

/// Milliseconds since 1970.
pub fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

/// So many seconds as "1 h 12 min".
pub fn says(seconds: i64) -> String {
    let parts = [
        (seconds / 3600, "h"),
        (seconds / 60 % 60, "min"),
        (seconds % 60, "s"),
    ];
    let words: Vec<String> = (parts.iter())
        .filter(|(n, _)| *n > 0)
        .map(|(n, unit)| format!("{n} {unit}"))
        .collect();
    if words.is_empty() { String::from("0 s") } else { words.join(" ") }
}

/// So many seconds as "1:12:00".
pub fn clock(seconds: i64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

impl Timer {
    /// One that starts now.
    pub fn new(id: u64, length: i64, now: i64) -> Self {
        Self {
            id,
            name: String::new(),
            colour: 0,
            length,
            turn: Scale::of(length).turn,
            state: State::Runs(now + length * 1000),
        }
    }

    pub fn named(&self) -> String {
        if self.name.is_empty() {
            says(self.length)
        } else {
            self.name.clone()
        }
    }

    pub fn scale(&self) -> Scale {
        Scale::of(self.turn)
    }

    pub fn runs(&self) -> bool {
        matches!(self.state, State::Runs(_))
    }

    /// In milliseconds.
    pub fn left(&self, now: i64) -> i64 {
        match self.state {
            State::Ready => self.length * 1000,
            State::Runs(ends) => (ends - now).max(0),
            State::Waits(left) => left,
            State::Over(_) => 0,
        }
    }

    /// The seconds that it shows. They get to zero when it is over, and not a second before.
    pub fn shown(&self, now: i64) -> i64 {
        (self.left(now) + 999) / 1000
    }

    /// Whether it ran out and still has to be told.
    pub fn is_due(&self, now: i64) -> bool {
        matches!(self.state, State::Runs(ends) if ends <= now)
    }

    pub fn ring(&mut self) {
        if let State::Runs(ends) = self.state {
            self.state = State::Over(ends);
            self.turn = Scale::of(self.length).turn;
        }
    }

    pub fn ring_if_due(&mut self, now: i64) {
        if self.is_due(now) {
            self.ring();
        }
    }

    /// How long until what it shows changes, or until it is over where that doesn't matter.
    pub fn next(&self, now: i64, seen: bool) -> Option<i64> {
        if !self.runs() {
            return None;
        }
        let left = self.left(now);
        Some(if seen { left - (self.shown(now) - 1).max(0) * 1000 } else { left })
    }

    /// Start, Pause, Resume and Stop.
    pub fn press(&mut self, now: i64) {
        self.state = match self.state {
            State::Ready | State::Waits(_) => State::Runs(now + self.left(now)),
            State::Runs(_) => State::Waits(self.left(now)),
            State::Over(_) => State::Ready,
        };
    }

    /// A minute more while it runs, Reset while it waits, and Repeat when it is over.
    pub fn press_other(&mut self, now: i64) {
        match self.state {
            State::Ready => {}
            State::Runs(ends) => {
                self.state = State::Runs((ends + 60_000).min(now + MOST * 1000));
                self.grow(now);
                self.turn = self.turn.max(Scale::of(self.length).turn);
            }
            State::Waits(_) => {
                self.state = State::Ready;
                self.turn = Scale::of(self.length).turn;
            }
            State::Over(_) => self.state = State::Runs(now + self.length * 1000),
        }
    }

    /// What is left is never more than what it was set to.
    fn grow(&mut self, now: i64) {
        self.length = self.length.max(self.shown(now));
    }

    /// Turns the dial by so many clicks, no further than once round and never to zero. Whether it
    /// moved.
    pub fn twist(&mut self, clicks: i64, now: i64) -> bool {
        let Scale { turn, click, .. } = self.scale();
        let (was, least) = (self.left(now), click * 1000);
        let left = (was + clicks * least).clamp(least, turn * 1000);
        if left == was {
            return false;
        }
        match self.state {
            State::Ready => self.length = left / 1000,
            State::Runs(_) => {
                self.state = State::Runs(now + left);
                self.grow(now);
            }
            State::Waits(_) | State::Over(_) => {
                self.state = State::Waits(left);
                self.grow(now);
            }
        }
        true
    }

    /// Lets go of the dial, which gets the scale that fits. Turned all the way, that is the next one,
    /// so that there is more to turn it to.
    pub fn let_go(&mut self, now: i64) {
        let full = self.shown(now) >= self.turn && self.turn < MOST;
        self.turn = Scale::of(if full { self.turn + 1 } else { self.length }).turn;
    }

    fn read(v: &Value) -> Option<Self> {
        let int = |key: &str| v.get(key).and_then(Value::as_i64);
        let length = int("length")?.clamp(1, MOST);
        let colour = v.get("colour").and_then(Value::as_str).unwrap_or_default();
        let state = match (int("ends"), int("left"), int("over")) {
            (Some(ends), ..) => State::Runs(ends),
            (_, Some(left), _) => State::Waits(left.clamp(1, length * 1000)),
            (.., Some(at)) => State::Over(at),
            _ => State::Ready,
        };
        Some(Self {
            id: v.get("id")?.as_u64()?,
            name: v.get("name").and_then(Value::as_str).unwrap_or_default().to_string(),
            colour: (COLOURS.iter())
                .position(|(name, ..)| name.eq_ignore_ascii_case(colour))
                .unwrap_or(0),
            length,
            turn: Scale::of(int("turn").unwrap_or(length).max(length)).turn,
            state,
        })
    }

    fn write(&self) -> Value {
        let mut v = json!({
            "id": self.id,
            "name": self.name,
            "colour": COLOURS[self.colour].0.to_lowercase(),
            "length": self.length,
            "turn": self.turn,
        });
        match self.state {
            State::Ready => {}
            State::Runs(ends) => v["ends"] = json!(ends),
            State::Waits(left) => v["left"] = json!(left),
            State::Over(at) => v["over"] = json!(at),
        }
        v
    }
}

pub const FILE: &str = "timers.json";

fn parse(text: &str) -> Option<Vec<Timer>> {
    let list: Value = serde_json::from_str(text).ok()?;
    let mut all: Vec<Timer> = Vec::new();
    for t in list.as_array()?.iter().filter_map(Timer::read) {
        if !all.iter().any(|o| o.id == t.id) {
            all.push(t);
        }
    }
    Some(all)
}

fn write(list: &[Timer]) -> String {
    format!("{:#}", Value::from(list.iter().map(Timer::write).collect::<Vec<_>>()))
}

pub fn load() -> Vec<Timer> {
    crate::store::read(FILE).and_then(|t| parse(&t)).unwrap_or_default()
}

pub fn save(list: &[Timer]) {
    crate::store::keep(FILE, &write(list));
}

const PRESETS: &str = "presets.json";
/// Until there are enough that were used.
const FIRST: [i64; 4] = [60, 300, 600, 1500];

/// How often each length was started, as `{ "300": 4 }`. Those that were never are left out.
fn uses(text: &str) -> Vec<(i64, u64)> {
    let all: Value = serde_json::from_str(text).unwrap_or_default();
    let all = all.as_object().into_iter().flatten();
    all.filter_map(|(length, n)| Some((length.parse().ok()?, n.as_u64()?)))
        .filter(|(length, n)| (1..=MOST).contains(length) && *n > 0)
        .collect()
}

/// The four lengths that were started most, the shortest first.
fn favourites(mut uses: Vec<(i64, u64)>) -> [i64; 4] {
    uses.sort_by_key(|(length, n)| (std::cmp::Reverse(*n), *length));
    let mut all: Vec<i64> = uses.into_iter().map(|(length, _)| length).collect();
    all.extend(FIRST.iter().filter(|l| !all.contains(l)).collect::<Vec<_>>());
    let mut four = [all[0], all[1], all[2], all[3]];
    four.sort_unstable();
    four
}

pub fn presets() -> [i64; 4] {
    favourites(uses(&crate::store::read(PRESETS).unwrap_or_default()))
}

/// Counts one that was started.
// shortcut: old habits count as much as new ones, let counts fade if the chips ever feel out of date
pub fn used(length: i64) {
    let mut all = uses(&crate::store::read(PRESETS).unwrap_or_default());
    match all.iter_mut().find(|(l, _)| *l == length) {
        Some((_, n)) => *n += 1,
        None => all.push((length, 1)),
    }
    let all: serde_json::Map<_, _> = all.into_iter().map(|(l, n)| (l.to_string(), json!(n))).collect();
    crate::store::keep(PRESETS, &format!("{:#}", Value::from(all)));
}

/// So many seconds, as short as it fits on a chip.
pub fn brief(seconds: i64) -> String {
    match (seconds / 3600, seconds / 60 % 60, seconds % 60) {
        (_, 0, 0) | (0, _, 0) | (0, 0, _) => says(seconds),
        _ => clock(seconds),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_times_used_most_come_up() {
        assert_eq!(favourites(uses("")), FIRST);
        assert_eq!(favourites(uses(r#"{"420": 1}"#)), [60, 300, 420, 600]);
        let many = r#"{"90": 5, "240": 9, "5400": 2, "60": 1, "420": 3, "x": 7, "0": 9, "30": 0}"#;
        assert_eq!(favourites(uses(many)), [90, 240, 420, 5400]);
        assert_eq!(uses("[1]"), []);
        assert_eq!([45, 300, 7200, 5400, 90].map(brief), ["45 s", "5 min", "2 h", "1:30:00", "1:30"]);
    }

    #[test]
    fn counts_down_to_zero_and_not_before() {
        let mut t = Timer::new(1, 60, 1000);
        assert_eq!((t.shown(1000), t.shown(1001), t.shown(2000)), (60, 60, 59));
        assert_eq!((t.shown(60_999), t.is_due(60_999)), (1, false));
        assert_eq!((t.shown(61_000), t.is_due(61_000)), (0, true));
        // It is told when what it shows changes, and never too early.
        for now in [1000, 1001, 1500, 1999, 2000, 60_500] {
            let next = t.next(now, true).unwrap();
            assert!((1..=1000).contains(&next), "{now} {next}");
            assert_ne!(t.shown(now), t.shown(now + next));
            assert_eq!(t.shown(now), t.shown(now + next - 1));
        }
        assert_eq!(t.next(1000, false), Some(60_000));
        t.ring();
        // Found late, it is still over since it was.
        assert_eq!(t.state, State::Over(61_000));
        assert_eq!(t.next(70_000, true), None);
    }

    #[test]
    fn pauses_goes_on_and_starts_again() {
        let mut t = Timer::new(1, 600, 0);
        t.press(228_400);
        assert_eq!(t.state, State::Waits(371_600));
        t.press(900_000);
        assert_eq!(t.state, State::Runs(1_271_600));
        t.press(900_000);
        t.press_other(0);
        assert_eq!((t.state, t.shown(0)), (State::Ready, 600));
        t.press(0);
        t.ring();
        t.press_other(700_000);
        assert_eq!(t.state, State::Runs(1_300_000));
        t.ring();
        t.press(0);
        assert_eq!(t.state, State::Ready);
    }

    #[test]
    fn a_minute_more_may_need_a_bigger_dial() {
        let mut t = Timer::new(1, 300, 0);
        assert_eq!(t.turn, 300);
        t.press_other(0);
        assert_eq!((t.length, t.turn, t.shown(0)), (360, 900, 360));
        // It isn't set to more where some time went by.
        t.press_other(200_000);
        assert_eq!((t.length, t.shown(200_000)), (360, 220));
        let mut t = Timer::new(1, MOST, 0);
        t.press_other(0);
        assert_eq!((t.length, t.shown(0)), (MOST, MOST));
    }

    #[test]
    fn a_dial_turns_by_clicks_between_its_ends() {
        let mut t = Timer::new(1, 600, 0);
        assert_eq!(t.scale(), SCALES[2]);
        assert!(t.twist(-4, 0));
        assert_eq!((t.shown(0), t.length), (540, 600));
        assert!(t.twist(100, 0));
        assert_eq!((t.shown(0), t.length), (900, 900));
        assert!(!t.twist(1, 0));
        // Let go there, it has more room.
        t.let_go(0);
        assert_eq!(t.turn, 1800);
        assert!(t.twist(-1000, 0));
        assert_eq!(t.shown(0), 30);
        // One that is ready is set by it, and one that is over waits to go on.
        let mut t = Timer { state: State::Ready, ..Timer::new(1, 600, 0) };
        t.twist(-32, 0);
        t.let_go(0);
        assert_eq!((t.length, t.turn, t.state), (120, 300, State::Ready));
        t.state = State::Over(0);
        t.twist(2, 0);
        assert_eq!(t.state, State::Waits(10_000));
    }

    #[test]
    fn numbers_and_clicks_fit_their_dials() {
        for s in SCALES {
            assert_eq!((s.turn % s.number, s.number % s.click, s.turn % s.click), (0, 0, 0));
            assert!((3..=12).contains(&(s.turn / s.number)));
        }
        assert_eq!(SCALES[6].word(3600), "1h");
        assert_eq!(SCALES[2].word(180), "3");
    }

    #[test]
    fn says_times_as_words_and_as_a_clock() {
        assert_eq!(says(4320), "1 h 12 min");
        assert_eq!(says(90), "1 min 30 s");
        assert_eq!((clock(4320), clock(372), clock(9)), ("1:12:00".into(), "6:12".into(), "0:09".into()));
    }

    #[test]
    fn is_kept_as_it_was() {
        let states = [State::Ready, State::Runs(5), State::Waits(700), State::Over(9)];
        let list: Vec<Timer> = (states.into_iter().enumerate())
            .map(|(n, state)| Timer {
                name: if n == 1 { "Tea \"green\"".into() } else { String::new() },
                colour: n * 2,
                state,
                ..Timer::new(n as u64, 240, 0)
            })
            .collect();
        assert_eq!(parse(&write(&list)), Some(list));
        assert_eq!(parse("{"), None);
        assert_eq!(parse(r#"[{"id":1},{"id":2,"length":60},{"id":2,"length":9}]"#).unwrap().len(), 1);
    }
}
