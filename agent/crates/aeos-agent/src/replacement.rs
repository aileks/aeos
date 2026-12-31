//! Moves the desktop from Explorer to Aeos and back within one session. Only development builds accept the
//! commands for it so far. Folder windows stay open, because Windows 11 build 26300 gives each one its own
//! Explorer process.

use crate::{Result, desktop, identity, journal, log, supervision, waku};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

/// Every published build leaves the commands out, refuses requests for them, and brings Explorer back if a
/// development build left Aeos with the desktop.
pub(crate) fn is_available() -> bool {
    option_env!("AEOS_CHANNEL") == Some("dev")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Desktop {
    #[default]
    Explorer,
    Aeos,
}

/// What a restarted supervisor needs to know. Saved before each change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    session: i64,
    owner: Desktop,
    /// The switch that is running.
    pending: Option<Desktop>,
    /// Whether the taskbar was on auto-hide before Aeos. waku forgets this once it stops hiding the taskbar.
    was_auto_hidden: Option<bool>,
}

#[derive(Debug, PartialEq, Eq)]
enum Resumed {
    Explorer,
    Aeos,
    /// A switch stopped halfway, so there may be no desktop.
    Interrupted,
}

/// Aeos has the desktop, and a missing Explorer is expected.
static IS_ACTIVE: AtomicBool = AtomicBool::new(false);
static IS_CANCELED: AtomicBool = AtomicBool::new(false);
/// Another process shows the desktop now, and the supervisor has to follow that one.
static HAS_TAKEN: AtomicBool = AtomicBool::new(false);
/// Work areas that the bar has to reserve again beside Explorer.
static RETURNED: Mutex<Option<Vec<[i32; 4]>>> = Mutex::new(None);
/// Why the last switch failed, until the pop-up can say so.
static FAILURE: Mutex<Option<String>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn is_active() -> bool {
    IS_ACTIVE.load(Ordering::SeqCst)
}

/// Anything else that has to run doesn't wait for the rest of a switch.
pub(crate) fn cancel() {
    IS_CANCELED.store(true, Ordering::SeqCst);
}

/// Call before others can see that a switch is running, so none of their cancellations get lost.
pub(crate) fn allow() {
    IS_CANCELED.store(false, Ordering::SeqCst);
}

pub(crate) fn is_canceled() -> bool {
    IS_CANCELED.load(Ordering::SeqCst)
}

pub(crate) fn has_just_taken() -> bool {
    HAS_TAKEN.swap(false, Ordering::SeqCst)
}

pub(crate) fn take_returned() -> Option<Vec<[i32; 4]>> {
    lock(&RETURNED).take()
}

pub(crate) fn fail(problem: String) {
    *lock(&FAILURE) = Some(problem);
}

pub(crate) fn take_failure() -> Option<String> {
    lock(&FAILURE).take()
}

fn path() -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var("LOCALAPPDATA")?).join(r"aeos\desktop.json"))
}

fn save(owner: Desktop, pending: Option<Desktop>) -> Result<()> {
    let record = Record {
        session: identity::logon_time()?,
        owner,
        pending,
        was_auto_hidden: supervision::was_auto_hidden(),
    };
    journal::write(&path()?, &record)
}

/// Explorer has the desktop again, or whoever calls this brings it back.
pub(crate) fn forget() {
    IS_ACTIVE.store(false, Ordering::SeqCst);
    let clear = || -> Result<()> {
        let path = path()?;
        if path.try_exists()? {
            journal::write(&path, &Record::default())?;
        }
        Ok(())
    };
    if let Err(error) = clear() {
        log::basic(format!("Couldn't clear the desktop record: {error}"));
    }
}

/// Explorer's own desktop settles every question. Without it, only a finished switch explains why.
fn resumed(record: Record, session: i64, has_explorer: bool) -> Resumed {
    if has_explorer || record.session != session || record == Record::default() {
        return Resumed::Explorer;
    }
    match (record.owner, record.pending) {
        (Desktop::Aeos, None) => Resumed::Aeos,
        (Desktop::Explorer, None) => Resumed::Explorer,
        (_, Some(_)) => Resumed::Interrupted,
    }
}

/// Continues where the last supervisor of this session stopped.
pub(crate) fn resume() {
    let load = || -> Result<Resumed> {
        let record: Record = journal::read(&path()?)?;
        let has_explorer = desktop::process().is_some();
        let resumed = resumed(record, identity::logon_time()?, has_explorer);
        if resumed != Resumed::Explorer {
            supervision::remember_auto_hidden(record.was_auto_hidden);
        }
        Ok(resumed)
    };
    let resumed = load().unwrap_or_else(|error| {
        log::basic(format!("Couldn't read the desktop record: {error}"));
        Resumed::Explorer
    });
    match resumed {
        Resumed::Explorer => forget(),
        Resumed::Aeos if is_available() => {
            log::basic("Aeos still has the desktop");
            IS_ACTIVE.store(true, Ordering::SeqCst);
        }
        Resumed::Aeos | Resumed::Interrupted => {
            log::basic(format!("Returning the desktop to Explorer: {resumed:?}"));
            if let Err(error) = return_to_explorer(desktop::work_areas()) {
                log::basic(format!("Couldn't return to Explorer: {error}"));
            }
        }
    }
}

fn ensure_allowed() -> Result<()> {
    if is_canceled() {
        return Err("The switch was canceled.".into());
    }
    if identity::maintenance_is_running() {
        return Err("Setup is still running.".into());
    }
    Ok(())
}

/// Waits until ending Explorer can't interrupt anything, however long that takes. `notify` gets each new reason.
pub(crate) fn wait_for_explorer(mut notify: impl FnMut(&'static str)) -> Result<()> {
    const PAUSE: Duration = Duration::from_millis(500);
    let mut last = None;
    while !is_active() {
        ensure_allowed()?;
        let activity = desktop::activity()?;
        let Some(reason) = activity else {
            break;
        };
        if last != activity {
            log::basic(format!("The desktop switch is waiting: {reason}"));
            notify(reason);
            last = activity;
        }
        thread::sleep(PAUSE);
    }
    Ok(())
}

fn taskbar(command: &str) -> Result<()> {
    waku::send(&["taskbar".into(), command.into()]).map(drop)
}

/// Ends Explorer's desktop. Returns false if Explorer got busy again, and then nothing has changed. On an error,
/// Explorer is back or the supervisor brings it back.
pub(crate) fn take() -> Result<bool> {
    if is_active() {
        return Ok(true);
    }
    if !desktop::is_ready() {
        return Err("Windows Explorer isn't showing the desktop.".into());
    }
    ensure_allowed()?;
    save(Desktop::Explorer, Some(Desktop::Aeos))?;
    log::basic("Moving the desktop to Aeos");
    let areas = desktop::work_areas();
    let has_left = leave_explorer(&areas);
    if matches!(has_left, Ok(true)) {
        log::basic("Aeos has the desktop");
    } else if let Err(error) = return_to_explorer(areas) {
        log::basic(format!("Couldn't return to Explorer: {error}"));
    }
    has_left
}

fn leave_explorer(areas: &[[i32; 4]]) -> Result<bool> {
    // Explorer keeps auto-hide for the next time it starts, and nothing can change it without Explorer.
    let was_auto_hidden = supervision::was_auto_hidden();
    // waku looks for the taskbar every second while it hides it, and each look freezes the shell without Explorer.
    taskbar("show")?;
    desktop::wait_for_auto_hide(was_auto_hidden)?;
    // Something can have started since the first look.
    if !desktop::settles() {
        return Ok(false);
    }
    ensure_allowed()?;
    desktop::end_explorer()?;
    if let Some(is_on) = was_auto_hidden {
        desktop::save_auto_hide(is_on)?;
    }
    desktop::start_runtime()?;
    desktop::set_work_areas(areas)?;
    save(Desktop::Aeos, None)?;
    IS_ACTIVE.store(true, Ordering::SeqCst);
    // Only the last of several quick switches matters.
    take_returned();
    HAS_TAKEN.store(true, Ordering::SeqCst);
    Ok(true)
}

/// Gives the desktop back to Explorer and leaves Aeos running beside it.
pub(crate) fn give_back() -> Result<()> {
    if !is_active() {
        return Ok(());
    }
    // A failed save must not keep Explorer away.
    if let Err(error) = save(Desktop::Aeos, Some(Desktop::Explorer)) {
        log::basic(format!("Couldn't save the desktop record: {error}"));
    }
    log::basic("Moving the desktop to Explorer");
    return_to_explorer(desktop::work_areas())
}

/// The supervisor finishes the bar and workspaces if Explorer was gone.
fn return_to_explorer(areas: Vec<[i32; 4]>) -> Result<()> {
    let was_gone = is_active() || !desktop::is_ready();
    if !desktop::is_ready() {
        desktop::start_explorer()?;
        desktop::wait_until_ready()?;
    }
    if let Err(error) = desktop::restore_auto_hide(supervision::was_auto_hidden()) {
        log::basic(error);
    }
    if let Err(error) = taskbar("hide") {
        log::basic(format!("waku didn't hide the taskbar: {error}"));
    }
    HAS_TAKEN.store(false, Ordering::SeqCst);
    if was_gone {
        *lock(&RETURNED) = Some(areas);
    }
    forget();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_finished_switch_in_this_session_explains_a_missing_explorer() {
        let record = |owner, pending| Record {
            session: 7,
            owner,
            pending,
            was_auto_hidden: Some(false),
        };
        let finished = record(Desktop::Aeos, None);
        assert_eq!(resumed(finished, 7, false), Resumed::Aeos);
        assert_eq!(resumed(finished, 7, true), Resumed::Explorer);
        assert_eq!(resumed(finished, 8, false), Resumed::Explorer);
        for halfway in [
            record(Desktop::Explorer, Some(Desktop::Aeos)),
            record(Desktop::Aeos, Some(Desktop::Explorer)),
        ] {
            assert_eq!(resumed(halfway, 7, false), Resumed::Interrupted);
            assert_eq!(resumed(halfway, 7, true), Resumed::Explorer);
        }
        assert_eq!(resumed(Record::default(), 0, false), Resumed::Explorer);
    }

    #[test]
    fn published_builds_do_not_offer_the_switch() {
        // Tests build without a channel, like any build that tools/build.ps1 didn't mark.
        assert!(!is_available());
    }
}
