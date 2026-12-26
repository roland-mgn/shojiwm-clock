//! Cities that can be looked up, most populous first. Made from Natural Earth by
//! `tools/make_data.py`.

use std::sync::OnceLock;

const DATA: &str = include_str!("../assets/cities.tsv");

#[derive(Debug, PartialEq)]
pub struct City {
    pub name: &'static str,
    /// The name without accents, where that is another one.
    pub plain: &'static str,
    pub country: &'static str,
    /// The time zone, as in `Europe/Rome`.
    pub zone: &'static str,
    /// Degrees north and east.
    pub lat: f32,
    pub lon: f32,
    /// What search compares with: the name, the plain name and the country in lower case.
    people: f32,
    key: String,
    plain_key: String,
    country_key: String,
}

pub fn all() -> &'static [City] {
    static CITIES: OnceLock<Vec<City>> = OnceLock::new();
    CITIES.get_or_init(|| DATA.lines().filter_map(parse).collect())
}

fn parse(line: &'static str) -> Option<City> {
    let mut f = line.split('\t');
    let (name, plain, country, zone) = (f.next()?, f.next()?, f.next()?, f.next()?);
    Some(City {
        name,
        plain,
        country,
        zone,
        lat: f.next()?.parse().ok()?,
        lon: f.next()?.parse().ok()?,
        people: f.next()?.parse().ok()?,
        key: name.to_lowercase(),
        plain_key: plain.to_lowercase(),
        country_key: country.to_lowercase(),
    })
}

/// The city called this in this zone.
pub fn find(name: &str, zone: &str) -> Option<&'static City> {
    all().iter().find(|c| c.name == name && c.zone == zone)
}

/// The best known city of a time zone: the one it is named after, or else the biggest.
pub fn of_zone(zone: &str) -> Option<&'static City> {
    let named = zone.rsplit('/').next().unwrap_or(zone).replace('_', " ");
    all()
        .iter()
        .find(|c| c.zone == zone && (c.name == named || c.plain == named))
        .or_else(|| all().iter().find(|c| c.zone == zone))
}

/// All cities, the biggest first, or those that match when something was typed.
pub fn list(query: &str) -> Vec<&'static City> {
    if query.trim().is_empty() {
        all().iter().collect()
    } else {
        search(query, usize::MAX)
    }
}

/// The cities that match what was typed, the best first: names that start with it, then names with
/// a word that does, then countries, and in each the biggest first.
pub fn search(query: &str, limit: usize) -> Vec<&'static City> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let (city, country) = match query.split_once(',') {
        Some((city, country)) => (city.trim(), country.trim()),
        None => (query.as_str(), ""),
    };
    let word = |text: &str| {
        text.split([' ', '-', '\'', '’'])
            .any(|w| !w.is_empty() && w.starts_with(city))
    };
    let rank = |c: &City| -> Option<u8> {
        if !country.is_empty() && !c.country_key.starts_with(country) {
            return None;
        }
        if c.key.starts_with(city) || c.plain_key.starts_with(city) {
            Some(0)
        } else if word(&c.key) || word(&c.plain_key) {
            Some(1)
        } else if country.is_empty() && c.country_key.starts_with(city) {
            Some(2)
        } else {
            None
        }
    };
    // A city of just that name goes before those that go on, unless they are far bigger: Rome in
    // Italy before Romeoville, but Santiago before San in Mali.
    let size = |c: &City| {
        let whole = c.key == city || c.plain_key == city;
        c.people * if whole { 20.0 } else { 1.0 }
    };
    let mut found: Vec<(u8, &City)> = all().iter().filter_map(|c| Some((rank(c)?, c))).collect();
    found.sort_by(|(a, c), (b, d)| a.cmp(b).then(size(d).total_cmp(&size(c))));
    found.into_iter().take(limit).map(|(_, c)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str) -> Vec<&'static str> {
        search(query, 6).into_iter().map(|c| c.name).collect()
    }

    #[test]
    fn reads_every_line_and_every_zone() {
        assert_eq!(all().len(), DATA.lines().count());
        for c in all() {
            assert!(jiff::tz::TimeZone::get(c.zone).is_ok(), "{} {}", c.name, c.zone);
            assert!((-90.0..=90.0).contains(&c.lat) && (-180.0..=180.0).contains(&c.lon));
        }
    }

    #[test]
    fn finds_what_people_type() {
        assert_eq!(names("rome")[0], "Rome");
        assert_eq!(names("sao pau")[0], "São Paulo");
        // A city of just that name goes before a bigger one with it in its name.
        assert!(names("york")[0] == "York" && names("york").contains(&"New York"));
        assert_eq!(names("tok")[0], "Tokyo");
        assert_eq!(names("san")[0], "Santiago");
        assert!(search("japan", 6).iter().all(|c| c.country == "Japan"));
        assert!(search("paris, fr", 6).iter().all(|c| c.country == "France"));
        assert!(names("").is_empty() && names("zzzz").is_empty());
    }

    #[test]
    fn knows_the_city_a_zone_is_named_after() {
        assert_eq!(of_zone("Europe/Rome").unwrap().name, "Rome");
        assert_eq!(of_zone("America/New_York").unwrap().name, "New York");
        assert_eq!(of_zone("Asia/Tokyo").unwrap().name, "Tokyo");
        assert!(of_zone("Nowhere/None").is_none());
    }
}
