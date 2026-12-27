//! The edges that the cards scroll out at: their light scatters a little, more the closer they get,
//! and it gets darker, under a fine grain.

use crate::material::mix;
use crate::metrics::TOOLBAR;
use crate::ui::Ui;
use anti_webui::prelude::*;

/// How far an edge reaches in past the controls at the top, or past the bar at the bottom of a
/// narrow window.
const PAST: f32 = 8.0;
const TOP: f32 = TOOLBAR + PAST;
/// The one at the bottom where there is no bar.
const BOTTOM: f32 = 36.0;
/// The blur at the edge itself.
const SIGMA: f32 = 7.0;
/// How dark it gets at the edge, in the light theme and in the dark one.
const SHADE: (f32, f32) = (0.2, 0.55);
/// How strong the grain is there, times that of the frosted glass: in the light theme and in the
/// dark one, as in that.
const GRAIN: (f32, f32) = (0.3, 0.24);
/// How far there is to scroll until an edge is all there. At the end of the list it is gone.
const COMES: f32 = 28.0;

#[derive(ShaderParams, Clone, Copy)]
struct Params {
    shade: [f32; 4],
    sigma: f32,
    grain: f32,
    much: f32,
    up: f32,
}

static SIDEWAYS: Shader<Params> = Shader::new(
    "scatter sideways",
    concat!(
        include_str!("shaders/scatter.wgsl"),
        "fn paint(f: Frag) -> vec4<f32> { return sideways(f); }"
    ),
);
static SCATTER: Shader<Params> = Shader::new(
    "scatter",
    concat!(
        include_str!("shaders/scatter.wgsl"),
        "fn paint(f: Frag) -> vec4<f32> { return finish(f); }"
    ),
);

pub fn preload() {
    SIDEWAYS.preload();
    SCATTER.preload();
}

/// One edge, where `hidden` is how much of what scrolls is out of view behind it.
fn edge(ui: Ui, bottom: bool, hidden: impl Fn() -> f32 + 'static) -> Div {
    let much = memo(move || (hidden() / COMES).clamp(0.0, 1.0));
    div()
        .absolute()
        .left(0.0)
        .right(0.0)
        .pointer_events_none()
        .dyn_style(move |s| if much.get() > 0.0 { s } else { s.hidden() })
        .fill(move || {
            let dark = ui.pal.get().dark;
            let params = Params {
                shade: [0.0, 0.0, 0.0, mix(SHADE.0, SHADE.1, dark)],
                sigma: SIGMA,
                grain: ui.mats.get().frosted.grain / 100.0 * mix(GRAIN.0, GRAIN.1, dark),
                much: much.get(),
                up: if bottom { 1.0 } else { 0.0 },
            };
            // The furthest that is read, though little comes from past the edge's own box: it hardly
            // spreads where it ends.
            let reach = SIGMA * 3.0 + 1.0;
            let sideways = Image::backdrop().through(&SIDEWAYS, params).reach(reach);
            SCATTER.params(params).inputs([sideways]).reach(reach)
        })
}

/// Both edges of a list that is `tall` high in all and `scrolled` down this far.
pub fn edges(ui: Ui, scrolled: Signal<f32>, tall: Memo<f32>) -> [Div; 2] {
    let above = move || scrolled.get();
    let below = move || tall.get() - ui.main().1 - scrolled.get();
    [
        edge(ui, false, above).top(0.0).h(TOP),
        edge(ui, true, below)
            .bottom(0.0)
            .dyn_style(move |s| {
                let low = ui.low.get().clamp(0.0, 1.0);
                s.h(mix(BOTTOM, ui.floor() + PAST, low))
            }),
    ]
}

#[cfg(test)]
#[test]
fn the_shaders_are_valid() {
    anti_webui::wgpu::check_shader(&SIDEWAYS).unwrap();
    anti_webui::wgpu::check_shader(&SCATTER).unwrap();
}
