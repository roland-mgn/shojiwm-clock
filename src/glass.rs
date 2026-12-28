//! A window to set up ShojiWM's liquid glass in: `shojiwm-clock --glass`. All glass on the screen changes
//! while a slider moves, and stays that way with Save, which writes `glass.json` next to ShojiWM's
//! configuration. What that file has for single apps, and which look is the default, is left as it is.

use crate::controls::outlined;
use crate::lens::{COMPACT, slider, toggle};
use crate::material::Materials;
use crate::theme::Palette;
use crate::{shoji, store, ui};
use anti_webui::prelude::*;
use serde_json::{Map, Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

pub const SIZE: (i32, i32) = (760, 660);
/// Not the clock's own, whose window has no frame.
pub const APP_ID: &str = "shojiwm-glass";

const LOOKS: [(&str, &str); 8] = [
    ("regular", "Regular"),
    ("clear", "Clear"),
    ("tinted", "Tinted"),
    ("tinted-clear", "Tinted clear"),
    ("theme", "Theme"),
    ("theme-clear", "Theme clear"),
    ("frosted", "Frosted"),
    ("deep-frosted", "Deep frosted"),
];

/// What a slider sets: its name in the file and here, and from where to where it goes.
type Knob = (&'static str, &'static str, f32, f32);

const KNOBS: [[Knob; 9]; 2] = [
    [
        ("blur", "Blur", 0.0, 60.0),
        ("brightness", "Brightness", -0.5, 1.0),
        ("least", "Light over black", 0.0, 0.5),
        ("strength", "Color strength", 0.0, 2.5),
        ("tint", "Tint", 0.0, 1.0),
        ("theme", "Dark or light", 0.0, 1.0),
        ("enlarge", "Enlarge", 0.5, 2.0),
        ("shine", "Shine", 0.0, 0.6),
        ("border", "Border", 0.0, 2.0),
    ],
    [
        ("bend", "Bend", 0.0, 1.0),
        ("edge", "Edge width", 1.0, 48.0),
        ("split", "Color split", 0.0, 6.0),
        ("softness", "Edge roundness", 0.0, 10.0),
        ("shadow", "Shadow", 0.0, 0.8),
        ("grain", "Grain", 0.0, 0.4),
        ("wobble", "Swell when pressed", 0.0, 6.0),
        ("glow", "Light when pressed", 0.0, 1.5),
        // The last row is the switch for what is behind it.
        ("", "", 0.0, 1.0),
    ],
];

#[derive(ShaderParams, Clone, Copy, PartialEq)]
struct Nothing {
    none: f32,
}

static SAMPLE: Shader<Nothing> = Shader::new("glass sample", include_str!("shaders/sample.wgsl"));

fn file() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    let path = config.join("shojiwm/glass.json");
    // One that is a link stays one.
    Some(std::fs::canonicalize(&path).unwrap_or(path))
}

/// What the file has, or why it can't be used. Without a file that is nothing.
fn read() -> Result<Value, String> {
    let path = file().ok_or("There is no home folder")?;
    match std::fs::read_to_string(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e.to_string()),
        Ok(text) => match serde_json::from_str(&text) {
            Ok(v @ Value::Object(_)) => Ok(v),
            _ => Err(String::from("glass.json has a mistake. Correct or delete it first")),
        },
    }
}

/// Tells ShojiWM one thing and gives what it answers.
fn ask(line: &str) -> Result<String, String> {
    const OLD: &str = "This ShojiWM has no liquid glass";
    let path = std::env::var_os("SHOJIWM_SOCKET").ok_or(OLD)?;
    let talk = || -> std::io::Result<String> {
        let mut stream = UnixStream::connect(path)?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        writeln!(stream, "{line}")?;
        let mut said = String::new();
        BufReader::new(stream).read_line(&mut said)?;
        Ok(said)
    };
    let said = talk().map_err(|_| OLD)?;
    let said = said.trim();
    if said.starts_with("error") { Err(if said.contains("unknown command") { OLD.into() } else { said.into() }) } else { Ok(said.into()) }
}

/// How the looks are without the file.
fn built_in() -> Result<Value, String> {
    ask("glass-show {}")?;
    let looks = ask("glass-looks");
    ask("glass-show")?;
    serde_json::from_str(&looks?).map_err(|e| e.to_string())
}

/// Shows the newest of what comes in, again and again, as ShojiWM forgets it when nobody says so.
fn show(news: Receiver<Option<String>>) {
    let mut shown = None;
    loop {
        match news.recv_timeout(Duration::from_secs(1)) {
            Ok(next) => shown = news.try_iter().last().unwrap_or(next),
            Err(RecvTimeoutError::Timeout) if shown.is_none() => continue,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let line = shown.as_ref().map_or(String::from("glass-show"), |json| format!("glass-show {json}"));
        if let Err(e) = ask(&line) {
            eprintln!("could not show the glass: {e}");
        }
    }
}

/// The value of a look: that of the file, or else the one it is built with.
fn value(edited: &Value, base: &Value, look: &str, key: &str) -> Value {
    let own = edited.get("looks").and_then(|l| l.get(look)?.get(key));
    own.or_else(|| base.get(look)?.get(key)).cloned().unwrap_or(Value::Null)
}

/// Sets one, and leaves out of the file what is as it is built.
fn set(edited: &mut Value, base: &Value, look: &str, key: &str, to: Value) {
    let all = edited.as_object_mut().expect("it is read as an object");
    let looks = all.entry("looks").or_insert_with(|| json!({}));
    if !looks.is_object() {
        *looks = json!({});
    }
    let own = looks.as_object_mut().expect("it was just made one").entry(look).or_insert_with(|| json!({}));
    if !own.is_object() {
        *own = Value::Object(Map::new());
    }
    let own = own.as_object_mut().expect("it was just made one");
    let same = match (base.get(look).and_then(|l| l.get(key)), &to) {
        (Some(a), b) => a == b || a.as_f64().zip(b.as_f64()).is_some_and(|(a, b)| (a - b).abs() < 1e-4),
        _ => false,
    };
    if same {
        own.remove(key);
    } else {
        own.insert(key.into(), to);
    }
}

fn button(pal: Memo<Palette>, name: &'static str, on: impl Fn() -> bool + Copy + 'static, act: impl Fn() + 'static) -> Div {
    let (hand, ring) = (Interaction::new(), signal(false));
    div()
        .interaction(hand)
        .h(32.0)
        .px(14.0_f32)
        .rounded(16.0_f32)
        .flex()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .cursor(CursorIcon::Pointer)
        .focusable()
        .on_focus_visible(move |v| ring.set(v))
        .dyn_style(move |s| {
            let p = pal.get();
            let much = if hand.pressed() { 0.24 } else if hand.hovered() { 0.17 } else { 0.09 };
            let s = if on() { s.bg(p.accent).text_color(p.ground) } else { s.bg(p.ink.with_alpha(much)).text_color(p.ink) };
            if ring.get() { outlined(s, &p) } else { s }
        })
        .access(move |a| a.role(Role::Button).label(name).selected(on()))
        .on_click(move |_| act())
        .child(name)
}

/// Something in the look that is set up, over a picture.
fn sample(pal: Memo<Palette>, look: Signal<usize>) -> Div {
    let pieces: [(&'static str, [f32; 4], f32); 3] = [
        ("Aa", [40.0, 28.0, 300.0, 114.0], 28.0),
        ("Press", [400.0, 40.0, 120.0, 44.0], 22.0),
        ("+", [560.0, 40.0, 88.0, 88.0], 44.0),
    ];
    let touch = signal((0.0_f32, 0.0_f32));
    div()
        .relative()
        .h(170.0)
        .flex_none()
        .rounded(20.0_f32)
        .overflow_hidden()
        .fill(|| SAMPLE.params(Nothing { none: 0.0 }))
        .children(pieces.map(|(name, rect, radius)| {
            let hand = Interaction::new();
            let press = follow(move || if hand.pressed() { 1.0 } else { 0.0 }, Spring::from_ratio(320.0, 0.42));
            div()
                .plane(ui::FACES)
                .interaction(hand)
                .absolute()
                .left(rect[0])
                .top(rect[1])
                .w(rect[2])
                .h(rect[3])
                .flex()
                .items_center()
                .justify_center()
                .text_size(if rect[2] > 200.0 { 40.0_f32 } else { 16.0 })
                .dyn_style(move |s| s.text_color(pal.get().ink))
                .on_pointer_move(move |e| {
                    let scale = window_scale().as_f32();
                    touch.set((e.local.x / scale, e.local.y / scale));
                })
                .glass(move || {
                    let (p, (x, y)) = (pal.get(), touch.get());
                    let piece = GlassPiece {
                        rect: [0.0, 0.0, rect[2], rect[3]],
                        radius,
                        ink: p.dark,
                        tint: [p.accent.r, p.accent.g, p.accent.b, 0.8],
                        press: [x, y, press.get()],
                        ..GlassPiece::default()
                    };
                    vec![Glass::new(LOOKS[look.get()].0, [piece])]
                })
                .child(name)
        }))
}

pub fn root() -> Div {
    let mats = Materials::load();
    let pal = memo(move || {
        let s = shoji::kept();
        Palette::new(&mats, &s, if s.dark { 1.0 } else { 0.0 })
    });
    let page = move || {
        div()
            .size_full()
            .p(20.0_f32)
            .flex()
            .flex_col()
            .gap(16.0_f32)
            .font_family(ui::FONT)
            .font_weight(FontWeight::MEDIUM)
            .text_size(13.0_f32)
            .select_none()
            .dyn_style(move |s| s.text_color(pal.get().ink).bg(pal.get().ground))
    };
    let (base, first) = match built_in().and_then(|b| Ok((b, read()?))) {
        Ok(both) => both,
        Err(why) => return page().items_center().justify_center().text_size(17.0_f32).child(why),
    };
    let base = std::rc::Rc::new(base);
    let (edited, saved, look) = (signal(first.clone()), signal(first), signal(0_usize));
    let failed = signal(String::new());
    let dirty = memo(move || edited.with(|e| saved.with(|s| e != s)));

    let (tell, news) = channel();
    std::thread::Builder::new().name("glass".into()).spawn(move || show(news)).expect("a thread can start");
    effect(move || {
        let _ = tell.send(dirty.get().then(|| edited.with(Value::to_string)));
    });
    on_cleanup(|| {
        let _ = ask("glass-show");
    });

    let knob = {
        let base = base.clone();
        move |(key, name, low, high): Knob| {
            let (a, b) = (base.clone(), base.clone());
            let now = memo(move || edited.with(|e| value(e, &a, LOOKS[look.get()].0, key)).as_f64().unwrap_or(0.0) as f32);
            let put = Binding::new(
                move || (now.get() - low) / (high - low),
                move |v: f32| {
                    // Three digits say enough.
                    let to = f64::from(((low + v * (high - low)) * 1000.0).round()) / 1000.0;
                    edited.update(|e| set(e, &b, LOOKS[look.get_untracked()].0, key, json!(to)));
                },
            );
            div()
                .h(36.0)
                .flex()
                .items_center()
                .gap(12.0_f32)
                .child(div().w(122.0).flex_none().child(name))
                .child(slider(pal, COMPACT, put, 0).flex_1().min_w(0.0).access(move |a| a.label(name)))
                .child(
                    div()
                        .w(36.0)
                        .flex_none()
                        .text_align(TextAlign::Right)
                        .dyn_style(move |s| s.text_color(pal.get().muted))
                        .child(text(move || if high > 9.0 { format!("{:.1}", now.get()) } else { format!("{:.2}", now.get()) })),
                )
        }
    };
    let behind = {
        let (a, b) = (base.clone(), base);
        let only = Binding::new(
            move || edited.with(|e| value(e, &a, LOOKS[look.get()].0, "behind")) == "wallpaper",
            move |on: bool| {
                let to = json!(if on { "wallpaper" } else { "everything" });
                edited.update(|e| set(e, &b, LOOKS[look.get_untracked()].0, "behind", to));
            },
        );
        div()
            .h(36.0)
            .flex()
            .items_center()
            .justify_between()
            .child("Windows show only the wallpaper")
            .child(toggle(pal, COMPACT, only).access(|a| a.label("Windows show only the wallpaper")))
    };
    let mut behind = Some(behind);
    let columns = KNOBS.map(|all| {
        let rows = all.map(|k| if k.0.is_empty() { behind.take().expect("there is one") } else { knob(k) });
        div().flex_1().min_w(0.0).flex().flex_col().children(rows)
    });
    let save = move || {
        let text = edited.with_untracked(|e| serde_json::to_string_pretty(e).unwrap_or_default()) + "\n";
        match file().ok_or_else(|| std::io::Error::other("there is no home folder")).and_then(|p| store::replace(&p, &text)) {
            Ok(()) => {
                failed.set(String::new());
                saved.set(edited.get_untracked());
            }
            Err(e) => failed.set(format!("Could not save: {e}")),
        }
    };
    let reset = move || {
        edited.update(|e| {
            if let Some(looks) = e.get_mut("looks").and_then(Value::as_object_mut) {
                looks.remove(LOOKS[look.get_untracked()].0);
            }
        });
    };
    let status = move || match (failed.get(), dirty.get()) {
        (why, _) if !why.is_empty() => why,
        (_, true) => String::from("Not saved yet"),
        _ => String::from("Saved"),
    };
    page()
        .child(sample(pal, look))
        .child(
            div()
                .flex()
                .justify_between()
                .children(LOOKS.into_iter().enumerate().map(|(n, (_, name))| button(pal, name, move || look.get() == n, move || look.set(n)))),
        )
        .child(div().flex_1().flex().gap(32.0_f32).children(columns))
        .child(
            div()
                .flex()
                .items_center()
                .gap(12.0_f32)
                .child(button(pal, "Reset this look", || false, reset))
                .child(
                    div()
                        .flex_1()
                        .text_align(TextAlign::Right)
                        .dyn_style(move |s| s.text_color(pal.get().muted))
                        .child(text(status)),
                )
                .child(button(pal, "Save", move || dirty.get(), save)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_different_is_kept_and_the_rest_of_the_file_stays() {
        let base = json!({ "clear": { "blur": 0.0, "behind": "everything" } });
        let mut file = json!({ "default": "clear", "apps": { "foot": { "clear": { "blur": 9 } } } });
        let before = file.clone();
        set(&mut file, &base, "clear", "blur", json!(3.5));
        set(&mut file, &base, "clear", "behind", json!("wallpaper"));
        assert_eq!(value(&file, &base, "clear", "blur"), json!(3.5));
        assert_eq!(file["looks"], json!({ "clear": { "blur": 3.5, "behind": "wallpaper" } }));
        assert_eq!((&file["default"], &file["apps"]), (&before["default"], &before["apps"]));
        set(&mut file, &base, "clear", "blur", json!(0));
        set(&mut file, &base, "clear", "behind", json!("everything"));
        assert_eq!(file["looks"], json!({ "clear": {} }));
        assert_eq!(value(&file, &base, "clear", "blur"), json!(0.0));
    }

    #[test]
    fn the_sample_compiles() {
        anti_webui::wgpu::check_shader(&SAMPLE).unwrap();
    }
}
