//! Talking to ShojiWM: this tells it the corners of the window and hears about light, dark and the
//! system colour. It can also draw frosted glass behind a part of the window, which only the
//! compositor can see behind, but no part is such glass now, so it is asked for 0 wide. The other
//! end is `src/clock-glass.tsx` in the ShojiWM configuration.
//!
//! The socket carries a line of JSON per message (`packages/shoji_wm/src/ipc.ts`). Without
//! ShojiWM, or with a configuration that doesn't know the method, the window has its own colours.

use crate::material::{Glass, hex, pair_from};
use crate::store;
use crate::theme::Scheme;
use anti_webui::prelude::*;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const APP_ID: &str = "shojiwm-clock";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum News {
    /// ShojiWM draws the frosted glass from now on.
    Glass,
    /// It no longer does: the connection is gone.
    Gone,
    Scheme(Scheme),
}

/// The frosted part of the window, from its left edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frost {
    pub width: f32,
    pub radius: f32,
    pub glass: Glass,
    /// The deep and the pale system colour, where the materials name one.
    pub hue: Option<([f32; 3], [f32; 3])>,
}

#[derive(Default)]
struct Link {
    stream: Option<UnixStream>,
    /// The last request, sent again after ShojiWM reloads.
    request: Option<String>,
}

#[derive(Clone, Default)]
pub struct Shoji(Arc<Mutex<Link>>);

fn socket() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("SHOJIWM_CLOCK_SOCKET") {
        return Some(path.into());
    }
    let dir = std::env::var_os("XDG_RUNTIME_DIR")?;
    let display = std::env::var("WAYLAND_DISPLAY").ok()?;
    Some(PathBuf::from(dir).join(format!("shojiwm-{display}.sock")))
}

fn write_hex(c: [f32; 3]) -> String {
    let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn read_hex(v: &Value) -> Option<[f32; 3]> {
    let digits = v.as_str()?.strip_prefix('#')?;
    Some(hex(u32::from_str_radix(digits.get(..6)?, 16).ok()?))
}

fn scheme(v: &Value) -> Option<Scheme> {
    let (deep, pale) = pair_from(read_hex(v.get("primary")?)?);
    Some(Scheme {
        dark: v.get("dark")?.as_bool()?,
        deep,
        pale,
    })
}

/// The colours that ShojiWM told last, for the drop, which doesn't ask itself.
pub fn kept() -> Scheme {
    let read = || {
        let v: Value = serde_json::from_str(&store::read(COLOURS)?).ok()?;
        let (deep, pale) = (read_hex(v.get("deep")?)?, read_hex(v.get("pale")?)?);
        Some(Scheme { dark: v.get("dark")?.as_bool()?, deep, pale })
    };
    read().unwrap_or_default()
}

pub fn keep(s: &Scheme) {
    if *s != kept() {
        let v = json!({ "dark": s.dark, "deep": write_hex(s.deep), "pale": write_hex(s.pale) });
        store::keep(COLOURS, &v.to_string());
    }
}

const COLOURS: &str = "colours";

fn request(f: &Frost) -> String {
    let g = &f.glass;
    json!({
        "id": 1,
        "method": "clock.glass",
        "params": {
            "width": f.width,
            "radius": f.radius,
            "bend": g.bend(),
            "rim": g.rim(),
            "split": g.split(),
            "sigma": g.sigma(),
            "softness": g.softness_px(),
            "highlight": g.highlight / 100.0,
            "grain": g.grain / 100.0,
            "tint": g.system_colour / 100.0,
            "deep": f.hue.map(|h| write_hex(h.0)),
            "pale": f.hue.map(|h| write_hex(h.1)),
        }
    })
    .to_string()
        + "\n"
}

/// What a line from ShojiWM means here, if anything.
fn news(line: &str) -> Vec<News> {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    if v.get("event").and_then(Value::as_str) == Some("clock.theme") {
        return v
            .get("payload")
            .and_then(scheme)
            .map(News::Scheme)
            .into_iter()
            .collect();
    }
    match v.get("result") {
        Some(result) if result.get("glass").and_then(Value::as_bool) == Some(true) => {
            std::iter::once(News::Glass)
                .chain(scheme(result).map(News::Scheme))
                .collect()
        }
        _ => Vec::new(),
    }
}

impl Shoji {
    /// Connects, and connects again whenever ShojiWM comes back.
    pub fn connect(on_news: impl Fn(News) + 'static) -> Self {
        let link = Self::default();
        let Some(path) = socket() else {
            return link;
        };
        let to_ui = ui_channel(on_news);
        let inner = link.0.clone();
        std::thread::Builder::new()
            .name("shojiwm".into())
            .spawn(move || {
                let mut wait = Duration::from_millis(500);
                loop {
                    if let Ok(stream) = UnixStream::connect(&path) {
                        wait = Duration::from_millis(500);
                        listen(stream, &inner, |n| to_ui.send(n));
                        to_ui.send(News::Gone);
                    }
                    std::thread::sleep(wait);
                    wait = (wait * 2).min(Duration::from_secs(60));
                }
            })
            .ok();
        link
    }

    pub fn show(&self, frost: &Frost) {
        let line = request(frost);
        let mut link = self.0.lock().expect("no panics in here");
        if link.request.as_ref() == Some(&line) {
            return;
        }
        if let Some(stream) = &mut link.stream {
            // A socket that is full or gone: the reader notices, connects again and sends it.
            let _ = stream.write_all(line.as_bytes());
        }
        link.request = Some(line);
    }
}

fn listen(stream: UnixStream, link: &Mutex<Link>, tell: impl Fn(News)) {
    let Ok(writer) = stream.try_clone() else {
        return;
    };
    let _ = writer.set_write_timeout(Some(Duration::from_millis(20)));
    {
        let mut link = link.lock().expect("no panics in here");
        let mut writer = writer;
        if let Some(line) = &link.request {
            let _ = writer.write_all(line.as_bytes());
        }
        link.stream = Some(writer);
    }
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else {
            break;
        };
        news(&line).into_iter().for_each(&tell);
    }
    link.lock().expect("no panics in here").stream = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Materials;

    #[test]
    fn asks_in_one_line() {
        let line = request(&Frost {
            width: 294.0,
            radius: 46.0,
            glass: Materials::default().frosted,
            hue: Some(crate::material::VIOLET),
        });
        assert_eq!(line.matches('\n').count(), 1);
        let v: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["method"], "clock.glass");
        assert_eq!(v["params"]["deep"], "#6750a4");
        assert_eq!(v["params"]["width"], 294.0);
    }

    #[test]
    fn understands_answers_and_events_and_nothing_else() {
        let got = news(r##"{"id":1,"result":{"glass":true,"dark":false,"primary":"#6750a4"}}"##);
        assert_eq!(got[0], News::Glass);
        assert!(matches!(got[1], News::Scheme(s) if !s.dark));
        let got = news(r##"{"event":"clock.theme","payload":{"dark":true,"primary":"#a8d8ff"}}"##);
        assert!(matches!(got[..], [News::Scheme(s)] if s.dark));
        assert!(news(r#"{"id":1,"error":"unknown method"}"#).is_empty());
        assert!(news(r#"{"event":"workspaces.changed","payload":{}}"#).is_empty());
        assert!(news("not json").is_empty());
    }
}
