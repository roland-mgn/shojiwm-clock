//! The sizes of the window's parts, as Apple has them on the Mac. Lengths are logical pixels, which
//! are points there.
//!
//! The corners of the window are those of macOS 27, where every window has the same. The rest was
//! measured on macOS 26.6 by others: where from is in `notes.md` (S3, S4). Corners are not in here: they
//! come from the roundness in `assets/materials.txt`.

/// How tall the bar at the top is. What is in it is in its middle.
pub const TOOLBAR: f32 = 52.0;
/// Buttons, the search bar and switches: how tall they are, and how wide with only an icon.
pub const CONTROL: f32 = 36.0;
pub const GLYPH: f32 = 20.0;
/// From the edge of the window to a control, above it and next to it.
pub const INSET: f32 = (TOOLBAR - CONTROL) * 0.5;
pub const GAP: f32 = 12.0;
/// What is written on a control.
pub const TEXT: f32 = 13.0;

/// Close, minimize and maximize: how big, how far apart, and how far from the corner.
pub const LIGHT: f32 = 14.0;
pub const LIGHT_GAP: f32 = 9.0;
pub const LIGHT_INSET: f32 = (TOOLBAR - LIGHT) * 0.5;
/// Where they end.
pub const LIGHTS: f32 = LIGHT_INSET + 3.0 * LIGHT + 2.0 * LIGHT_GAP;
/// The first control after them.
pub const AFTER_LIGHTS: f32 = LIGHTS + 14.0;

/// The sections in the bar at the top, in its middle: how wide each is there, and the bar with all of
/// them, which has `TAB_INSET` around them.
pub const SEGMENTS: [f32; 5] = [90.0, 60.0, 90.0, 60.0, 90.0];
pub const SECTIONS: f32 = 390.0 + 2.0 * TAB_INSET;
/// The least left of them: after the globe, which is after the window buttons.
pub const FIRST_AFTER_GLOBE: f32 = AFTER_LIGHTS + CONTROL + GAP;

/// Below this the window has no room for the sections in the middle of the bar at the top, and they
/// are a bar at the bottom instead.
pub const NARROW: f32 = 2.0 * FIRST_AFTER_GLOBE + SECTIONS;

/// That bar only has icons. It is as high as the bar at the top and as far from the edges as the
/// controls in that. What can be pressed in it is 44 high, which is the least Apple asks for on an
/// iPhone.
pub const TABS: f32 = TOOLBAR;
/// How wide a section in it is, where there is room.
pub const TAB: f32 = 56.0;
pub const TAB_GLYPH: f32 = 24.0;
/// Between the bar and the selected part in it.
pub const TAB_INSET: f32 = 4.0;
