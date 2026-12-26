//! The sky behind a clock: what its colours are, which stars can be seen and how far they have
//! turned. All of it follows from where the sun is over the city.

use crate::material::{Glass, hex};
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

/// The same for a sun that is on its way down by `evening`, from 0 in the morning to 1.
fn colours(height: f32, evening: f32) -> Column {
    static KEYS: OnceLock<[[(f32, Column); 9]; 2]> = OnceLock::new();
    let [morning, down] =
        KEYS.get_or_init(|| [MORNING, EVENING].map(|k| k.map(|(h, row)| (h, row.map(lab)))));
    let (a, b) = (column(morning, height), column(down, height));
    std::array::from_fn(|i| between(a[i], b[i], evening))
}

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
}

impl Sky {
    pub fn new(at: Timestamp, (lat, lon): (f32, f32)) -> Self {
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
            colours: colours(height, evening),
            faintest,
            // While there are none the sky stays as it is, and nothing is drawn.
            turn: if faintest > 0.0 {
                (sidereal(at) + lon).rem_euclid(360.0).to_radians() * way
            } else {
                0.0
            },
        }
    }
}

/// The sky over a place, as it changes. That is every ten seconds: often enough that no star is
/// seen to jump, as they move by less than a sixth of a pixel in that time.
pub fn over(ui: Ui, at: (f32, f32)) -> Memo<Sky> {
    let tick = memo(move || ui.now.get().as_second().div_euclid(10));
    memo(move || {
        tick.get();
        Sky::new(ui.now.get_untracked(), at)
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
    /// How much lighter it all is, for a card under the pointer.
    pub lift: f32,
}

#[derive(ShaderParams, Clone, Copy)]
struct SkyParams {
    colours: [[f32; 4]; COLOURS],
    /// The middle of the clock, half its size, and the size of the stars.
    clock: [f32; 4],
    /// Where the sky starts and how high it is, the faintest star and how much lighter it all is.
    air: [f32; 4],
    /// The cosine and the sine of how far the stars have turned.
    turn: [f32; 2],
    /// How far the glass bends, how wide its edge is, the split of the colours and the softness.
    lens: [f32; 4],
    /// The light on the edge, the hint of the system colour and the line around it.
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
            0.0,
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

    /// The luminance of a colour in Oklab.
    fn bright(c: Lab) -> f32 {
        let l = (c[0] + 0.396_337_78 * c[1] + 0.215_803_76 * c[2]).powi(3);
        let m = (c[0] - 0.105_561_346 * c[1] - 0.063_854_17 * c[2]).powi(3);
        let s = (c[0] - 0.089_484_18 * c[1] - 1.291_485_5 * c[2]).powi(3);
        let r = 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s;
        let g = -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s;
        let b = -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s;
        0.2126 * r.max(0.0) + 0.7152 * g.max(0.0) + 0.0722 * b.max(0.0)
    }

    #[test]
    fn the_shader_is_valid() {
        anti_webui::wgpu::check_shader(&SKY).unwrap();
    }

    /// Behind the words, that is down to nine tenths of a card. The shade behind them does the rest.
    #[test]
    fn white_words_stand_out_all_day() {
        for evening in [0.0, 0.3, 0.7, 1.0] {
            for h in -80..=80 {
                let c = colours(h as f32 * 0.25, evening);
                for down in 0..=18 {
                    let t = down as f32 / 20.0 * (COLOURS - 1) as f32;
                    let i = (t as usize).min(COLOURS - 2);
                    let ratio = 1.05 / (bright(between(c[i], c[i + 1], t - i as f32)) + 0.05);
                    assert!(ratio >= 3.0, "{ratio} at {} deg, {down}", h as f32 * 0.25);
                }
            }
        }
    }

    #[test]
    fn day_and_night_stay_as_they_are() {
        let noon = Sky::new(at("2026-12-26T11:00:00Z"), ROME);
        assert_eq!(noon, Sky::new(at("2026-12-26T12:40:00Z"), ROME));
        assert_eq!(noon, Sky::new(at("2026-06-21T07:00:00Z"), ROME));
        assert_eq!(noon.colours, DAY.map(lab));
        let night = Sky::new(at("2026-12-26T21:00:00Z"), ROME);
        assert_eq!(night.colours, NIGHT.map(lab));
        assert_eq!(night.colours, Sky::new(at("2026-12-27T03:00:00Z"), ROME).colours);
    }

    #[test]
    fn evenings_are_not_mornings() {
        // The sun is as high at both, 4 minutes after sunset and before sunrise.
        let dusk = Sky::new(at("2026-12-26T15:48:00Z"), ROME);
        let dawn = Sky::new(at("2026-12-26T06:32:00Z"), ROME);
        assert!(dusk.colours[4][1] > dawn.colours[4][1], "redder at the horizon");
    }

    #[test]
    fn the_sky_never_jumps() {
        // Also where the sun stays low all day, up all night or down all winter.
        for place in [ROME, (51.5, -0.1), (64.1, -21.9), (69.6, 18.9), (-33.9, 151.2), (1.3, 103.8)] {
            for day in ["2026-03-20", "2026-06-21", "2026-12-21"] {
                let start = at(&format!("{day}T00:00:00Z"));
                let mut last = Sky::new(start, place);
                for minute in 1..1440 {
                    let next = Sky::new(start + jiff::SignedDuration::from_mins(minute), place);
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
        let night = |s: &str, place| Sky::new(at(s), place).turn;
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
