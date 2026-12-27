//! The sky behind a clock: what its colours are, which stars can be seen and how far they have
//! turned. All of it follows from where the sun is over the city.

use crate::material::{Glass, hex, step};
use crate::time::{sidereal, sun, sun_height};
use crate::ui::Ui;
use anti_webui::prelude::*;
use jiff::Timestamp;
use std::sync::OnceLock;

/// How many colours there are from the top of a card to its bottom. They are as far apart from each
/// other everywhere.
const COLOURS: usize = 6;

type Row = [u32; COLOURS];

/// Night and day stay as they are. These, `DUSK` and `LOW` are those of the iPhone's clock.
const NIGHT: Row = [0x010107, 0x01030a, 0x02040d, 0x030510, 0x040713, 0x060815];
const DAY: Row = [0x1f4a87, 0x2e5b92, 0x446b9a, 0x5f7e9e, 0x7a8da0, 0x8e99a1];
/// The sun 3.1 degrees under the horizon in the evening, and 9.2 above it in the morning.
const DUSK: Row = [0x0f1c3e, 0x1e274b, 0x383355, 0x5e4055, 0x824c4b, 0x9c5839];
const LOW: Row = [0x173d76, 0x2c4f81, 0x47638b, 0x657790, 0x80868f, 0x95938c];

/// Between them the colours go by how many degrees the sun is above the horizon.
const MORNING: [(f32, Row); 9] = [
    (-18.0, NIGHT),
    (-12.0, [0x03081a, 0x070f28, 0x0d1733, 0x161f3b, 0x212843, 0x2e3048]),
    (-8.0, [0x07112a, 0x0e1c3c, 0x1b2848, 0x2f3650, 0x494452, 0x614f50]),
    (-3.1, [0x0f2148, 0x1e3058, 0x384064, 0x5b4d64, 0x7f5a5c, 0x9c684e]),
    (0.0, [0x123058, 0x243f6a, 0x425072, 0x695f70, 0x8b6c67, 0xa57a5c]),
    (4.0, [0x15386a, 0x284978, 0x465c82, 0x6a6e80, 0x887d78, 0x9f8b70]),
    (9.2, LOW),
    (16.0, DAY),
    (90.0, DAY),
];
const EVENING: [(f32, Row); 9] = [
    (-18.0, NIGHT),
    (-12.0, [0x030718, 0x080d24, 0x10142e, 0x1c1b34, 0x2b2336, 0x3b2b36]),
    (-8.0, [0x07102a, 0x0f183a, 0x1f2145, 0x382b4a, 0x553647, 0x6e3f3f]),
    (-3.1, DUSK),
    (0.0, [0x122c58, 0x243a68, 0x434870, 0x6e566e, 0x916361, 0xaa704b]),
    (4.0, [0x15376a, 0x284778, 0x475a82, 0x6d6c80, 0x8c7b76, 0xa38868]),
    (9.2, LOW),
    (16.0, DAY),
    (90.0, DAY),
];

/// The same in the light theme: paler, with dark words, until it is night there too. Between 4 and 7
/// degrees under the horizon they turn white.
const PALE_DAY: Row = [0x86b1e4, 0x9cc0e9, 0xb3cfed, 0xc9dcf0, 0xdbe6f1, 0xe6ebf0];
const PALE_LOW: Row = [0x86aee0, 0x9fbfe6, 0xbacee8, 0xd2dae6, 0xe4e2e0, 0xeee6d6];
const PALE_MORNING: [(f32, Row); 9] = [
    (-18.0, NIGHT),
    (-12.0, [0x03081a, 0x070f28, 0x0d1733, 0x161f3b, 0x212843, 0x2e3048]),
    (-8.0, [0x1c2f58, 0x2a3f6a, 0x434f77, 0x5f5a7a, 0x7c6876, 0x8c7571]),
    (-3.1, [0x7089c0, 0x8f9bcd, 0xb3a9cf, 0xd3b0c6, 0xe8b8b6, 0xf3c3a2]),
    (0.0, [0x7f9fd2, 0xa0b1dc, 0xc5c0dc, 0xe2c6d2, 0xf2ccbf, 0xf9d3a8]),
    (4.0, [0x86a9da, 0xa2bbe2, 0xc2cbe3, 0xdcd3dc, 0xeed9cd, 0xf6deba]),
    (9.2, PALE_LOW),
    (16.0, PALE_DAY),
    (90.0, PALE_DAY),
];
const PALE_EVENING: [(f32, Row); 9] = [
    (-18.0, NIGHT),
    (-12.0, [0x030718, 0x080d24, 0x10142e, 0x1c1b34, 0x2b2336, 0x3b2b36]),
    (-8.0, [0x1d2c58, 0x2c3768, 0x464172, 0x644b73, 0x7d5769, 0x8a6560]),
    (-3.1, [0x6f83bb, 0x9196c9, 0xb9a3ca, 0xdca9bd, 0xf1b0a2, 0xfbba85]),
    (0.0, [0x7f9cd0, 0xa1addb, 0xc9b9d9, 0xe7bdcb, 0xf6c3b2, 0xfccb98]),
    (4.0, [0x86a8da, 0xa3b9e1, 0xc5c7e2, 0xe0cfd9, 0xf2d3c6, 0xf9d8b0]),
    (9.2, PALE_LOW),
    (16.0, PALE_DAY),
    (90.0, PALE_DAY),
];

/// A colour in Oklab, where a mix of two looks like it is between them.
type Lab = [f32; 3];

fn linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn lab(c: u32) -> Lab {
    let [r, g, b] = hex(c).map(linear);
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn between(a: Lab, b: Lab, t: f32) -> Lab {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

type Column = [Lab; COLOURS];

/// The colours when the sun is `height` degrees up.
fn column(keys: &[(f32, Column); 9], height: f32) -> Column {
    let n = keys.partition_point(|k| k.0 < height).clamp(1, keys.len() - 1);
    let ((from, a), (to, b)) = (keys[n - 1], keys[n]);
    let t = ((height - from) / (to - from)).clamp(0.0, 1.0);
    std::array::from_fn(|i| between(a[i], b[i], t))
}

/// The same for a sun that is on its way down by `evening`, from 0 in the morning to 1, and for a
/// theme that is `dark` at 1 and light at 0.
fn colours(height: f32, evening: f32, dark: f32) -> Column {
    let keys = keys();
    let of = |n: usize| {
        let (a, b) = (column(&keys[n], height), column(&keys[n + 1], height));
        std::array::from_fn(|i| between(a[i], b[i], evening))
    };
    let (pale, deep): (Column, Column) = (of(0), of(2));
    std::array::from_fn(|i| between(pale[i], deep[i], dark))
}

fn keys() -> &'static [[(f32, Column); 9]; 4] {
    static KEYS: OnceLock<[[(f32, Column); 9]; 4]> = OnceLock::new();
    KEYS.get_or_init(|| {
        [PALE_MORNING, PALE_EVENING, MORNING, EVENING].map(|k| k.map(|(h, row)| (h, row.map(lab))))
    })
}

/// All of the colours for a shader that has the sky of a whole day in it: those of the morning and then
/// those of the evening, by the height of the sun, which is the fourth number of each.
pub const TABLE: usize = 2 * 9 * COLOURS;

pub fn table(dark: f32) -> [[f32; 4]; TABLE] {
    let keys = keys();
    std::array::from_fn(|n| {
        let (when, key, c) = (n / (9 * COLOURS), n / COLOURS % 9, n % COLOURS);
        let (height, pale) = keys[when][key];
        let [l, a, b] = between(pale[c], keys[when + 2][key].1[c], dark);
        [l, a, b, height]
    })
}

/// How the sun goes over a place on the day that starts `at`: the sine of its height is the first
/// number and the second times the cosine of its angle, which starts at the third and goes round once.
pub fn day(at: Timestamp, (lat, lon): (f32, f32)) -> [f32; 3] {
    let (down, over) = sun(at + jiff::SignedDuration::from_hours(12));
    let (lat, down) = (lat.to_radians(), down.to_radians());
    [
        lat.sin() * down.sin(),
        lat.cos() * down.cos(),
        (lon - over).to_radians() + std::f32::consts::PI,
    ]
}

/// Where this computer is, as far as its time zone tells: the city of that, or a place that has its time
/// from the sun.
pub fn here() -> (f32, f32) {
    let zone = crate::time::here();
    let hours = crate::time::now().to_zoned(zone.clone()).offset().seconds() as f32 / 3600.0;
    let city = zone.iana_name().and_then(crate::cities::of_zone);
    city.map_or((45.0, hours * 15.0), |c| (c.lat, c.lon))
}

/// The luminance of a colour in Oklab.
fn luminance(c: Lab) -> f32 {
    let l = (c[0] + 0.396_337_78 * c[1] + 0.215_803_76 * c[2]).powi(3);
    let m = (c[0] - 0.105_561_346 * c[1] - 0.063_854_17 * c[2]).powi(3);
    let s = (c[0] - 0.089_484_18 * c[1] - 1.291_485_5 * c[2]).powi(3);
    let r = 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s;
    let g = -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s;
    let b = -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s;
    0.2126 * r.max(0.0) + 0.7152 * g.max(0.0) + 0.0722 * b.max(0.0)
}

/// On a sky with this luminance, white and dark words can be read equally well.
const EVEN: f32 = 0.197;

/// The magnitude of the faintest star that can be seen, for a sun `height` degrees up. The bright
/// ones come out from 3 degrees below the horizon on, and all are there at 13 degrees (Belokrylov
/// and Nikiforov, "Model of the stellar visibility during twilight", 2011).
fn faintest(height: f32) -> f32 {
    if height > -7.7 {
        -2.01 - 0.81 * height
    } else {
        2.78 - 0.18 * height
    }
}

/// What the sky over a city looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    colours: Column,
    /// The magnitude of the faintest star there is to see. Below 0 there are none.
    faintest: f32,
    /// How far the stars have turned, in radians.
    turn: f32,
    /// The theme: 1 for the dark one and 0 for the light one.
    dark: f32,
}

impl Sky {
    pub fn new(at: Timestamp, (lat, lon): (f32, f32), dark: f32) -> Self {
        let sun = sun(at);
        let height = sun_height(sun, lat, lon).asin().to_degrees();
        // How far the sun is past the south, or the north in the other half of the world.
        let past = (lon - sun.1).to_radians();
        // Morning becomes evening around noon, and evening becomes morning around midnight, when
        // both look the same nearly everywhere.
        let evening = (0.5 + 0.8 * past.sin()).clamp(0.0, 1.0);
        let faintest = faintest(height).max(-1.0);
        // They turn around the pole of the sky: against the clock when looking north, and with it
        // when looking south.
        let way = if lat < 0.0 { 1.0 } else { -1.0 };
        Self {
            colours: colours(height, evening, dark),
            faintest,
            // While there are none the sky stays as it is, and nothing is drawn.
            turn: if faintest > 0.0 {
                (sidereal(at) + lon).rem_euclid(360.0).to_radians() * way
            } else {
                0.0
            },
            dark,
        }
    }

    /// How light it is this far down, from 0 at the top to 1.
    fn light(&self, down: f32) -> f32 {
        let t = down.clamp(0.0, 1.0) * (COLOURS - 1) as f32;
        let i = (t as usize).min(COLOURS - 2);
        luminance(between(self.colours[i], self.colours[i + 1], t - i as f32))
    }

    /// Its colours in Oklab from the top down, and the magnitude of the faintest star.
    pub fn rows(&self) -> ([[f32; 4]; COLOURS], f32) {
        (self.colours.map(|[l, a, b]| [l, a, b, 0.0]), self.faintest)
    }

    /// Whether what is written this far down has to be dark: 1 if so, and 0 for white. In the dark
    /// theme it is always white.
    pub fn ink(&self, down: f32) -> f32 {
        if self.dark < 0.5 && self.light(down) > EVEN { 1.0 } else { 0.0 }
    }

    /// How much it is a pale sky, around the clock in its middle.
    pub fn pale(&self) -> f32 {
        step(0.12, 0.42, self.light(0.45)) * (1.0 - self.dark)
    }
}

/// Follows whether what is written on a sky is dark.
pub fn ink(of: impl Fn() -> f32 + 'static) -> Animated<f32> {
    follow(of, Transition::ms(600).ease_in_out())
}

/// The sky over a place, as it changes. That is every ten seconds: often enough that no star is
/// seen to jump, as they move by less than a sixth of a pixel in that time.
pub fn over(ui: Ui, at: (f32, f32)) -> Memo<Sky> {
    let tick = memo(move || ui.now.get().as_second().div_euclid(10));
    memo(move || {
        tick.get();
        Sky::new(ui.now.get_untracked(), at, ui.pal.get().dark)
    })
}

/// Where the sky and the clock are in a box, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// How far above the box the sky starts, and how high it is.
    pub above: f32,
    pub tall: f32,
    /// The middle of the clock, which the stars turn around, and half its size, or 0 for only the sky.
    pub middle: (f32, f32),
    pub radius: f32,
    /// How big the stars are, and how far apart.
    pub grain: f32,
    /// How much it all stands out, for a card under the pointer.
    pub lift: f32,
}

#[derive(ShaderParams, Clone, Copy)]
struct SkyParams {
    colours: [[f32; 4]; COLOURS],
    /// The middle of the clock, half its size, and the size of the stars.
    clock: [f32; 4],
    /// Where the sky starts and how high it is, the faintest star and how much it all stands out.
    air: [f32; 4],
    /// The cosine and the sine of how far the stars have turned.
    turn: [f32; 2],
    /// How far the glass bends, how wide its edge is, the split of the colours and the softness.
    lens: [f32; 4],
    /// The light on the edge, the hint of the system colour, the line around it and how pale the
    /// sky is.
    look: [f32; 4],
    deep: [f32; 3],
    pale: [f32; 3],
}

static SKY: Shader<SkyParams> = Shader::new("sky", include_str!("shaders/sky.wgsl"));

/// The clock is water glass as the buttons are, but it is bigger, so its edge is wider and bends
/// more. It bends the other way: the edge gathers the sky from around the clock. The numbers are for
/// how much, and `CLOCK` is half the size of the clock they are for.
const CLOCK: f32 = 82.5;
const BEND: f32 = -3.372;
const EDGE: f32 = 2.76;
const LIGHT: f32 = 3.0;

fn lens(m: &Glass, radius: f32) -> [f32; 4] {
    [
        m.bend() * BEND * radius,
        (m.rim() * EDGE * radius / CLOCK).max(0.5),
        m.split(),
        m.softness_px(),
    ]
}

/// The sky with the glass of the clock over it.
pub fn paint(ui: Ui, sky: &Sky, at: Place) -> ShaderPaint {
    let (m, p) = (ui.mats.get().water, ui.pal.get());
    let (sin, cos) = sky.turn.sin_cos();
    SKY.params(SkyParams {
        colours: sky.colours.map(|c| [c[0], c[1], c[2], 0.0]),
        clock: [at.middle.0, at.middle.1, at.radius, at.grain],
        air: [at.above, at.tall.max(1.0), sky.faintest, at.lift],
        turn: [cos, sin],
        lens: lens(&m, at.radius),
        look: [
            m.highlight / 100.0 * LIGHT,
            m.hint(),
            m.border / 100.0,
            sky.pale(),
        ],
        deep: p.deep,
        pale: p.pale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROME: (f32, f32) = (41.9, 12.5);

    fn at(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&SKY).unwrap();
    }

    /// Behind the words, from 0.38 down a low card to 0.92 down a tall one. The shade behind white
    /// words does the rest.
    #[test]
    fn words_stand_out_all_day() {
        let dark_ink = luminance(lab(crate::theme::BLACK_INK_ON_SKY));
        for (dark, least) in [(1.0, 3.0), (0.0, 3.8)] {
            for evening in [0.0, 0.3, 0.7, 1.0] {
                for h in -80..=80 {
                    let height = h as f32 * 0.25;
                    let colours = colours(height, evening, dark);
                    let sky = Sky { colours, faintest: -1.0, turn: 0.0, dark };
                    // The words change together, by where most of them are.
                    for (at, from, to) in [(0.5, 0.38, 0.62), (0.86, 0.8, 0.92)] {
                        let ink = sky.ink(at);
                        for down in [from, at, to] {
                            let under = sky.light(down) + 0.05;
                            let ratio = if ink > 0.5 {
                                under / (dark_ink + 0.05)
                            } else {
                                1.05 / under
                            };
                            assert!(ratio >= least, "{ratio} at {height} deg, {down}, {dark}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn day_and_night_stay_as_they_are() {
        let noon = Sky::new(at("2026-12-26T11:00:00Z"), ROME, 1.0);
        assert_eq!(noon, Sky::new(at("2026-12-26T12:40:00Z"), ROME, 1.0));
        assert_eq!(noon, Sky::new(at("2026-06-21T07:00:00Z"), ROME, 1.0));
        assert_eq!(noon.colours, DAY.map(lab));
        let night = Sky::new(at("2026-12-26T21:00:00Z"), ROME, 1.0);
        assert_eq!(night.colours, NIGHT.map(lab));
        assert_eq!(night.colours, Sky::new(at("2026-12-27T03:00:00Z"), ROME, 1.0).colours);
    }

    #[test]
    fn a_day_in_a_shader_is_the_same_day() {
        let start = at("2026-12-25T23:00:00Z");
        let [a, b, from] = day(start, ROME);
        let table = table(1.0);
        for hour in 0..24 {
            let when = start + jiff::SignedDuration::from_hours(hour);
            let turn = from + hour as f32 / 24.0 * std::f32::consts::TAU;
            let height = sun_height(sun(when), ROME.0, ROME.1);
            assert!((a + b * turn.cos() - height).abs() < 0.01, "{hour}");
        }
        assert_eq!(table[5][..3], lab(NIGHT[5]));
        assert_eq!(table[9 * COLOURS + 3 * COLOURS], [lab(DUSK[0])[0], lab(DUSK[0])[1], lab(DUSK[0])[2], -3.1]);
    }

    #[test]
    fn only_the_light_theme_has_dark_words() {
        for (when, light) in [("2026-12-26T11:00:00Z", 1.0), ("2026-12-26T21:00:00Z", 0.0)] {
            assert_eq!(Sky::new(at(when), ROME, 0.0).ink(0.86), light);
            assert_eq!(Sky::new(at(when), ROME, 1.0).ink(0.86), 0.0);
        }
        // Night is the same in both.
        let night = |dark| Sky::new(at("2026-12-26T21:00:00Z"), ROME, dark).colours;
        assert_eq!(night(0.0), night(1.0));
    }

    #[test]
    fn evenings_are_not_mornings() {
        // The sun is as high at both, 4 minutes after sunset and before sunrise.
        let dusk = Sky::new(at("2026-12-26T15:48:00Z"), ROME, 1.0);
        let dawn = Sky::new(at("2026-12-26T06:32:00Z"), ROME, 1.0);
        assert!(dusk.colours[4][1] > dawn.colours[4][1], "redder at the horizon");
    }

    #[test]
    fn the_sky_never_jumps() {
        // Also where the sun stays low all day, up all night or down all winter.
        for place in [ROME, (51.5, -0.1), (64.1, -21.9), (69.6, 18.9), (-33.9, 151.2), (1.3, 103.8)] {
            for day in ["2026-03-20", "2026-06-21", "2026-12-21"] {
                let start = at(&format!("{day}T00:00:00Z"));
                let mut last = Sky::new(start, place, 0.0);
                for minute in 1..1440 {
                    let next = Sky::new(start + jiff::SignedDuration::from_mins(minute), place, 0.0);
                    for i in 0..COLOURS {
                        for k in 0..3 {
                            let by = (next.colours[i][k] - last.colours[i][k]).abs();
                            assert!(by < 0.02, "{by} at {place:?} {day} {minute}");
                        }
                    }
                    last = next;
                }
            }
        }
    }

    #[test]
    fn stars_come_out_little_by_little() {
        let seen: Vec<f32> = (0..=18).map(|down| faintest(-down as f32)).collect();
        assert!(seen.windows(2).all(|w| w[1] > w[0]), "{seen:?}");
        assert!(seen[0] < 0.0 && seen[2] < 0.0, "none at sunset");
        assert!(seen[3] > 0.0, "the brightest soon after it");
        assert!(seen[12] < 5.0 && seen[14] > 5.0, "all when it is nearly dark");
    }

    #[test]
    fn stars_turn_once_a_day() {
        let night = |s: &str, place| Sky::new(at(s), place, 1.0).turn;
        let by = |a: f32, b: f32| {
            let t = (b - a).rem_euclid(std::f32::consts::TAU);
            if t > std::f32::consts::PI { t - std::f32::consts::TAU } else { t }.to_degrees()
        };
        // 15 degrees an hour, against the clock in the north.
        let (a, b) = (night("2026-12-26T21:00:00Z", ROME), night("2026-12-26T23:00:00Z", ROME));
        assert!((by(a, b) + 30.08).abs() < 0.1, "{}", by(a, b));
        let sydney = (-33.9, 151.2);
        let (a, b) = (night("2026-12-26T12:00:00Z", sydney), night("2026-12-26T14:00:00Z", sydney));
        assert!((by(a, b) - 30.08).abs() < 0.1, "{}", by(a, b));
    }
}
