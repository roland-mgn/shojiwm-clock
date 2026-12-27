//! The colours of the window. Everything solid is a shade of the two flat colours, so changing
//! those in the materials file moves all of it.

use crate::material::{Hue, Materials, VIOLET, dark, hex, light};
use anti_webui::prelude::*;

/// What ShojiWM says about its colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scheme {
    pub dark: bool,
    pub deep: [f32; 3],
    pub pale: [f32; 3],
}

impl Default for Scheme {
    fn default() -> Self {
        let (deep, pale) = VIOLET;
        // For looking at the light theme without a ShojiWM to ask.
        let dark = std::env::var("SHOJIWM_CLOCK_THEME").map_or(true, |t| t != "light");
        Self { dark, deep, pale }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// 1 in the dark theme, 0 in the light one, and between them while it changes.
    pub dark: f32,
    pub deep: [f32; 3],
    pub pale: [f32; 3],
    /// The ground of the window.
    pub ground: Color,
    /// A step away from the ground: city cards.
    pub card: Color,
    /// Two steps away: what the pointer is over.
    pub raised: Color,
    pub ink: Color,
    pub muted: Color,
    /// The best and the worst of something.
    pub good: Color,
    pub bad: Color,
    /// The system colour, as readable on the ground.
    pub accent: Color,
    /// The system colour under something white: in the dark theme a tone between the two, as white
    /// doesn't show on the pale one.
    pub track: Color,
    /// The system colour on a dark sky. On a pale one it is `deep`.
    pub on_sky: Color,
    /// The Earth: water and land by day and by night.
    pub day_sea: Color,
    pub day_land: Color,
    pub night_sea: Color,
    pub night_land: Color,
}

pub fn colour(c: [f32; 3], a: f32) -> Color {
    Color {
        r: c[0],
        g: c[1],
        b: c[2],
        a,
    }
}

/// The colour of what is written on something dark, at 1, or light, at 0.
pub fn ink(on_dark: f32) -> Color {
    colour(BLACK_INK, 1.0).mix(colour(WHITE_INK, 1.0), on_dark)
}

/// How light a colour is to what is written on it.
pub fn ink_on(c: Color) -> f32 {
    crate::material::luma([c.r, c.g, c.b])
}

/// What is written on a sky: white, or dark on a pale one at 1.
pub fn on_sky(dark: f32) -> Color {
    Color::WHITE.mix(colour(BLACK_INK, 1.0), dark)
}

const WHITE_INK: [f32; 3] = hex(0xf4f4f7);
const BLACK_INK: [f32; 3] = hex(0x15161a);

#[cfg(test)]
pub const BLACK_INK_ON_SKY: u32 = 0x15161a;

impl Palette {
    /// The system colour on a sky where words are white, or dark at 1.
    pub fn accent_on_sky(&self, dark: f32) -> Color {
        self.on_sky.mix(colour(self.deep, 1.0), dark)
    }

    pub fn new(m: &Materials, s: &Scheme, theme: f32) -> Self {
        let (deep, pale) = match m.hue {
            Hue::System => (s.deep, s.pale),
            Hue::Pair { deep, pale } => (deep, pale),
        };
        let (d, l) = (m.flat.dark_shade, m.flat.light_shade);
        // Light and dark, with the shades each needs, and how far along the theme is.
        let two = |light: [f32; 3], dark: [f32; 3]| {
            colour(light, 1.0).mix(colour(dark, 1.0), theme)
        };
        Palette {
            dark: theme,
            deep,
            pale,
            ground: two(light(l), dark(d)),
            card: two(light(l + 14.0), dark(d + 15.0)),
            raised: two(light(l + 26.0), dark(d + 27.0)),
            ink: two(BLACK_INK, WHITE_INK),
            muted: two(hex(0x5a5b63), hex(0xb0b2bb)),
            good: two(hex(0x0b7337), hex(0x7fe3a4)),
            bad: two(hex(0xbb2a23), hex(0xff958d)),
            accent: two(deep, pale),
            track: two(deep, std::array::from_fn(|i| crate::material::mix(deep[i], pale[i], 0.35))),
            on_sky: colour(pale, 1.0).mix(Color::WHITE, 0.35),
            day_sea: two(light(l + 28.0), light(l + 34.0)),
            day_land: two(light(0.0), light(l * 0.4)),
            night_sea: two(dark(d), dark(d * 0.42)),
            night_land: two(dark(d + 26.0), dark(d + 18.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contrast(a: Color, b: Color) -> f32 {
        let l = |c: Color| {
            let f = |v: f32| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
        };
        let (a, b) = (l(a) + 0.05, l(b) + 0.05);
        a.max(b) / a.min(b)
    }

    #[test]
    fn white_and_the_cards_stand_out_from_a_track() {
        for c in [0x6750a4, 0x2a5fb0, 0x2c6a50, 0x9c4632, 0xd0407a] {
            let (deep, pale) = crate::material::pair_from(hex(c));
            for theme in [0.0, 1.0] {
                let p = Palette::new(&Materials { hue: Hue::Pair { deep, pale }, ..Materials::default() }, &Scheme::default(), theme);
                assert!(contrast(Color::WHITE, p.track) >= 3.0, "white {c:06x} {theme}");
                assert!(contrast(p.card, p.track) >= 3.0, "card {c:06x} {theme}");
            }
        }
    }

    #[test]
    fn words_can_be_read_in_both_themes() {
        for theme in [0.0, 1.0] {
            let p = Palette::new(&Materials::default(), &Scheme::default(), theme);
            for under in [p.ground, p.card, p.raised] {
                assert!(contrast(p.ink, under) >= 7.0, "ink {theme} {under:?}");
                assert!(contrast(p.muted, under) >= 4.5, "muted {theme} {under:?}");
            }
            for (name, c) in [("accent", p.accent), ("good", p.good), ("bad", p.bad)] {
                assert!(contrast(c, p.ground) >= 4.5, "{name} {theme}");
            }
        }
    }
}
