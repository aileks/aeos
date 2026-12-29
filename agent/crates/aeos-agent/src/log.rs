//! The agent's log, and the supervisor's. It sits beside waku's in the user's profile, where any program the user runs can put a
//! link in place of a file or folder. So the thread that writes for the agent gives up administrator rights first.

use crate::{Result, identity};
use serde::Deserialize;
use std::{
    fmt::Display,
    fs::{self, OpenOptions},
    io::Write,
    iter, panic,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicU8, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};
use windows::Win32::System::{
    SystemInformation::GetLocalTime,
    Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION},
};

/// waku 0.13.4 rotates its log at the same size and keeps as many old copies.
const MAX_BYTES: u64 = 5 * 1024 * 1024;
const OLD_COPIES: u32 = 3;
const FLUSH_WAIT: Duration = Duration::from_secs(1);

/// What INSTALL.md says each level records. Keep them in sync.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Disabled,
    #[default]
    Basic,
    Detailed,
}

enum Message {
    Line(String),
    Flush(Sender<()>),
}

static LEVEL: AtomicU8 = AtomicU8::new(Level::Disabled as u8);
static WRITER: OnceLock<Sender<Message>> = OnceLock::new();

/// Where waku and the agent keep their logs.
pub fn folder() -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var("LOCALAPPDATA")?).join(r"aeos\logs"))
}

pub fn start(level: Level, file: &'static str) {
    let Ok(folder) = folder() else {
        return;
    };
    let (writer, messages) = channel();
    if WRITER.set(writer).is_err() {
        return;
    }
    LEVEL.store(level as u8, Ordering::Relaxed);
    thread::spawn(move || {
        if identity::elevated() && identity::give_up_elevation().is_err() {
            LEVEL.store(Level::Disabled as u8, Ordering::Relaxed);
            return;
        }
        write_messages(&folder.join(file), &messages);
    });
    panic::set_hook(Box::new(|info| {
        basic(format!("A thread stopped: {info}"));
        let (reply, flushed) = channel();
        if send(Message::Flush(reply)) {
            let _ = flushed.recv_timeout(FLUSH_WAIT);
        }
    }));
}

pub fn use_level(level: Level) {
    if WRITER.get().is_none() || LEVEL.load(Ordering::Relaxed) == level as u8 {
        return;
    }
    basic(format!("Logging changes to {level:?}"));
    LEVEL.store(level as u8, Ordering::Relaxed);
    basic(format!("Logging changed to {level:?}"));
}

fn is_on(level: Level) -> bool {
    LEVEL.load(Ordering::Relaxed) >= level as u8
}

fn send(message: Message) -> bool {
    WRITER
        .get()
        .is_some_and(|writer| writer.send(message).is_ok())
}

/// For starts, errors, and changes. Leave out window titles, app names, and what the user typed.
pub fn basic(text: impl Display) {
    if is_on(Level::Basic) {
        send(Message::Line(line(&now(), &text.to_string())));
    }
}

/// For requests, shortcuts, and window moves. App names are fine here, window titles aren't.
pub fn detailed(text: impl FnOnce() -> String) {
    if is_on(Level::Detailed) {
        send(Message::Line(line(&now(), &text())));
    }
}

/// Collect milliseconds for a detailed entry without logging between Windows calls.
pub fn timed<T>(operation: impl FnOnce() -> T) -> (T, u128) {
    let start = is_on(Level::Detailed).then(Instant::now);
    let result = operation();
    (result, start.map_or(0, |t| t.elapsed().as_millis()))
}

/// Keeps each entry on one line.
fn line(time: &str, text: &str) -> String {
    let parts: Vec<_> = text.lines().map(str::trim).collect();
    format!("{time} {}\n", parts.join(" | "))
}

/// Local time with its UTC offset, as in waku's log.
fn now() -> String {
    let mut zone = TIME_ZONE_INFORMATION::default();
    const DAYLIGHT: u32 = 2;
    let (time, season) = unsafe { (GetLocalTime(), GetTimeZoneInformation(&mut zone)) };
    let bias = zone.Bias
        + if season == DAYLIGHT {
            zone.DaylightBias
        } else {
            zone.StandardBias
        };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}{}{:02}:{:02}",
        time.wYear,
        time.wMonth,
        time.wDay,
        time.wHour,
        time.wMinute,
        time.wSecond,
        time.wMilliseconds,
        if bias > 0 { '-' } else { '+' },
        bias.abs() / 60,
        bias.abs() % 60
    )
}

/// Opens the file for each batch, so the user can delete the logs while the agent runs.
fn write_messages(path: &Path, messages: &Receiver<Message>) {
    for first in messages {
        let mut lines = String::new();
        let mut waiting = vec![];
        for message in iter::once(first).chain(messages.try_iter()) {
            match message {
                Message::Line(line) => lines.push_str(&line),
                Message::Flush(reply) => waiting.push(reply),
            }
        }
        let _ = append(path, &lines, MAX_BYTES);
        for reply in waiting {
            let _ = reply.send(());
        }
    }
}

fn append(path: &Path, lines: &str, limit: u64) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    if fs::metadata(path).is_ok_and(|file| file.len() >= limit) {
        let copy = |number| PathBuf::from(format!("{}.{number}", path.display()));
        for number in (1..OLD_COPIES).rev() {
            let _ = fs::rename(copy(number), copy(number + 1));
        }
        fs::rename(path, copy(1))?;
    }
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;
    Ok(file.write_all(lines.as_bytes())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_log_moves_aside_and_only_three_old_copies_stay() -> Result<()> {
        let folder = std::env::temp_dir().join(format!("aeos-log-{}", std::process::id()));
        let path = folder.join(r"logs\agent.log");
        for number in 1..=6 {
            append(&path, &format!("{number}\n"), 2)?;
        }
        let read = |name: &str| fs::read_to_string(folder.join("logs").join(name));
        let kept = ["agent.log", "agent.log.1", "agent.log.2", "agent.log.3"].map(read);
        let count = fs::read_dir(folder.join("logs"))?.count();
        fs::remove_dir_all(&folder)?;
        assert_eq!(kept.map(|text| text.unwrap()), ["6\n", "5\n", "4\n", "3\n"]);
        assert_eq!(count, 4);
        Ok(())
    }

    #[test]
    fn the_writer_acts_without_administrator_rights() -> Result<()> {
        let path = std::env::temp_dir().join(format!("aeos-log-rights-{}", std::process::id()));
        let (sender, messages) = channel();
        sender.send(Message::Line(line("now", "first\r\n  second\n")))?;
        drop(sender);
        let log = path.clone();
        let is_elevated = thread::spawn(move || {
            identity::give_up_elevation().map_err(|e| e.to_string())?;
            write_messages(&log, &messages);
            Ok::<_, String>(identity::elevated())
        })
        .join()
        .unwrap()?;
        let text = fs::read_to_string(&path)?;
        fs::remove_file(path)?;
        assert!(!is_elevated);
        assert_eq!(text, "now first | second\n");
        Ok(())
    }

    #[test]
    fn times_match_the_format_of_wakus_log() {
        let time = now();
        let shape: String = time
            .chars()
            .map(|c| if c.is_ascii_digit() { '0' } else { c })
            .collect();
        assert!(
            [
                "0000-00-00T00:00:00.000-00:00",
                "0000-00-00T00:00:00.000+00:00"
            ]
            .contains(&shape.as_str())
        );
    }
}
