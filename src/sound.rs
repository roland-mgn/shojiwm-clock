//! The sounds of alarms and timers. The six that come with the clock are worked out here, from what
//! drops of water, struck glass and bowls do, and played by the player of PipeWire. Files are played by
//! the first program that can.

use crate::alarms::{SOUNDS, Sound};
use std::f32::consts::TAU;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

const RATE: usize = 48_000;
/// Each lasts at most this long, in seconds, and rings again after `EVERY`, in milliseconds.
const LONG: f32 = 3.1;
pub const EVERY: u64 = 3200;
/// The one that timers ring with.
pub const TIMER: Sound = Sound::Made(4);

/// A tone from `start`, in seconds: its pitch at first and at the end of the glide, how long that
/// takes, how fast it dies away, how loud it is and how long it takes to come in.
struct Tone {
    start: f32,
    from: f32,
    to: f32,
    glide: f32,
    decay: f32,
    loud: f32,
    attack: f32,
}

fn add(out: &mut [f32], t: &Tone) {
    let mut turn = 0.0_f32;
    let first = (t.start * RATE as f32) as usize;
    for (n, s) in out.iter_mut().skip(first).enumerate() {
        let at = n as f32 / RATE as f32;
        let level = (at / t.attack).min(1.0) * (-at * t.decay).exp();
        if at > t.attack && level < 1e-5 {
            break;
        }
        let pitch = t.from * (t.to / t.from).powf((at / t.glide).min(1.0));
        turn = (turn + pitch / RATE as f32).fract();
        *s += (turn * TAU).sin() * level * t.loud;
    }
}

/// A drop that falls into water: the bubble it takes along rings higher as it comes up.
fn drip(out: &mut [f32], start: f32, pitch: f32, loud: f32) {
    let tone = |from: f32, to: f32, glide: f32, decay: f32, loud: f32, start: f32| Tone {
        start, from, to, glide, decay, loud, attack: 0.002,
    };
    add(out, &tone(pitch * 2.1, pitch * 1.7, 0.02, 160.0, loud * 0.3, start));
    add(out, &tone(pitch, pitch * 2.3, 0.13, 22.0, loud, start + 0.018));
    add(out, &tone(pitch * 1.52, pitch * 2.9, 0.09, 40.0, loud * 0.35, start + 0.045));
}

/// Something that is struck and rings on. Of each of its partials: how many times higher it is, how
/// loud, and how much faster it dies away. Each is two that are a little apart, so that it shimmers.
fn strike(out: &mut [f32], start: f32, pitch: f32, decay: f32, loud: f32, parts: &[(f32, f32, f32)], attack: f32) {
    for (ratio, level, faster) in parts {
        for (off, share) in [(0.0, 0.62), (1.3 + ratio * 0.4, 0.38)] {
            let f = pitch * ratio + off;
            let loud = loud * level * share;
            add(out, &Tone { start, from: f, to: f, glide: 1.0, decay: decay * faster, loud, attack });
        }
    }
}

const GLASS: [(f32, f32, f32); 4] = [(1.0, 1.0, 1.0), (2.32, 0.42, 1.7), (4.25, 0.2, 2.8), (6.63, 0.09, 4.5)];
const TUBE: [(f32, f32, f32); 3] = [(1.0, 1.0, 1.0), (2.76, 0.3, 2.4), (5.4, 0.12, 4.6)];
const BOWL: [(f32, f32, f32); 5] =
    [(0.5, 0.35, 0.7), (1.0, 1.0, 1.0), (2.71, 0.5, 1.5), (5.15, 0.22, 2.6), (8.2, 0.07, 4.5)];

/// A wave that comes in and runs out: soft noise that gets brighter on its way up.
fn wave(out: &mut [f32], start: f32, long: f32, loud: f32) {
    let mut seed = 0x2f6e_2b1d_u32;
    let (mut a, mut b) = (0.0_f32, 0.0_f32);
    let first = (start * RATE as f32) as usize;
    for (n, s) in out.iter_mut().skip(first).take((long * RATE as f32) as usize).enumerate() {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
        let at = n as f32 / (long * RATE as f32);
        let level = (at * std::f32::consts::PI).sin().powi(2);
        let open = (TAU * (240.0 + 1500.0 * level) / RATE as f32).min(1.0);
        a += (noise - a) * open;
        b += (a - b) * open;
        *s += b * level * loud;
    }
}

/// The small room that it sounds in.
fn room(dry: &[f32], much: f32) -> Vec<f32> {
    let mut wet = vec![0.0; dry.len()];
    for (delay, back) in [(1687, 0.78), (1933, 0.76), (2251, 0.74), (2473, 0.72)] {
        let (mut line, mut dull) = (vec![0.0_f32; delay], 0.0);
        for (n, s) in dry.iter().enumerate() {
            let old = line[n % delay];
            dull += (old - dull) * 0.45;
            line[n % delay] = s + dull * back;
            wet[n] += old * 0.25;
        }
    }
    for delay in [241, 733] {
        let mut line = vec![0.0_f32; delay];
        for (n, s) in wet.iter_mut().enumerate() {
            let old = line[n % delay];
            let new = *s + old * 0.5;
            line[n % delay] = new;
            *s = old - new * 0.5;
        }
    }
    dry.iter().zip(wet).map(|(d, w)| d + w * much).collect()
}

/// One of `SOUNDS`, from -1 to 1.
fn made(which: usize) -> Vec<f32> {
    let mut o = vec![0.0; (LONG * RATE as f32) as usize];
    let much = match which {
        0 => {
            drip(&mut o, 0.0, 620.0, 1.0);
            drip(&mut o, 0.34, 760.0, 0.75);
            drip(&mut o, 0.80, 540.0, 1.0);
            drip(&mut o, 1.62, 690.0, 0.5);
            0.9
        }
        1 => {
            strike(&mut o, 0.0, 1046.5, 2.6, 1.0, &GLASS, 0.002);
            strike(&mut o, 0.42, 1568.0, 2.8, 0.7, &GLASS, 0.002);
            0.5
        }
        2 => {
            strike(&mut o, 0.0, 440.0, 1.5, 1.0, &BOWL, 0.006);
            0.4
        }
        3 => {
            wave(&mut o, 0.0, 1.9, 1.6);
            wave(&mut o, 1.05, 1.9, 1.2);
            strike(&mut o, 0.25, 392.0, 1.6, 0.45, &TUBE[..1], 0.35);
            strike(&mut o, 1.25, 523.25, 1.6, 0.45, &TUBE[..1], 0.35);
            0.6
        }
        4 => {
            for (n, pitch) in [783.99, 987.77, 1174.66].into_iter().enumerate() {
                strike(&mut o, n as f32 * 0.2, pitch, 2.4, 0.8, &TUBE, 0.003);
            }
            0.5
        }
        _ => {
            for (start, pitch) in [(0.0, 659.25), (0.22, 659.25), (0.44, 880.0), (1.2, 659.25), (1.42, 659.25), (1.64, 880.0)] {
                strike(&mut o, start, pitch, 13.0, 1.0, &[(1.0, 1.0, 1.0), (2.0, 0.35, 1.3), (3.0, 0.14, 1.6)], 0.008);
            }
            0.25
        }
    };
    let mut o = room(&o, much);
    let most = o.iter().fold(0.001_f32, |m, s| m.max(s.abs()));
    let (count, end) = (o.len(), 0.25 * RATE as f32);
    for (n, s) in o.iter_mut().enumerate() {
        // It is silent before the next one starts.
        *s *= 0.8 / most * ((count - 1 - n) as f32 / end).min(1.0);
    }
    o
}

fn wav(samples: &[f32]) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut w = Vec::with_capacity(size as usize + 44);
    w.extend(b"RIFF");
    w.extend((36 + size).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16_u32.to_le_bytes());
    w.extend(1_u16.to_le_bytes());
    w.extend(1_u16.to_le_bytes());
    w.extend((RATE as u32).to_le_bytes());
    w.extend((RATE as u32 * 2).to_le_bytes());
    w.extend(2_u16.to_le_bytes());
    w.extend(16_u16.to_le_bytes());
    w.extend(b"data");
    w.extend(size.to_le_bytes());
    for s in samples {
        w.extend(((s.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    w
}

/// Where one of them is as a file, which is written the first time it is needed since the last login.
fn file(which: usize) -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let name = format!("{}-{}.wav", SOUNDS[which].to_lowercase(), env!("CARGO_PKG_VERSION"));
    let path = dir.join("shojiwm-clock").join(name);
    if !path.exists() {
        std::fs::create_dir_all(path.parent()?).ok()?;
        let new = path.with_extension(format!("{}", std::process::id()));
        std::fs::write(&new, wav(&made(which))).ok()?;
        std::fs::rename(&new, &path).ok()?;
    }
    Some(path)
}

/// What can play a file, the best first, and what each is told before its name. The players of the
/// sound servers don't know every kind of file.
const PLAYERS: [(&str, &[&str]); 5] = [
    ("pw-play", &[]),
    ("paplay", &[]),
    ("aplay", &["-q"]),
    ("mpv", &["--no-video", "--no-terminal", "--no-config"]),
    ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet"]),
];

fn players(name: &str) -> &'static [(&'static str, &'static [&'static str])] {
    let kind = name.rsplit('.').next().unwrap_or_default().to_lowercase();
    match &kind[..] {
        "wav" => &PLAYERS,
        "flac" | "ogg" | "oga" | "opus" | "mp3" => {
            // mpv knows them all, whatever the sound server was built with.
            const ANY: [(&str, &[&str]); 4] = [PLAYERS[3], PLAYERS[4], PLAYERS[0], PLAYERS[1]];
            &ANY
        }
        _ => &PLAYERS[3..],
    }
}

/// A sound that plays until it ends or this is dropped.
pub struct Playing(Child);

impl Playing {
    /// Plays it once. A file that is gone gives way to the first of the six.
    pub fn start(sound: &Sound) -> Option<Self> {
        let path = match sound {
            Sound::File(path) if PathBuf::from(path).is_file() => PathBuf::from(path),
            Sound::File(_) => file(0)?,
            Sound::Made(which) => file(*which)?,
        };
        let quiet = Stdio::null;
        let name = path.to_string_lossy().into_owned();
        players(&name).iter().find_map(|(player, say)| {
            let mut c = Command::new(player);
            c.args(*say).arg(&path).stdin(quiet()).stdout(quiet()).stderr(quiet());
            c.spawn().ok().map(Self)
        })
    }

    pub fn is_over(&mut self) -> bool {
        !matches!(self.0.try_wait(), Ok(None))
    }
}

impl Drop for Playing {
    fn drop(&mut self) {
        // It may have ended by itself, which is fine.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_sound_is_heard_and_ends_before_the_next_one() {
        for (n, name) in SOUNDS.iter().enumerate() {
            let s = made(n);
            assert!((s.len() as f32) < EVERY as f32 / 1000.0 * RATE as f32);
            let most = s.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
            assert!((0.5..=0.81).contains(&most), "{name} gets as loud as {most}");
            let loud = |part: &[f32]| (part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32).sqrt();
            assert!(loud(&s[..RATE * 2]) > 0.02, "{name} is too quiet");
            assert!(loud(&s[s.len() - RATE / 50..]) < 0.01, "{name} is cut off");
            assert!(s.iter().all(|s| s.is_finite()));
        }
    }

    #[test]
    fn writes_what_players_can_read() {
        let w = wav(&[0.0, 1.0, -1.0]);
        assert_eq!((&w[..4], &w[8..12], w.len()), (&b"RIFF"[..], &b"WAVE"[..], 50));
        assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
    }
}
