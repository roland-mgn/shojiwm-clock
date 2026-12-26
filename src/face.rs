//! A clock with hands: a light disc where it is day and a dark one where it is night.

use crate::time::{Reading, is_day, sun};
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
    face: Color,
    ink: Color,
    accent: Color,
}

static FACE: Shader<FaceParams> = Shader::new("face", include_str!("shaders/face.wgsl"));

/// The disc without a size. `reading` is the time it shows and `at` where on Earth it is.
pub fn face(ui: Ui, reading: impl Fn() -> Reading + 'static, at: (f32, f32)) -> Div {
    let day = memo(move || {
        ui.minute.get();
        is_day(sun(ui.now.get_untracked()), at.0, at.1)
    });
    let light = follow(
        move || if day.get() { 1.0 } else { 0.0 },
        Transition::ms(600).ease_in_out(),
    );
    shader(move || {
        let (r, p, t) = (reading(), ui.pal.get(), light.get());
        let minute = f32::from(r.minute) / 60.0;
        FACE.params(FaceParams {
            hour: (f32::from(r.hour % 12) + minute) / 12.0,
            minute,
            second: ui.second.get(),
            second_tail: ui.second_tail.get(),
            show_second: 1.0,
            face: p.night.mix(p.day, t),
            ink: p.night_ink.mix(p.day_ink, t),
            accent: p.night_accent.mix(p.day_accent, t),
        })
    })
}

#[cfg(test)]
#[test]
fn the_shader_is_valid() {
    anti_webui::wgpu::check_shader(&FACE).unwrap();
}
