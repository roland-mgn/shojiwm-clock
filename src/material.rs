//! The three materials, and what their sliders mean.
//!
//! The values are the ones the materials page copies ("Copy values"), kept as that same text in
//! `assets/materials.txt`. A file with new values in `~/.config/shojiwm-clock/materials.txt` goes
//! above them, and is read again when it changes, so trying values needs no build.
//!
//! All sliders go from 0 to 100 and all lengths are logical pixels. The formulas are those of the
//! page (`MEANS` in its `glass.js`), written down in `notes.md` as L19 to L21.

use anti_webui::prelude::*;
use std::path::PathBuf;

const DEFAULTS: &str = include_str!("../assets/materials.txt");

/// Water glass and frosted glass have the same sliders. Water glass has no grain.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glass {
    pub refraction: f32,
    pub refraction_width: f32,
    pub colour_split: f32,
    pub frost: f32,
    pub grain: f32,
    pub system_colour: f32,
    pub roundness: f32,
    pub softness: f32,
    pub highlight: f32,
    /// The fine line along the edge. 100 is as Apple has it. The materials page doesn't have it.
    pub border: f32,
    pub flow: f32,
    pub merge_distance: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flat {
    pub dark_shade: f32,
    pub light_shade: f32,
    pub roundness: f32,
    pub softness: f32,
    pub flow: f32,
    pub merge_distance: f32,
}

/// The system colour: a deep one for light surfaces and a pale one for dark surfaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hue {
    /// Whatever ShojiWM uses at the moment.
    System,
    Pair { deep: [f32; 3], pale: [f32; 3] },
}

pub const VIOLET: ([f32; 3], [f32; 3]) = (hex(0x6750a4), hex(0xd0bcff));

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Materials {
    pub water: Glass,
    pub frosted: Glass,
    pub flat: Flat,
    pub hue: Hue,
}

pub const fn hex(v: u32) -> [f32; 3] {
    [
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
    ]
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// From 0 to 1 between two values, slowly at both ends.
pub fn step(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Glass {
    /// How far it bends, as a part of the thickness of a piece.
    pub fn bend(&self) -> f32 {
        self.refraction / 100.0 * 0.575
    }
    /// How wide the edge that bends is.
    pub fn rim(&self) -> f32 {
        8.0 + self.refraction_width * 0.48
    }
    /// How far red and blue move apart, each way.
    pub fn split(&self) -> f32 {
        self.colour_split * 0.041
    }
    /// The blur, as a standard deviation.
    pub fn sigma(&self) -> f32 {
        self.frost * 0.24
    }
    pub fn radius(&self) -> f32 {
        4.0 + self.roundness * 0.7
    }
    pub fn softness_px(&self) -> f32 {
        self.softness * 0.1
    }
    /// How much system colour water glass takes. The first few steps are the ones that matter.
    pub fn hint(&self) -> f32 {
        (self.system_colour / 100.0).powf(0.6)
    }
}

impl Flat {
    pub fn radius(&self) -> f32 {
        4.0 + self.roundness * 0.7
    }
    pub fn feather(&self) -> f32 {
        self.softness * 0.24
    }
}

/// A shade of the flat colour for dark surfaces, from black at 0 to `#5d6478` at 100.
pub fn dark(shade: f32) -> [f32; 3] {
    [93.0, 100.0, 120.0].map(|c| c * shade / 100.0 / 255.0)
}

/// A shade of the flat colour for light surfaces, from white at 0 to `#a5a5af` at 100.
pub fn light(shade: f32) -> [f32; 3] {
    [165.0, 165.0, 175.0].map(|c| (255.0 - (255.0 - c) * shade / 100.0) / 255.0)
}

/// How things move. Flow makes them follow more loosely.
#[derive(Clone, Copy)]
pub struct Flow(f32);

impl Flow {
    pub fn of(flow: f32) -> Self {
        Self((flow / 100.0).clamp(0.0, 1.0))
    }
    /// Going home.
    pub fn home(self) -> Spring {
        Spring::from_ratio(mix(460.0, 150.0, self.0), mix(1.0, 0.56, self.0))
    }
    /// Under the pointer.
    pub fn held(self) -> Spring {
        Spring::from_ratio(mix(1500.0, 700.0, self.0), 0.88)
    }
    /// How loose it all is: 1 is a flow of 21, which these movements were first made for.
    pub fn loose(self) -> f32 {
        (self.0 / 0.21).min(1.5)
    }
    /// What is left behind when something moves on.
    pub fn tail(self) -> Spring {
        Spring::from_ratio(mix(460.0, 260.0, self.loose()), 1.0)
    }
    /// How a piece leaves another: quickly, landing softly (the curve of bea4dev's island demo, at
    /// a flow of 21 as long as there).
    pub fn split(self) -> Transition {
        let ms = mix(800.0, 1000.0, self.loose());
        Transition::ms(ms as u64).cubic_bezier(0.1, 0.9, 0.2, 1.0)
    }
    /// The world view opens: its middle leads, and it grows after that.
    pub fn lead(self) -> Spring {
        Spring::from_ratio(mix(250.0, 170.0, self.loose()), mix(1.0, 0.80, self.loose()))
    }
    pub fn trail(self) -> Spring {
        Spring::from_ratio(mix(125.0, 85.0, self.loose()), mix(1.0, 0.92, self.loose()))
    }
}

impl Default for Materials {
    fn default() -> Self {
        let mut m = Materials {
            water: Glass::default(),
            frosted: Glass::default(),
            flat: Flat::default(),
            hue: Hue::System,
        };
        m.read(DEFAULTS);
        m
    }
}

impl Materials {
    /// The built-in values with those of the user's file above them.
    pub fn load() -> Self {
        let mut m = Self::default();
        if let Some(text) = path().and_then(|p| std::fs::read_to_string(p).ok()) {
            m.read(&text);
        }
        m
    }

    /// Takes the values in `text`. What it doesn't name stays as it is.
    pub fn read(&mut self, text: &str) {
        for line in text.lines() {
            let Some((name, values)) = line.split_once(':') else {
                continue;
            };
            let name = name.trim().to_lowercase();
            if matches!(name.as_str(), "system colour" | "system color") {
                if let Some(hue) = hue_of(values.trim()) {
                    self.hue = hue;
                }
                continue;
            }
            for part in values.split(',') {
                let Some((key, value)) = part.trim().rsplit_once(' ') else {
                    continue;
                };
                let Ok(value) = value.parse::<f32>() else {
                    continue;
                };
                if !value.is_finite() {
                    continue;
                }
                let value = value.clamp(0.0, 100.0);
                let key = key.trim().to_lowercase().replace("color", "colour");
                let slot = match name.as_str() {
                    "water glass" => self.water.slot(&key),
                    "frosted glass" => self.frosted.slot(&key),
                    "flat colour" | "flat color" => self.flat.slot(&key),
                    _ => None,
                };
                if let Some(slot) = slot {
                    *slot = value;
                }
            }
        }
    }
}

impl Glass {
    fn slot(&mut self, key: &str) -> Option<&mut f32> {
        Some(match key {
            "refraction" => &mut self.refraction,
            "refraction width" => &mut self.refraction_width,
            "colour split" => &mut self.colour_split,
            "frost" => &mut self.frost,
            "grain" => &mut self.grain,
            "system colour" => &mut self.system_colour,
            "roundness" => &mut self.roundness,
            "softness" => &mut self.softness,
            "highlight" => &mut self.highlight,
            "border" => &mut self.border,
            "flow" => &mut self.flow,
            "merge distance" => &mut self.merge_distance,
            _ => return None,
        })
    }
}

impl Flat {
    fn slot(&mut self, key: &str) -> Option<&mut f32> {
        Some(match key {
            "dark shade" => &mut self.dark_shade,
            "light shade" => &mut self.light_shade,
            "roundness" => &mut self.roundness,
            "softness" => &mut self.softness,
            "flow" => &mut self.flow,
            "merge distance" => &mut self.merge_distance,
            _ => return None,
        })
    }
}

/// The colours the page has by name, any `#rrggbb`, or `system`.
fn hue_of(value: &str) -> Option<Hue> {
    let pair = |deep, pale| {
        Some(Hue::Pair {
            deep: hex(deep),
            pale: hex(pale),
        })
    };
    match value.to_lowercase().as_str() {
        "system" => Some(Hue::System),
        "violet" => pair(0x6750a4, 0xd0bcff),
        "blue" => pair(0x2a5fb0, 0xa9c8ff),
        "green" => pair(0x2c6a50, 0x9bdcba),
        "clay" => pair(0x9c4632, 0xffb8a2),
        other => {
            let digits = other.strip_prefix('#').filter(|d| d.len() == 6)?;
            let (deep, pale) = pair_from(hex(u32::from_str_radix(digits, 16).ok()?));
            Some(Hue::Pair { deep, pale })
        }
    }
}

/// A deep and a pale tone of one colour, dark and light enough to be read on the other's side.
pub fn pair_from(c: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let toward = |target: f32| {
        let own = luma(c);
        let (to, t) = if own > target {
            (0.0, 1.0 - target / own.max(1e-4))
        } else {
            (1.0, (target - own) / (1.0 - own).max(1e-4))
        };
        c.map(|v| mix(v, to, t))
    };
    (toward(0.33), toward(0.77))
}

pub fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

pub fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    Some(base.join("shojiwm-clock/materials.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_copied_values() {
        let m = Materials::default();
        assert_eq!(m.water.refraction, 49.0);
        assert_eq!(m.water.refraction_width, 9.0);
        assert_eq!(m.water.merge_distance, 10.0);
        assert_eq!(m.water.border, 100.0);
        assert_eq!(m.frosted.grain, 21.0);
        assert_eq!(m.frosted.system_colour, 20.0);
        assert_eq!(m.flat.dark_shade, 30.0);
        let (deep, pale) = VIOLET;
        assert_eq!(m.hue, Hue::Pair { deep, pale });
    }

    #[test]
    fn keeps_what_a_file_leaves_out_or_gets_wrong() {
        let mut m = Materials::default();
        m.read("Water glass: refraction 60, frost lots, colour split 400\nnonsense\nSystem colour: puce");
        assert_eq!(m.water.refraction, 60.0);
        assert_eq!(m.water.frost, 3.0);
        assert_eq!(m.water.colour_split, 100.0);
        assert_eq!(m.frosted, Materials::default().frosted);
        assert_eq!(m.hue, Materials::default().hue);
    }

    #[test]
    fn means_what_the_page_means() {
        let m = Materials::default();
        assert!((m.water.rim() - 12.32).abs() < 0.01);
        assert!((m.water.radius() - 32.0).abs() < 0.01);
        // The corners of a window in macOS 27.
        assert!((m.frosted.radius() - 20.0).abs() < 0.01);
        assert!((m.frosted.sigma() - 8.4).abs() < 0.01);
        assert!((m.flat.radius() - 20.0).abs() < 0.01);
        let bytes = |c: [f32; 3]| c.map(|v| (v * 255.0).round() as u8);
        assert_eq!(bytes(dark(m.flat.dark_shade)), [0x1c, 0x1e, 0x24]);
        assert_eq!(bytes(light(m.flat.light_shade)), [0xf6, 0xf6, 0xf7]);
    }

    #[test]
    fn makes_two_readable_tones_of_any_colour() {
        for c in [0xd0407a, 0x000000, 0xffffff, 0x00ff00, 0x3344aa] {
            let (deep, pale) = pair_from(hex(c));
            assert!(luma(deep) < 0.36, "{c:06x}");
            assert!(luma(pale) > 0.74, "{c:06x}");
        }
    }
}
