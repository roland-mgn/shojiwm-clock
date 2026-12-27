//! The hands and the hours of a clock. What is behind them is the glass in `sky.rs`.

use crate::theme;
use crate::time::Reading;
use crate::ui::Ui;
use anti_webui::prelude::*;

#[derive(ShaderParams, Clone, Copy, PartialEq)]
struct FaceParams {
    /// Where the box is on the clock and how big: in parts of its radius, from its middle.
    area: [f32; 4],
    /// Where the hands are, in turns.
    hour: f32,
    minute: f32,
    second: f32,
    second_tail: f32,
    ink: Color,
    accent: Color,
}

static HANDS: Shader<FaceParams> = Shader::new(
    "face",
    concat!(include_str!("shaders/face.wgsl"), "fn paint(f: Frag) -> vec4<f32> { return hands_of(f); }"),
);
static SECOND: Shader<FaceParams> = Shader::new(
    "second",
    concat!(include_str!("shaders/face.wgsl"), "fn paint(f: Frag) -> vec4<f32> { return second_of(f); }"),
);

pub fn preload() {
    HANDS.preload();
    SECOND.preload();
}

/// How far out the drop of the seconds is, and what is free around its middle in its box.
const RIM: f32 = 0.83;
const AROUND: f32 = 0.09;

/// The box of the drop while it goes from one of these turns to the other.
fn box_of(second: f32, tail: f32) -> [f32; 4] {
    let at = |turn: f32| {
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        (sin * RIM, -cos * RIM)
    };
    let (a, b) = (at(second), at(tail));
    let (x, y) = (a.0.min(b.0) - AROUND, a.1.min(b.1) - AROUND);
    [x, y, a.0.max(b.0) + AROUND - x, a.1.max(b.1) + AROUND - y]
}

/// It has no size yet. `reading` is the time it shows, and `dark` whether it is white, at 0, or dark.
pub fn face(
    ui: Ui,
    reading: impl Fn() -> Reading + 'static,
    dark: impl Fn() -> f32 + Clone + 'static,
) -> Div {
    let white = dark.clone();
    let hands = shader(move || {
        let (r, dark) = (reading(), white());
        let minute = f32::from(r.minute) / 60.0;
        HANDS.params(FaceParams {
            area: [-1.0, -1.0, 2.0, 2.0],
            hour: (f32::from(r.hour % 12) + minute) / 12.0,
            minute,
            second: 0.0,
            second_tail: 0.0,
            ink: theme::on_sky(dark),
            accent: theme::on_sky(dark),
        })
    });
    // Each second only this is drawn, not the whole clock and the sky behind it.
    let area = move || box_of(ui.second.get(), ui.second_tail.get());
    let second = shader(move || {
        let accent = ui.pal.get().accent_on_sky(dark());
        SECOND.params(FaceParams {
            area: area(),
            hour: 0.0,
            minute: 0.0,
            second: ui.second.get(),
            second_tail: ui.second_tail.get(),
            ink: accent,
            accent,
        })
    });
    hands.child(second.absolute().dyn_style(move |s| {
        let [x, y, w, h] = area();
        let part = |v: f32| Length::Percent(v * 50.0);
        s.left(part(x + 1.0)).top(part(y + 1.0)).w(part(w)).h(part(h))
    }))
}

#[cfg(test)]
#[test]
fn the_shaders_are_valid() {
    anti_webui::wgpu::check_shader(&HANDS).unwrap();
    anti_webui::wgpu::check_shader(&SECOND).unwrap();
}
