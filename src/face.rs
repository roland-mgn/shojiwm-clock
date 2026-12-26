//! The hands and the hours of a clock. What is behind them is the glass in `sky.rs`.

use crate::theme;
use crate::time::Reading;
use crate::ui::Ui;
use anti_webui::prelude::*;

#[derive(ShaderParams, Clone, Copy)]
struct FaceParams {
    /// Where the hands are, in turns.
    hour: f32,
    minute: f32,
    second: f32,
    second_tail: f32,
    show_second: f32,
    ink: Color,
    accent: Color,
}

static FACE: Shader<FaceParams> = Shader::new("face", include_str!("shaders/face.wgsl"));

/// It has no size yet. `reading` is the time it shows, and `dark` whether it is white, at 0, or dark.
pub fn face(
    ui: Ui,
    reading: impl Fn() -> Reading + 'static,
    dark: impl Fn() -> f32 + 'static,
) -> Div {
    shader(move || {
        let (r, dark) = (reading(), dark());
        let minute = f32::from(r.minute) / 60.0;
        FACE.params(FaceParams {
            hour: (f32::from(r.hour % 12) + minute) / 12.0,
            minute,
            second: ui.second.get(),
            second_tail: ui.second_tail.get(),
            show_second: 1.0,
            ink: theme::on_sky(dark),
            accent: ui.pal.get().accent_on_sky(dark),
        })
    })
}

#[cfg(test)]
#[test]
fn the_shader_is_valid() {
    anti_webui::wgpu::check_shader(&FACE).unwrap();
}
