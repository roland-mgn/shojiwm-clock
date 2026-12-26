//! Draws the window into a picture, without a compositor:
//!
//! `cargo run --example shot -- out.png 1120 800 1 click:296,44 wait:1500`
//!
//! The steps after the size and the scale are done before the picture is taken: `click:x,y`,
//! `move:x,y`, `drag:x,y,x,y`, `hold:x,y,x,y` (a drag that isn't let go), `scroll:x,y,by`,
//! `type:text`, `key:Escape`, `size:w,h` (the window is resized) and `wait:milliseconds`.
//!
//! Without ShojiWM the sidebar has its own colour, not the frosted glass.

use anti_webui::app::headless::{render_driven_rgba, write_png};
use anti_webui::core::Ui;
use anti_webui::core::event::*;
use anti_webui::core::geometry::{PointF, Scale, SizeI};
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
    let picture = render_driven_rgba(w, h, scale, shojiwm_clock::root, |ui| {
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
