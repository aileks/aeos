//! Window manager: workspaces and tiling on its own thread. Follows window events through
//! `SetWinEventHook`, hides hidden workspaces' windows by cloaking, and places tiles with
//! `SetWindowPos`. Layout and workspace logic live in `aeos-agent-core`. This module applies it to
//! live windows.
//!
//! `DeferWindowPos` isn't used: it moves windows as one batch that fails when one window does, and
//! waits on each window's thread. Each window gets an asynchronous `SetWindowPos`, as in waku's
//! tiler, so a hung window can't stall the others.

mod cloak;
mod hidden;
mod manager;
mod pins;
pub(crate) mod platform;

use crate::Result;
use aeos_agent_core::{Request, keys::Action, workspaces::WindowId};
use serde_json::{Value, json};
use std::{
    sync::{
        Mutex,
        mpsc::{Sender, channel},
    },
    thread,
    time::Duration,
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP},
};

/// Wakes the window manager thread to read its commands and events.
const WAKE: u32 = WM_APP + 1;
const ANSWER_WAIT: Duration = Duration::from_secs(5);

enum Ask {
    Snapshot,
    Workspace {
        monitor: i64,
        number: u8,
    },
    Send {
        window: WindowId,
        number: u8,
        monitor: Option<i64>,
    },
    Show(WindowId),
    CycleLayout(i64),
    Restore,
}

enum Command {
    Ask(Ask, Sender<std::result::Result<Value, String>>),
    Key(Action),
    /// Super+drag floats a window before moving it.
    Float(WindowId, Sender<()>),
    /// Super+drag released a window.
    Dropped(WindowId),
    Reload,
    /// A shortcut is starting an app, or the shell refused to start it.
    Launching(bool),
    /// Recovery: show every window and stop managing them.
    Stop(Sender<()>),
}

/// Running window manager's thread and command queue.
static MANAGER: Mutex<Option<(u32, Sender<Command>)>> = Mutex::new(None);
/// Serializes startup and fallback recovery, when the journal has no running manager.
static LIFECYCLE: Mutex<()> = Mutex::new(());
/// Why the window manager isn't running.
static OFF_REASON: Mutex<Option<String>> = Mutex::new(None);

fn post(command: Command) -> Result<bool> {
    let manager = MANAGER.lock().unwrap_or_else(|e| e.into_inner());
    let Some((thread, sender)) = manager.as_ref() else {
        return Ok(false);
    };
    sender
        .send(command)
        .map_err(|_| "The window manager isn't accepting commands")?;
    unsafe { PostThreadMessageW(*thread, WAKE, WPARAM(0), LPARAM(0)) }?;
    Ok(true)
}

fn set_off(reason: &str) {
    *OFF_REASON.lock().unwrap_or_else(|e| e.into_inner()) = Some(reason.to_owned());
}

/// Starts the window manager, unless recovery or the crash guard turned Aeos's keys off for this
/// sign-in. Then it only releases pins and shows windows an earlier run left hidden.
pub fn start() {
    let (sender, commands) = channel();
    let (started, starting) = channel();
    thread::spawn(move || manager::run(sender, commands, started));
    let _ = starting.recv();
}

/// Answers the shell's window requests.
pub fn request(request: &Request) -> Result<Value> {
    let ask = match *request {
        Request::Windows => Ask::Snapshot,
        Request::Workspace { monitor, number } => Ask::Workspace { monitor, number },
        Request::SendWindow {
            window,
            number,
            monitor,
        } => Ask::Send {
            window,
            number,
            monitor,
        },
        Request::ShowWindow(window) => Ask::Show(window),
        Request::CycleLayout(monitor) => Ask::CycleLayout(monitor),
        Request::RestoreWindows => Ask::Restore,
        _ => return Err("Not a window request".into()),
    };
    let restore = matches!(ask, Ask::Restore);
    let snapshot = matches!(ask, Ask::Snapshot);
    let (reply, answer) = channel();
    let recovery = restore.then(|| LIFECYCLE.lock().unwrap_or_else(|e| e.into_inner()));
    let posted = post(Command::Ask(ask, reply))?;
    if !posted && restore {
        hidden::recover()?;
        return Ok(json!({"ok":true}));
    }
    drop(recovery);
    if posted {
        return Ok(answer
            .recv_timeout(ANSWER_WAIT)
            .map_err(|_| "The window manager didn't answer")??);
    }
    let reason = OFF_REASON
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_else(|| "Workspaces aren't running.".into());
    if snapshot {
        return Ok(json!({"ok":true, "active":false, "reason":reason, "monitors":[]}));
    }
    Err(reason.into())
}

pub fn key(action: Action) {
    let _ = post(Command::Key(action));
}

/// Floats a window and waits briefly, so it no longer takes a tile when a drag moves it.
pub fn float(window: HWND) {
    let (reply, done) = channel();
    if matches!(post(Command::Float(platform::id(window), reply)), Ok(true)) {
        let _ = done.recv_timeout(Duration::from_secs(1));
    }
}

pub fn dropped(window: HWND) {
    let _ = post(Command::Dropped(platform::id(window)));
}

/// Gives the next new window the focus. The shell starts apps from the background, so Windows
/// refuses them the foreground.
pub fn launching() {
    let _ = post(Command::Launching(true));
}

/// The shell didn't start the app, so a later window keeps its own focus.
pub fn launch_failed() {
    let _ = post(Command::Launching(false));
}

/// Rereads the tiling settings.
pub fn reload() {
    let _ = post(Command::Reload);
}

/// Shows every window and stops managing them, for recovery and the crash guard.
pub fn stop(reason: &str) {
    let lifecycle = LIFECYCLE.lock().unwrap_or_else(|e| e.into_inner());
    set_off(reason);
    let (reply, done) = channel();
    match post(Command::Stop(reply)) {
        Ok(true) => {
            drop(lifecycle);
            let _ = done.recv_timeout(ANSWER_WAIT);
        }
        Ok(false) => {
            if let Err(error) = hidden::recover() {
                set_off(&format!("{reason} Window recovery failed: {error}"));
            }
        }
        Err(_) => {}
    }
    crate::active_tracking::unpaused(|| ());
}
