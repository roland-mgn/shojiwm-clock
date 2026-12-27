//! Draws the window into a picture, without a compositor:
//!
//! `cargo run --example shot -- out.png 1120 800 1 click:296,44 wait:1500`
//!
//! The steps after the size and the scale are done before the picture is taken: `click:x,y`,
//! `move:x,y`, `drag:x,y,x,y`, `hold:x,y,x,y` (a drag that isn't let go), `scroll:x,y,by`,
//! `type:text`, `key:Escape`, `size:w,h` (the window is resized) and `wait:milliseconds`.
//! `SHOJIWM_CLOCK_SHOW=controls` has it draw the window of `--controls` instead.

use anti_webui::app::headless::write_png;
use anti_webui::core::Ui;
use anti_webui::core::event::*;
use anti_webui::core::geometry::{PointF, Scale, SizeI};
use anti_webui::prelude::Color;
use anti_webui::wgpu::{Gpu, Renderer, wgpu::TextureFormat};
use std::time::{Duration, Instant};

fn wait(ui: &mut Ui, ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    loop {
        let now = Instant::now();
        ui.tick(now);
        ui.animate(now);
        ui.update();
        ui.paint(now);
        if now >= end {
            return;
        }
        std::thread::sleep(Duration::from_millis(8));
    }
}

fn pixels(w: f32, h: f32, scale: f32) -> (u32, u32) {
    ((w * scale) as u32, (h * scale) as u32)
}

/// Does the steps and draws the last frame. Unlike AntiWebUI's own pictures this has nothing outside
/// the corners of the window, as on the screen.
fn draw(
    (w, h): (u32, u32),
    scale: f64,
    steps: impl FnOnce(&mut Ui),
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu.device, TextureFormat::Rgba8Unorm);
    let controls = std::env::var("SHOJIWM_CLOCK_SHOW").is_ok_and(|s| s == "controls");
    let mut ui = Ui::new(if controls { shojiwm_clock::controls } else { shojiwm_clock::root });
    ui.handle_event(WindowEvent::Resized {
        size: SizeI::new(w as i32, h as i32),
        scale: Scale::from_f64(scale),
    });
    ui.handle_event(WindowEvent::Focused(true));
    ui.update();
    steps(&mut ui);
    ui.update();
    let mut scene = ui.paint(Instant::now());
    scene.clear = Color::TRANSPARENT;
    let mut picture = gpu.render_to_rgba(&mut renderer, &scene);
    // PNG has colours that aren't multiplied with how solid they are.
    for p in picture.as_chunks_mut::<4>().0 {
        let a = u32::from(p[3]).max(1);
        for c in &mut p[..3] {
            *c = (u32::from(*c) * 255 / a).min(255) as u8;
        }
    }
    Ok(picture)
}

fn step(ui: &mut Ui, scale: f32, name: &str, with: &str) {
    let n: Vec<f32> = with.split(',').filter_map(|n| n.parse().ok()).collect();
    let at = |i: usize| PointF::new(n[i] * scale, n[i + 1] * scale);
    let modifiers = Modifiers::default();
    let go = |ui: &mut Ui, position| {
        ui.handle_event(WindowEvent::PointerMoved { position, modifiers });
        ui.update();
    };
    let press = |ui: &mut Ui, position, pressed| {
        ui.handle_event(WindowEvent::PointerButton {
            position,
            button: PointerButton::Primary,
            pressed,
            modifiers,
            time: 0,
        });
        ui.update();
    };
    match name {
        "wait" => wait(ui, n[0] as u64),
        "size" => {
            let (w, h) = pixels(n[0], n[1], scale);
            ui.handle_event(WindowEvent::Resized {
                size: SizeI::new(w as i32, h as i32),
                scale: Scale::from_f64(f64::from(scale)),
            });
            ui.update();
        }
        "move" => go(ui, at(0)),
        "click" => {
            go(ui, at(0));
            press(ui, at(0), true);
            press(ui, at(0), false);
        }
        "drag" | "hold" => {
            let (a, b) = (at(0), at(2));
            go(ui, a);
            press(ui, a, true);
            for i in 1..=20 {
                let t = i as f32 / 20.0;
                go(ui, PointF::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t));
                wait(ui, 12);
            }
            if name == "drag" {
                press(ui, b, false);
            }
        }
        "scroll" => ui.handle_event(WindowEvent::Scroll {
            position: at(0),
            delta_x: 0.0,
            delta_y: n[2],
            modifiers,
            source: ScrollSource::Wheel,
            phase: ScrollPhase::Moved,
            time: 0,
        }),
        "type" | "key" => {
            let mut key = |key, text| {
                ui.handle_event(WindowEvent::Key(KeyEvent {
                    key,
                    text,
                    modifiers,
                    pressed: true,
                    repeat: false,
                }));
                ui.update();
            };
            match with {
                "Escape" => key(Key::Named(NamedKey::Escape), None),
                "Enter" => key(Key::Named(NamedKey::Enter), None),
                "Tab" => key(Key::Named(NamedKey::Tab), None),
                "Down" => key(Key::Named(NamedKey::ArrowDown), None),
                "Right" => key(Key::Named(NamedKey::ArrowRight), None),
                "Space" => key(Key::Named(NamedKey::Space), Some(String::from(" "))),
                _ => with
                    .chars()
                    .map(String::from)
                    .for_each(|c| key(Key::Character(c.clone()), Some(c))),
            }
        }
        _ => panic!("no such step: {name}"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, or: f64| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(or);
    let (scale, out) = (n(3, 1.0), args.first().map_or("clock.png", String::as_str));
    let (mut w, mut h) = pixels(n(1, 1120.0) as f32, n(2, 800.0) as f32, scale as f32);
    let picture = draw((w, h), scale, |ui| {
        wait(ui, 100);
        for s in args.iter().skip(4) {
            let (name, with) = s.split_once(':').expect("a step is name:values");
            step(ui, scale as f32, name, with);
        }
    })?;
    // It ends up as big as it was made last.
    for with in args.iter().filter_map(|a| a.strip_prefix("size:")) {
        let (x, y) = with.split_once(',').expect("a width and a height");
        (w, h) = pixels(x.parse()?, y.parse()?, scale as f32);
    }
    write_png(out, w, h, &picture)
}
