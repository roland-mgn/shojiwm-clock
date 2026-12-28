//! The edges that the cards scroll out at: they melt into the window there. Nothing is laid over them,
//! as the ground is see-through and whatever is on it shows as a band.

use crate::material::mix;
use crate::ui::Ui;
use anti_webui::prelude::*;

/// How far the top edge and the one at the bottom reach in, and how far past the bar at the bottom of a
/// narrow window.
const REACH: f32 = 96.0;
const PAST: f32 = 44.0;
/// How far there is to scroll until an edge is all there. At the end of the list it is gone.
const COMES: f32 = 28.0;

/// See `melt.wgsl`.
#[derive(ShaderParams, Clone, Copy, Debug, PartialEq)]
pub struct Melt {
    pub ends: [f32; 4],
    pub much: [f32; 2],
}

static MELT: Shader<Melt> = Shader::new(
    "melt",
    concat!(
        include_str!("shaders/melt.wgsl"),
        "fn paint(f: Frag) -> vec4<f32> {
            return read0(f.px) * melt(f.px.y / aw_box.scale, params.ends, params.much);
        }"
    ),
);

pub fn preload() {
    MELT.preload();
}

impl Melt {
    /// That of a list `tall` high in all and `scrolled` down this far, which starts at `from` in the
    /// window and goes to the bottom of it.
    pub fn of(ui: Ui, scrolled: f32, tall: f32, from: f32) -> Self {
        let (h, low) = (ui.main().1, ui.low.get().clamp(0.0, 1.0));
        let there = |hidden: f32| (hidden / COMES).clamp(0.0, 1.0);
        Self {
            // Under the ring there is less room for it than under the controls.
            ends: [from, if from > 0.0 { PAST } else { REACH }, h, mix(REACH, ui.floor() + PAST, low)],
            much: [there(scrolled), there(tall - h - scrolled)],
        }
    }
}

/// The same for glass on something in the list, whose corner is here in the window.
pub fn cut(ui: Ui, melt: Melt, (x, y): (f32, f32)) -> GlassClip {
    let [from, top, end, bottom] = melt.ends;
    GlassClip { rect: [-x, from - y, ui.main().0, end - from], fade: [top * melt.much[0], bottom * melt.much[1]] }
}

/// A list with its edges, in a box as big as the window. The filter is on that and not on the list:
/// AntiWebUI keeps what it drew of a filter and of what scrolls by the element, and mixes the two up
/// where they are the same one.
pub fn melting(list: Div, melt: impl Fn() -> Melt + 'static) -> Div {
    div()
        .absolute()
        .inset(0.0)
        .filter(move || {
            // With nothing out of view it would change nothing, but be made again for all of the window
            // with every change in the list.
            let melt = melt();
            (melt.much != [0.0; 2]).then(|| Image::content().through(&MELT, melt))
        })
        .child(list)
}

#[cfg(test)]
#[test]
fn the_shader_is_valid() {
    anti_webui::wgpu::check_shader(&MELT).unwrap();
}
