//! The helper that rings while the window is closed: the same program, started at login as
//! `shojiwm-clock --ringer`, without a window or anything of the graphics card. It sleeps until the next
//! alarm or timer, and then starts the program once more, as `--ring`, which rings (`ring.rs`).
//! The computer isn't woken for it: what came while it slept is shown when it wakes up.

use crate::alarms::{self, Alarm};
use crate::store;
use crate::timers::{self, State, Timer};
use jiff::tz::TimeZone;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::fs::inotify;
use rustix::time::{
    Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create, timerfd_settime,
};
use std::os::fd::OwnedFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// When something should ring next, or since when it should.
fn next(alarms: &[Alarm], timers: &[Timer], zone: &TimeZone) -> Option<i64> {
    let ends = timers.iter().filter_map(|t| match t.state {
        State::Runs(at) | State::Over(at) => Some(at),
        _ => None,
    });
    alarms.iter().filter_map(|a| a.next(zone)).chain(ends).min()
}

/// The program, also after a new version took its place.
fn program() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?;
    let name = path.to_str()?;
    Some(PathBuf::from(name.strip_suffix(" (deleted)").unwrap_or(name)))
}

fn runtime() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from)
}

/// The screen that is there. The helper starts before there is one, so it isn't told which.
fn display() -> Option<String> {
    if let Ok(name) = std::env::var("WAYLAND_DISPLAY") {
        return Some(name);
    }
    let mut all: Vec<_> = std::fs::read_dir(runtime())
        .ok()?
        .flatten()
        .filter_map(|f| {
            let name = f.file_name().into_string().ok()?;
            let is = name.starts_with("wayland-") && !name.ends_with(".lock");
            // One that nobody listens at was left behind.
            let is = is && std::os::unix::net::UnixStream::connect(f.path()).is_ok();
            is.then_some((f.metadata().ok()?.modified().ok()?, name))
        })
        .collect();
    all.sort();
    all.pop().map(|a| a.1)
}

/// Tells of changes to what is kept and of those to the time zone. They are there from the start, so
/// that nothing is missed between reading the files and waiting.
struct Watches(OwnedFd, OwnedFd);

impl Watches {
    fn new(state: &Path) -> std::io::Result<Self> {
        Ok(Self(store::changes(state)?, store::changes(Path::new("/etc"))?))
    }

    /// Forgets what they told. Whether the time zone changed.
    fn heard(&self) -> bool {
        let mut buffer = [std::mem::MaybeUninit::uninit(); 4096];
        let mut files = inotify::Reader::new(&self.0, &mut buffer);
        while files.next().is_ok() {}
        let mut buffer = [std::mem::MaybeUninit::uninit(); 4096];
        let mut names = inotify::Reader::new(&self.1, &mut buffer);
        let mut moved = false;
        while let Ok(event) = names.next() {
            moved |= event.file_name().is_some_and(|n| matches!(n.to_bytes(), b"localtime" | b"timezone"));
        }
        moved
    }
}

/// Waits until that moment, or until something changes.
fn wait(until: Option<i64>, watches: &Watches) -> std::io::Result<()> {
    let timer = timerfd_create(TimerfdClockId::Realtime, TimerfdFlags::CLOEXEC)?;
    if let Some(at) = until {
        let at = at.max(1);
        let value = Timespec { tv_sec: at / 1000, tv_nsec: at % 1000 * 1_000_000 };
        let once = Itimerspec { it_interval: Timespec { tv_sec: 0, tv_nsec: 0 }, it_value: value };
        // A clock that is set goes on with the wait, which then may be over or longer.
        timerfd_settime(&timer, TimerfdTimerFlags::ABSTIME | TimerfdTimerFlags::CANCEL_ON_SET, &once)?;
    }
    let mut fds = [&timer, &watches.0, &watches.1].map(|f| PollFd::new(f, PollFlags::IN));
    // At the least once in a while: a file that others keep elsewhere isn't seen.
    let most = Timespec { tv_sec: 3600, tv_nsec: 0 };
    match poll(&mut fds, Some(&most)) {
        Ok(_) | Err(rustix::io::Errno::INTR) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// Runs the helper until it is stopped.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let state = store::folder().ok_or("there is no home to keep alarms in")?;
    std::fs::create_dir_all(&state)?;
    let dir = runtime().join("shojiwm-clock");
    std::fs::create_dir_all(&dir)?;
    let lock = std::fs::File::create(dir.join("ringer.lock"))?;
    if lock.try_lock().is_err() {
        // One is enough.
        return Ok(());
    }
    let program = program().ok_or("the program is gone")?;
    let watches = Watches::new(&state)?;
    let mut again = Duration::from_secs(2);
    loop {
        if watches.heard() {
            // The time zone is read once, so it starts over.
            return Err(Command::new(&program).arg("--ringer").exec().into());
        }
        let zone = crate::time::here();
        let at = next(&alarms::load(), &timers::load(), &zone);
        if at.is_none_or(|at| at > timers::now()) {
            wait(at, &watches)?;
            again = Duration::from_secs(2);
            continue;
        }
        let start = Instant::now();
        let mut ring = Command::new(&program);
        ring.arg("--ring");
        if let Some(name) = display() {
            ring.env("WAYLAND_DISPLAY", name);
        }
        let shown = ring.status().is_ok_and(|s| s.success());
        // Without a desktop there is nothing to show it on yet.
        if !shown || start.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(again);
            again = (again * 2).min(Duration::from_secs(20));
        }
    }
}

const UNIT: &str = "shojiwm-clock-ringer.service";

fn unit(program: &Path) -> Option<String> {
    let built = program.metadata().ok()?.modified().ok()?;
    let built = built.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let program = program.to_str()?.replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%").replace('$', "$$");
    Some(format!(
        "# Written by shojiwm-clock when its window opens. `systemctl --user disable --now {UNIT}`\n\
         # turns it off, and it stays off.\n\
         # Built {built}\n\
         [Unit]\n\
         Description=Rings the alarms and timers of the clock\n\n\
         [Service]\n\
         ExecStart=\"{program}\" --ringer\n\
         Restart=on-failure\n\
         RestartSec=5\n\n\
         [Install]\n\
         WantedBy=default.target\n"
    ))
}

/// Has systemd start the helper now and at each login, also after the program was built again. One
/// that was disabled stays so.
fn install() -> Option<()> {
    let program = program()?;
    let text = unit(&program)?;
    let systemctl = |say: &[&str]| {
        let out = Command::new("systemctl").arg("--user").args(say).output();
        out.is_ok_and(|o| o.status.success())
    };
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    let file = config.join("systemd/user").join(UNIT);
    let old = std::fs::read_to_string(&file).ok();
    if old.as_ref() != Some(&text) {
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&file, &text).ok()?;
        systemctl(&["daemon-reload"]);
        if old.is_none() {
            systemctl(&["enable", UNIT]);
        }
    }
    // Where no systemd runs, it goes on until somebody stops it.
    if !systemctl(&["show-environment"]) {
        Command::new(program).arg("--ringer").process_group(0).spawn().ok()?;
        return Some(());
    }
    if !systemctl(&["is-enabled", "--quiet", UNIT]) {
        return Some(());
    }
    systemctl(&[if old.as_ref() == Some(&text) { "start" } else { "restart" }, UNIT]);
    Some(())
}

/// Sees to the helper in the background, as the window opens.
pub fn see_to_it() {
    // Not while the clock stands still for a picture, nor for a build that is only tried: the helper
    // would then be that one.
    let off = std::env::var("SHOJIWM_CLOCK_HELPER").is_ok_and(|v| v == "off");
    if !off && std::env::var_os("SHOJIWM_CLOCK_NOW").is_none() {
        let _ = std::thread::Builder::new().name("helper".into()).spawn(install);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_one_is_the_first_of_all() {
        let zone = TimeZone::UTC;
        let minute = 60_000;
        let mut a = Alarm::new(1, "Tea".into(), 10, 0);
        let mut t = Timer::new(1, 300, 0);
        assert_eq!(next(&[], &[], &zone), None);
        assert_eq!(next(&[a.clone()], &[t.clone()], &zone), Some(5 * minute));
        t.press(minute);
        assert_eq!(next(&[a.clone()], &[t.clone()], &zone), Some(10 * minute));
        // One that nobody stopped still rings, and one that is off doesn't.
        t.state = State::Over(7 * minute);
        assert_eq!(next(&[a.clone()], &[t], &zone), Some(7 * minute));
        a.turn(false, 0);
        assert_eq!(next(&[a.clone()], &[], &zone), None);
        a.turn(true, 0);
        a.snooze(10 * minute);
        assert_eq!(next(&[a], &[], &zone), Some(19 * minute));
    }

    #[test]
    fn the_unit_names_the_program() {
        let dir = std::env::temp_dir().join(format!("shojiwm clock 100% {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("clock");
        std::fs::write(&program, "").unwrap();
        let unit = unit(&program).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(unit.contains("shojiwm clock 100%% "), "{unit}");
        assert!(unit.lines().any(|l| l.starts_with("ExecStart=\"/") && l.ends_with("clock\" --ringer")));
    }

    #[test]
    fn waits_for_a_moment_or_a_change() {
        let dir = std::env::temp_dir().join(format!("shojiwm-clock-wait-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let watches = Watches::new(&dir).unwrap();
        let start = Instant::now();
        wait(Some(timers::now() + 150), &watches).unwrap();
        assert!((100..2000).contains(&start.elapsed().as_millis()));
        let file = dir.join("alarms.json");
        let late = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            std::fs::write(file, "[]").unwrap();
        });
        wait(Some(timers::now() + 60_000), &watches).unwrap();
        assert!(start.elapsed().as_secs() < 10);
        assert!(!watches.heard());
        late.join().unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }
}
