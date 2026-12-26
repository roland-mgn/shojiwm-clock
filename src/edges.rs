//! The edges that the cards scroll out at. Nothing covers them there: their light scatters, more the
//! closer they get, as under the bars of iOS and macOS.

use crate::metrics::TOOLBAR;
use crate::ui::Ui;
use anti_webui::prelude::*;

/// How far an edge reaches in past the controls at the top, or past the bar at the bottom of a
/// narrow window.
const PAST: f32 = 32.0;
const TOP: f32 = TOOLBAR + PAST;
/// The one at the bottom where there is no bar.
const BOTTOM: f32 = 56.0;
/// The blur at the edge itself, and the two that it is made from.
const SIGMA: f32 = 16.0;
const STEPS: [f32; 2] = [2.0, 6.0];
/// Which part of the height has all of the blur.
const HOLD: f32 = 0.2;
/// How much of the ground is in it at the very edge.
const DIM: f32 = 0.12;
/// How far past itself an edge has to look. The light that comes from far away still comes from within
/// it, so this is little, and there is less to work out for each frame.
const RIM: f32 = 6.0;
/// How far there is to scroll until an edge is all there. At the end of the list it is gone.
const COMES: f32 = 28.0;

#[derive(ShaderParams, Clone, Copy)]
struct Params {
    ground: [f32; 3],
    steps: [f32; 2],
    sigma: f32,
    much: f32,
    hold: f32,
    dim: f32,
    up: f32,
}

static SCATTER: Shader<Params> = Shader::new(
    "scatter",
    concat!(
        include_str!("shaders/spread.wgsl"),
        include_str!("shaders/scatter.wgsl")
    ),
);

#[derive(ShaderParams, Clone, Copy)]
struct Spread {
    sigma: f32,
}

static SPREAD: Shader<Spread> = Shader::new(
    "spread",
    concat!(
        include_str!("shaders/spread.wgsl"),
        "fn paint(f: Frag) -> vec4<f32> { return seen(spread(0, f.px, params.sigma)); }"
    ),
);

/// What is missing to `to` for something spread out by `has`.
fn missing(has: f32, to: f32) -> f32 {
    (to * to - has * has).sqrt()
}

/// `image` spread out from `has` to `to`.
fn spread(image: Image, has: f32, to: f32) -> Image {
    let sigma = missing(has, to);
    image.through(&SPREAD, Spread { sigma }).reach(RIM)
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
            let ground = ui.pal.get().ground;
            let back = Image::backdrop();
            let little = spread(back.clone(), 0.0, STEPS[0]);
            let more = spread(little.clone(), STEPS[0], STEPS[1]);
            SCATTER
                .params(Params {
                    ground: [ground.r, ground.g, ground.b],
                    steps: STEPS,
                    sigma: SIGMA,
                    much: much.get(),
                    hold: HOLD,
                    dim: DIM,
                    up: if bottom { 1.0 } else { 0.0 },
                })
                .inputs([back, little, more])
                .reach(RIM)
        })
}

/// Both edges of a list that is `tall` high in all.
pub fn edges(ui: Ui, tall: Memo<f32>) -> [Div; 2] {
    let above = move || ui.scrolled.get();
    let below = move || tall.get() - ui.main().1 - ui.scrolled.get();
    [
        edge(ui, false, above).top(0.0).h(TOP),
        edge(ui, true, below)
            .bottom(0.0)
            .dyn_style(move |s| {
                let low = ui.low.get().clamp(0.0, 1.0);
                s.h(BOTTOM + (ui.floor() + PAST - BOTTOM) * low)
            }),
    ]
}

#[cfg(test)]
#[test]
fn the_shaders_are_valid() {
    anti_webui::wgpu::check_shader(&SCATTER).unwrap();
    anti_webui::wgpu::check_shader(&SPREAD).unwrap();
}
