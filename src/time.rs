//! What time it is somewhere, and where the sun is.

use jiff::{Timestamp, tz::TimeZone};
use std::sync::OnceLock;

/// The moment to show. `SHOJIWM_CLOCK_NOW` holds it still, for screenshots.
pub fn now() -> Timestamp {
    static FIXED: OnceLock<Option<Timestamp>> = OnceLock::new();
    FIXED
        .get_or_init(|| std::env::var("SHOJIWM_CLOCK_NOW").ok()?.parse().ok())
        .unwrap_or_else(Timestamp::now)
}

/// The time zone of this computer.
pub fn here() -> TimeZone {
    TimeZone::system()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub hour: i8,
    pub minute: i8,
    /// How far ahead of here it is.
    pub ahead: i32,
    /// Days after today here: -1, 0 or 1.
    pub day: i32,
}

pub fn read(at: Timestamp, zone: &TimeZone, here: &TimeZone) -> Reading {
    let there = at.to_zoned(zone.clone());
    let home = at.to_zoned(here.clone());
    let days = |z: &jiff::Zoned| (z.date() - jiff::civil::date(2000, 1, 1)).get_days();
    Reading {
        hour: there.hour(),
        minute: there.minute(),
        ahead: (there.offset().seconds() - home.offset().seconds()) / 60,
        day: days(&there) - days(&home),
    }
}

impl Reading {
    pub fn clock(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// How it differs from here, in words: "tomorrow, 9 h ahead".
    pub fn difference(&self) -> String {
        let day = self.day_word();
        if self.ahead == 0 {
            return format!("{day}same time");
        }
        let way = if self.ahead > 0 { "ahead" } else { "behind" };
        format!("{day}{} {way}", self.span())
    }

    /// The same where there is little room: "tomorrow, +9 h".
    pub fn short_difference(&self) -> String {
        let day = self.day_word();
        format!("{day}{}", self.hours())
    }

    /// Only the hours: "+9 h".
    pub fn hours(&self) -> String {
        match self.ahead {
            0 => "same time".to_string(),
            a if a > 0 => format!("+{}", self.span()),
            _ => format!("\u{2212}{}", self.span()),
        }
    }

    fn day_word(&self) -> &'static str {
        match self.day {
            d if d > 0 => "tomorrow, ",
            d if d < 0 => "yesterday, ",
            _ => "",
        }
    }

    fn span(&self) -> String {
        match (self.ahead.abs() / 60, self.ahead.abs() % 60) {
            (0, m) => format!("{m} min"),
            (h, 0) => format!("{h} h"),
            (h, m) => format!("{h} h {m} min"),
        }
    }
}

/// Days since noon on 1 January 2000.
fn days(at: Timestamp) -> f64 {
    at.as_millisecond() as f64 / 86_400_000.0 + 2_440_587.5 - 2_451_545.0
}

/// Where the sun is straight overhead, in degrees north and east. Good to a few tenths of a
/// degree (the low-precision formulas of the Astronomical Almanac).
pub fn sun(at: Timestamp) -> (f32, f32) {
    let days = days(at);
    let rad = std::f64::consts::PI / 180.0;
    let mean_longitude = (280.460 + 0.985_647_4 * days).rem_euclid(360.0);
    let anomaly = (357.528 + 0.985_600_3 * days).rem_euclid(360.0) * rad;
    let longitude = (mean_longitude + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin()) * rad;
    let tilt = (23.439 - 0.000_000_4 * days) * rad;
    let declination = (tilt.sin() * longitude.sin()).asin();
    let ascension = (tilt.cos() * longitude.sin()).atan2(longitude.cos()) / rad;
    let sidereal = (280.460_618_37 + 360.985_647_366_29 * days).rem_euclid(360.0);
    let lon = (ascension - sidereal + 540.0).rem_euclid(360.0) - 180.0;
    ((declination / rad) as f32, lon as f32)
}

/// The sine of how high the sun is somewhere.
pub fn sun_height(sun: (f32, f32), lat: f32, lon: f32) -> f32 {
    let (d, h) = (sun.0.to_radians(), (lon - sun.1).to_radians());
    let lat = lat.to_radians();
    lat.sin() * d.sin() + lat.cos() * d.cos() * h.cos()
}

/// How far the Earth has turned under the stars at Greenwich, in degrees.
pub fn sidereal(at: Timestamp) -> f32 {
    (280.460_618_37 + 360.985_647_366_29 * days(at)).rem_euclid(360.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> Timestamp {
        s.parse().unwrap()
    }
    fn zone(s: &str) -> TimeZone {
        TimeZone::get(s).unwrap()
    }

    #[test]
    fn says_how_zones_differ() {
        let rome = zone("Europe/Rome");
        let t = at("2026-12-26T16:30:00Z");
        let say = |z: &str| {
            let r = read(t, &zone(z), &rome);
            format!("{} {}", r.clock(), r.difference())
        };
        assert_eq!(say("Europe/Rome"), "17:30 same time");
        assert_eq!(say("America/New_York"), "11:30 6 h behind");
        assert_eq!(say("Asia/Tokyo"), "01:30 tomorrow, 8 h ahead");
        assert_eq!(say("Asia/Kathmandu"), "22:15 4 h 45 min ahead");
        let r = read(at("2026-12-26T03:00:00Z"), &zone("Pacific/Honolulu"), &rome);
        assert_eq!(r.difference(), "yesterday, 11 h behind");
    }

    #[test]
    fn follows_summer_time() {
        let (rome, ny) = (zone("Europe/Rome"), zone("America/New_York"));
        // Between the two changes in March the difference is an hour less.
        assert_eq!(read(at("2026-03-15T12:00:00Z"), &ny, &rome).ahead, -5 * 60);
        assert_eq!(read(at("2026-07-01T12:00:00Z"), &ny, &rome).ahead, -6 * 60);
    }

    #[test]
    fn puts_the_sun_where_it_is() {
        // Solstices and equinoxes of 2026, in UTC.
        let near = |a: f32, b: f32, by: f32| assert!((a - b).abs() < by, "{a} {b}");
        near(sun(at("2026-06-21T08:24:00Z")).0, 23.44, 0.05);
        near(sun(at("2026-12-21T20:50:00Z")).0, -23.44, 0.05);
        near(sun(at("2026-03-20T14:46:00Z")).0, 0.0, 0.05);
        // The equation of time is about zero on 15 April and +16.4 min on 3 November.
        near(sun(at("2026-04-15T12:00:00Z")).1, 0.0, 0.3);
        near(sun(at("2026-11-03T12:00:00Z")).1, -4.1, 0.3);
    }

    #[test]
    fn knows_day_from_night() {
        // Its upper edge, seen through the air, is above the horizon.
        let is_day = |s, lat, lon| sun_height(s, lat, lon) > (-0.833_f32).to_radians().sin();
        let s = sun(at("2026-12-26T16:30:00Z"));
        let rome = (41.9, 12.5);
        assert!(!is_day(s, rome.0, rome.1)); // the sun set there at 16:44, local time
        assert!(is_day(sun(at("2026-12-26T15:30:00Z")), rome.0, rome.1));
        assert!(is_day(s, 40.75, -73.98)); // New York, 11:30
        assert!(!is_day(s, 35.7, 139.7)); // Tokyo, 01:30
    }
}
