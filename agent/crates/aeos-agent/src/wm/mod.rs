//! Use asynchronous `SetWindowPos` per window. `DeferWindowPos` waits on each
//! window's thread and a single failure can cancel the whole batch.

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
        Arc, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::Duration,
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP},
};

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

/// The manager takes a request to start it. The caller takes it back to cancel it.
type Pending = Arc<Mutex<Option<Ask>>>;
type Answer = std::result::Result<Value, String>;

fn take(pending: &Pending) -> Option<Ask> {
    pending.lock().unwrap_or_else(|e| e.into_inner()).take()
}

enum Command {
    Ask(Pending, Sender<Answer>),
    Key(Action),
    Float(WindowId, Sender<()>),
    Dropped(WindowId),
    ExplorerReturned,
    Reload,
    /// A shortcut is starting an app, or the shell refused to start it.
    Launching(bool),
    /// The app being started already has the focus, so it may not open a window.
    LaunchReusesFocus,
    /// Shows every window, and answers with what went wrong.
    Stop(Sender<std::result::Result<(), String>>),
}

static MANAGER: Mutex<Option<(u32, Sender<Command>)>> = Mutex::new(None);
/// Serializes startup and fallback recovery, when the journal has no running manager.
static LIFECYCLE: Mutex<()> = Mutex::new(());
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

/// If recovery disabled shortcuts, only restore pins and hidden windows.
pub fn start() {
    let (sender, commands) = channel();
    let (started, starting) = channel();
    thread::spawn(move || manager::run(sender, commands, started));
    let _ = starting.recv();
}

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
    let pending = Arc::new(Mutex::new(Some(ask)));
    let posted = post(Command::Ask(pending.clone(), reply))?;
    if !posted && restore {
        return Ok(hidden::released_reply(hidden::recover()?));
    }
    drop(recovery);
    if posted {
        // Recovery stays in line, because hidden windows must come back even if that takes longer.
        let cancel = (!restore).then_some(&pending);
        return Ok(wait_for(&answer, cancel, ANSWER_WAIT)?);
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

/// Cancels a request the manager didn't start in time, so it can't run after the caller gave up.
/// One that has started gets as long again to finish.
fn wait_for(answer: &Receiver<Answer>, cancel: Option<&Pending>, wait: Duration) -> Answer {
    let late = "The window manager didn't answer";
    if let Ok(answer) = answer.recv_timeout(wait) {
        return answer;
    }
    if cancel.is_none_or(|pending| take(pending).is_some()) {
        return Err(late.into());
    }
    answer.recv_timeout(wait).map_err(|_| late)?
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

/// The shell launches apps in the background, so the agent focuses the next new window.
pub fn launching() {
    let _ = post(Command::Launching(true));
}

/// The shell didn't start the app, so a later window keeps its own focus.
pub fn launch_failed() {
    let _ = post(Command::Launching(false));
}

/// Windows reports no focus change when the app reuses the focused window. Only its own windows may take
/// the focus from then on.
pub fn launch_reuses_focus() {
    let _ = post(Command::LaunchReusesFocus);
}

pub fn reload() {
    let _ = post(Command::Reload);
}

pub fn explorer_returned() {
    let _ = post(Command::ExplorerReturned);
}

/// Shows every window, stops managing them, and says what's left. Can run again after Explorer returns.
pub fn release(reason: &str) -> Result<()> {
    let lifecycle = LIFECYCLE.lock().unwrap_or_else(|e| e.into_inner());
    set_off(reason);
    let (reply, done) = channel();
    let is_released = match post(Command::Stop(reply)) {
        Ok(true) => {
            drop(lifecycle);
            matches!(done.recv_timeout(ANSWER_WAIT), Ok(Ok(())))
        }
        _ => false,
    };
    let released = if is_released {
        Ok(())
    } else {
        hidden::recover().and_then(hidden::check_released)
    };
    if let Err(error) = &released {
        set_off(&format!("{reason} Window recovery failed: {error}"));
    }
    crate::active_tracking::unpaused(|| ());
    released
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAIT: Duration = Duration::from_millis(200);

    fn pending() -> Pending {
        Arc::new(Mutex::new(Some(Ask::CycleLayout(1))))
    }

    #[test]
    fn a_request_that_timed_out_never_runs() {
        let (_reply, answer) = channel();
        let request = pending();
        assert!(wait_for(&answer, Some(&request), WAIT).is_err());
        assert!(take(&request).is_none());
        // Recovery has nothing to cancel.
        let recovery = pending();
        assert!(wait_for(&answer, None, WAIT).is_err());
        assert!(take(&recovery).is_some());
    }

    #[test]
    fn a_request_that_started_gets_time_to_finish() {
        let (reply, answer) = channel();
        let request = pending();
        assert!(take(&request).is_some());
        let manager = thread::spawn(move || {
            thread::sleep(WAIT + WAIT / 4);
            let _ = reply.send(Ok(json!({"ok":true})));
        });
        assert!(wait_for(&answer, Some(&request), WAIT).is_ok());
        manager.join().unwrap();
    }
}
