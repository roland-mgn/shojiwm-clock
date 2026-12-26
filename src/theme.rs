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
    /// The main section and the selected part of the sidebar.
    pub ground: Color,
    /// A step away from the ground: city cards.
    pub card: Color,
    /// Two steps away: what the pointer is over.
    pub raised: Color,
    pub ink: Color,
    pub muted: Color,
    /// The system colour, as readable on the ground.
    pub accent: Color,
    /// A clock where it is day, and what is on it.
    pub day: Color,
    pub day_ink: Color,
    pub day_accent: Color,
    /// A clock where it is night.
    pub night: Color,
    pub night_ink: Color,
    pub night_accent: Color,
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

const WHITE_INK: [f32; 3] = hex(0xf4f4f7);
const BLACK_INK: [f32; 3] = hex(0x15161a);

impl Palette {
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
            accent: two(deep, pale),
            day: two(light(0.0), light(l)),
            day_ink: colour(BLACK_INK, 1.0),
            day_accent: colour(deep, 1.0),
            night: two(dark(d), dark(d * 0.42)),
            night_ink: colour(WHITE_INK, 1.0),
            night_accent: colour(pale, 1.0),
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
    fn words_can_be_read_in_both_themes() {
        for theme in [0.0, 1.0] {
            let p = Palette::new(&Materials::default(), &Scheme::default(), theme);
            for under in [p.ground, p.card, p.raised] {
                assert!(contrast(p.ink, under) >= 7.0, "ink {theme} {under:?}");
                assert!(contrast(p.muted, under) >= 4.5, "muted {theme} {under:?}");
            }
            assert!(contrast(p.accent, p.ground) >= 4.5, "accent {theme}");
            assert!(contrast(p.day_accent, p.day) >= 4.5);
            assert!(contrast(p.night_accent, p.night) >= 4.5);
        }
    }

    #[test]
    fn clocks_stand_out_from_their_card() {
        for theme in [0.0, 1.0] {
            let p = Palette::new(&Materials::default(), &Scheme::default(), theme);
            assert!(contrast(p.day, p.card) >= 1.15, "day {theme}");
            assert!(contrast(p.night, p.card) >= 1.3, "night {theme}");
        }
    }
}
