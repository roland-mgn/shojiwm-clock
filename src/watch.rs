//! What a stopwatch counts, kept in `~/.local/state/shojiwm-clock/stopwatch.json`. It only knows when
//! it was started, so it goes on while the window is closed and while the computer sleeps, and others
//! can show it too:
//!
//! `{ "since": 1798369013000, "before": 0, "laps": [58120] }`
//!
//! `since` is when it was started last, in milliseconds since 1970, or `null` while it stands still.
//! `before` is what it had counted until then and `laps` how long each lap took, in milliseconds.

use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watch {
    pub since: Option<i64>,
    pub before: i64,
    pub laps: Vec<i64>,
}

/// Milliseconds since 1970.
pub fn now() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

impl Watch {
    pub fn running(&self) -> bool {
        self.since.is_some()
    }

    /// Nothing was counted yet.
    pub fn is_new(&self) -> bool {
        *self == Self::default()
    }

    pub fn total(&self, now: i64) -> i64 {
        // The clock of the computer may have been set back.
        self.before + self.since.map_or(0, |s| (now - s).max(0))
    }

    /// How long the lap has taken that goes on.
    pub fn lap_time(&self, now: i64) -> i64 {
        (self.total(now) - self.laps.iter().sum::<i64>()).max(0)
    }

    pub fn toggle(&mut self, now: i64) {
        self.before = self.total(now);
        self.since = if self.running() { None } else { Some(now) };
    }

    pub fn lap(&mut self, now: i64) {
        self.laps.push(self.lap_time(now));
    }

    /// Whether this lap is the fastest, or the slowest. One alone is neither.
    pub fn mark(&self, n: usize) -> Option<bool> {
        let (took, min, max) = (
            *self.laps.get(n)?,
            *self.laps.iter().min()?,
            *self.laps.iter().max()?,
        );
        match () {
            _ if min == max => None,
            _ if took == min => Some(true),
            _ if took == max => Some(false),
            _ => None,
        }
    }

    fn read(text: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(text).ok()?;
        let laps = v.get("laps")?.as_array()?;
        Some(Self {
            since: v.get("since")?.as_i64(),
            before: v.get("before")?.as_i64()?.max(0),
            laps: laps.iter().filter_map(Value::as_i64).collect(),
        })
    }

    fn write(&self) -> String {
        json!({ "since": self.since, "before": self.before, "laps": self.laps }).to_string()
    }
}

/// "04:16", or "1:04:16" from an hour on.
pub fn clock(ms: i64) -> String {
    let s = ms / 1000;
    match s / 3600 {
        0 => format!("{:02}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", s / 60 % 60, s % 60),
    }
}

/// ".25"
pub fn hundredths(ms: i64) -> String {
    format!(".{:02}", ms / 10 % 100)
}

pub fn full(ms: i64) -> String {
    clock(ms) + &hundredths(ms)
}

pub const FILE: &str = "stopwatch.json";

pub fn load() -> Watch {
    crate::store::read(FILE)
        .and_then(|t| Watch::read(&t))
        .unwrap_or_default()
}

pub fn save(w: &Watch) {
    crate::store::keep(FILE, &w.write());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_on_from_where_it_stopped() {
        let mut w = Watch::default();
        w.toggle(1_000);
        assert_eq!(w.total(5_000), 4_000);
        w.toggle(5_000);
        assert_eq!((w.total(90_000), w.running()), (4_000, false));
        w.toggle(100_000);
        assert_eq!(w.total(101_500), 5_500);
        // The computer's clock was set back.
        assert_eq!(w.total(50_000), 4_000);
    }

    #[test]
    fn laps_add_up() {
        let mut w = Watch::default();
        w.toggle(0);
        w.lap(3_000);
        w.lap(5_000);
        w.lap(9_000);
        assert_eq!(w.laps, [3_000, 2_000, 4_000]);
        assert_eq!(w.lap_time(9_500), 500);
        assert_eq!(
            [w.mark(0), w.mark(1), w.mark(2)],
            [None, Some(true), Some(false)]
        );
        w.laps.truncate(1);
        assert_eq!(w.mark(0), None);
    }

    #[test]
    fn is_kept_as_it_was() {
        for since in [None, Some(1_798_369_013_000)] {
            let w = Watch {
                since,
                before: 4_000,
                laps: vec![1_000, 2_000],
            };
            assert_eq!(Watch::read(&w.write()), Some(w));
        }
        assert_eq!(Watch::read("{"), None);
        assert_eq!(Watch::read("[]"), None);
    }

    #[test]
    fn writes_times() {
        assert_eq!(full(0), "00:00.00");
        assert_eq!(full(256_250), "04:16.25");
        assert_eq!(full(3_600_000 + 61_009), "1:01:01.00");
        assert_eq!(full(36_000_000 * 11), "110:00:00.00");
    }
}
