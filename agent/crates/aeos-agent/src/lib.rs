mod active_tracking;
mod approval;
mod catalog;
mod desktop;
mod dialog;
mod drag;
mod found;
mod frames;
mod identity;
mod incident;
mod journal;
mod keys;
mod lock_screen;
mod log;
mod log_archive;
mod network;
mod notifications;
mod packages;
mod pipe;
mod popup;
mod recovery;
mod replacement;
mod restore;
mod run_dialog;
mod settings;
mod sign_in;
mod status;
mod supervision;
mod supervisor;
mod tasks;
mod waku;
mod wallpaper;
mod wm;
mod wmi;

use aeos_agent_core::{
    Approval, CATALOG, Change, FOCUS_DELAY_MAX_MS, Group, Request, Step, debloat, theme,
};
use serde_json::{Value, json};
use std::{
    error::Error,
    sync::{Mutex, MutexGuard, OnceLock, TryLockError},
    thread,
    time::{Duration, Instant},
};
use windows::Win32::System::Com::{CO_MTA_USAGE_COOKIE, CoIncrementMTAUsage};
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Held while a request changes Windows, so changes run one at a time.
static CHANGING: Mutex<()> = Mutex::new(());
/// Theme the shell sent last, so a theme change turned on later can follow it at once.
static THEME: Mutex<Option<theme::Theme>> = Mutex::new(None);

/// Commit build.ps1 compiled the agent from, so an upgrade can tell which agent is running.
const BUILD: Option<&str> = option_env!("AEOS_COMMIT");

pub use identity::setup_is_running;
pub use log_archive::save as save_logs;
pub use network::internet_address;
pub use pipe::{send, serve, watch};
pub use status::status;
pub use supervisor::{is_agent_supervised, supervise};

/// The program that sent a request.
#[derive(Clone, Copy)]
struct Client {
    pid: u32,
    is_elevated: bool,
}

fn execute(request: Request, client: Client) -> Result<Value> {
    let name = request_name(&request);
    let is_change = changes_windows(&request) || matches!(request, Request::Approve(_));
    let started = Instant::now();
    let result = answer(request, client);
    let entry = || {
        let took = started.elapsed().as_millis();
        format!("Request {name} took {took} ms: {}", outcome(&result))
    };
    if is_change {
        log::basic(entry());
    } else {
        log::detailed(entry);
    }
    result
}

/// The request as aeosctl sends it, without the paths and shortcut names it can hold.
fn request_name(request: &Request) -> String {
    match request {
        Request::PrepareWallpaper { lock_screen, .. } => {
            format!("prepare-wallpaper, lock screen {lock_screen}")
        }
        Request::RecordKey(_) => "record-key".into(),
        request => serde_json::to_string(request).unwrap_or_default(),
    }
}

/// Which changes worked, and why others didn't.
fn outcome(result: &Result<Value>) -> String {
    let reply = match result {
        Ok(reply) => reply,
        Err(error) => return error.to_string(),
    };
    let mut parts = vec![
        match reply["error"].as_str() {
            Some(error) if !error.is_empty() => error,
            _ => "done",
        }
        .to_owned(),
    ];
    for field in ["skipped", "needsApproval"] {
        if let Some(list) = reply[field].as_array().filter(|list| !list.is_empty()) {
            parts.push(format!("{field} {}", json!(list)));
        }
    }
    parts.join(", ")
}

fn changes_windows(request: &Request) -> bool {
    matches!(
        request,
        Request::PrepareWallpaper { .. }
            | Request::ConfirmWallpaper
            | Request::ConfigureSignIn
            | Request::EnableSystemProtection
            | Request::FocusDelay(_)
            | Request::Apply(_)
            | Request::Theme(_)
            | Request::ConfirmedApply(_)
            | Request::Revert(_)
            | Request::ApplyGroup(_)
            | Request::ConfirmedApplyGroup { .. }
            | Request::RevertGroup(_)
            | Request::RevertAll
    )
}

fn answer(request: Request, client: Client) -> Result<Value> {
    match request {
        Request::Notifications | Request::NotificationListener { .. } => {
            join_multithreaded_apartment()?;
            notifications::status(request, client.pid)
        }
        Request::Approve(approvals) => {
            if !client.is_elevated {
                return Err("Run this as administrator".into());
            }
            approval::grant(approvals);
            Ok(json!({"ok":true}))
        }
        Request::Supervise => supervision::attend(client.pid)
            .map(|is_restart| json!({"ok":true, "restarted":is_restart})),
        Request::ExplorerReturned => {
            wm::explorer_returned();
            Ok(json!({"ok":true}))
        }
        Request::Suspend => Ok(suspend()),
        Request::Resume => keys::resume().map(|()| json!({"ok":true})),
        Request::Keys => Ok(keys::status()),
        Request::Reload => Ok(keys::reload()),
        Request::RecordKey(id) => keys::record(&id),
        Request::CheckModifier(modifier) => Ok(keys::check_modifier(modifier)),
        Request::Windows
        | Request::Workspace { .. }
        | Request::SendWindow { .. }
        | Request::ShowWindow(_)
        | Request::CycleLayout(_)
        | Request::RestoreWindows => wm::request(&request),
        Request::RestartKeys => keys::restart(),
        Request::DiagnoseKeys => Ok(keys::diagnostics(true)),
        Request::StopKeyDiagnostics => Ok(keys::diagnostics(false)),
        Request::Config => {
            join_multithreaded_apartment()?;
            Ok(config(journal::State::load()?, catalog::read))
        }
        // The shell needs its radii at sign-in, before a full config query can finish.
        Request::SquareCorners => Ok(json!({"ok":true,"square":frames::square_corners()})),
        request => {
            debug_assert!(changes_windows(&request));
            execute_change(request, client)
        }
    }
}

/// Can run again to retry what failed. Showing hidden windows needs Explorer.
fn suspend() -> Value {
    keys::suspend();
    let error = |result: Result<()>| result.err().map(|error| error.to_string());
    json!({"ok":true, "windows":error(wm::release(keys::RECOVERY)), "banners":error(notifications::release_now())})
}

fn lock_until(changing: &Mutex<()>, deadline: Instant) -> Result<MutexGuard<'_, ()>> {
    loop {
        match changing.try_lock() {
            Ok(guard) => return Ok(guard),
            Err(TryLockError::Poisoned(error)) => return Ok(error.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(20));
            }
            Err(TryLockError::WouldBlock) => {
                return Err(
                    "Aeos is still making another change. Try again when it finishes.".into(),
                );
            }
        }
    }
}

fn execute_change(request: Request, client: Client) -> Result<Value> {
    let deadline = Instant::now() + pipe::CHANGE_WAIT;
    // A Windows password dialog must not block recovery or other Windows changes.
    let setup = if matches!(request, Request::ConfigureSignIn) {
        join_multithreaded_apartment()?;
        Some(sign_in::prompt()?)
    } else {
        None
    };
    let _changing = lock_until(&CHANGING, deadline)?;
    if matches!(request, Request::RevertAll) {
        return Ok(revert_all(
            || {
                let reply = wm::request(&Request::RestoreWindows)?;
                match reply["error"].as_str() {
                    Some(error) => Err(error.into()),
                    None => Ok(()),
                }
            },
            || {
                join_multithreaded_apartment()?;
                let mut changes = Vec::new();
                let mut errors = Vec::new();
                for state in [journal::State::user(), journal::State::machine()] {
                    match state {
                        Ok(state) => changes.extend(state.entries.into_keys()),
                        Err(e) => errors.push(e.to_string()),
                    }
                }
                if changes.iter().any(|c| {
                    matches!(
                        c,
                        Change::Wallpaper | Change::AllDesktopsWallpaper | Change::LockScreen
                    )
                }) {
                    let _ = waku::send(&["call".into(), "aeos".into(), "stopWallpaperSync".into()]);
                }
                let mut reply = undo_changes(changes);
                if !errors.is_empty() {
                    if let Some(message) = reply["error"].as_str().filter(|s| !s.is_empty()) {
                        errors.push(message.to_owned());
                    }
                    reply["ok"] = json!(false);
                    reply["error"] = json!(errors.join("\n"));
                }
                Ok(reply)
            },
        ));
    }
    join_multithreaded_apartment()?;
    match request {
        Request::Revert(change) => {
            let restored = journal::State::for_change(change)?.undo(change)?;
            return Ok(json!({"ok":true,"unchanged":!restored}));
        }
        Request::RevertGroup(group) => return Ok(undo_changes(group_changes(group))),
        Request::EnableSystemProtection => {
            if !client.is_elevated && !approval::is_granted(Approval::SystemProtection) {
                return Ok(needs_approval(&[Approval::SystemProtection]));
            }
            restore::enable_protection()?;
            approval::use_up(Approval::SystemProtection);
            return Ok(json!({"ok":true}));
        }
        _ => {}
    }
    let mut state = journal::State::load()?;
    if !client.is_elevated {
        let missing = missing_approvals(&state, &request);
        if !missing.is_empty() {
            return Ok(needs_approval(&missing));
        }
    }
    match request {
        Request::PrepareWallpaper { path, lock_screen } => {
            let (current, lock_screen_error) = state.prepare_wallpaper(&path, lock_screen)?;
            return Ok(json!({"ok":true,"current":current,"lockScreenError":lock_screen_error}));
        }
        Request::ConfirmWallpaper => state.confirm_wallpaper()?,
        Request::ConfigureSignIn => state.enable_sign_in(setup.ok_or("Sign-in setup canceled")?)?,
        Request::FocusDelay(ms) => {
            if ms > FOCUS_DELAY_MAX_MS {
                return Err(format!("The delay must be 0 to {FOCUS_DELAY_MAX_MS} ms").into());
            }
            let change = Change::FocusDelay;
            let step = aeos_agent_core::set_value(
                catalog::read(change)?,
                aeos_agent_core::Value::Number(ms),
                state.entries.get(&change),
            );
            state.change(change, step)?;
        }
        Request::Apply(change) | Request::ConfirmedApply(change) => {
            let confirmed = matches!(request, Request::ConfirmedApply(_));
            if let Some(reason) = skip_reason(&state, change, confirmed)? {
                return Err(reason.into());
            }
            if let Outcome::Skipped(reason) = apply(&mut state, change)? {
                return Err(reason.into());
            }
        }
        Request::Theme(theme) => {
            if !theme.valid() {
                return Err("Colors must be 0xRRGGBB".into());
            }
            *THEME
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(theme);
            let recorded = CATALOG
                .iter()
                .copied()
                .filter(|change| change.themed() && state.entries.contains_key(change))
                .collect();
            return Ok(results(recorded, |change| sync(&mut state, change, &theme)));
        }
        Request::ApplyGroup(group) => return Ok(apply_group(&mut state, group, &[])),
        Request::ConfirmedApplyGroup { group, removals } => {
            return Ok(apply_group(&mut state, group, &removals));
        }

        _ => unreachable!("Only Windows changes reach execute_change"),
    }
    Ok(json!({"ok":true}))
}

/// `aeosctl` asks Windows for these approvals, then repeats the request.
fn needs_approval(approvals: &[Approval]) -> Value {
    json!({"ok":false,"needsApproval":approvals,
        "error":"Changes for all accounts need an administrator's approval"})
}

fn missing_approvals(state: &journal::State, request: &Request) -> Vec<Approval> {
    let (changes, confirmed) = match request {
        Request::Apply(change) => (vec![*change], vec![]),
        Request::ConfirmedApply(change) => (vec![*change], vec![*change]),
        Request::ApplyGroup(group) => (group_defaults(state, *group), vec![]),
        Request::ConfirmedApplyGroup { group, removals } => {
            (group_defaults(state, *group), removals.clone())
        }
        _ => return vec![],
    };
    approval::missing(changes, |change| {
        let step = || -> Result<Option<Step>> {
            if skip_reason(state, change, confirmed.contains(&change))?.is_some() {
                return Ok(None);
            }
            let recorded = state.entries.get(&change);
            Ok(Some(aeos_agent_core::apply(
                change,
                catalog::read(change)?,
                recorded,
            )))
        };
        // Ask if Windows doesn't say what the change would do.
        step().map_or(true, |step| matches!(step, Some(Step::Apply(_))))
    })
}

fn undo_changes(changes: Vec<Change>) -> Value {
    results(changes, |change| {
        let restored = journal::State::for_change(change)?.undo(change)?;
        Ok(if restored {
            Outcome::Done
        } else {
            Outcome::Unchanged
        })
    })
}

/// The shell uses separate failure fields. The CLI uses the combined `error`.
fn revert_all(
    restore_windows: impl FnOnce() -> Result<()>,
    revert_changes: impl FnOnce() -> Result<Value>,
) -> Value {
    let window_error = restore_windows().err().map(|e| e.to_string());
    let (settings_error, failed) = match revert_changes() {
        Ok(answer) if answer["ok"] == true => (None, json!([])),
        Ok(answer) => (
            answer["error"].as_str().map(str::to_owned),
            answer["failed"].clone(),
        ),
        Err(e) => (Some(e.to_string()), json!([])),
    };
    let error = [
        window_error
            .as_ref()
            .map(|e| format!("Window recovery failed: {e}")),
        settings_error.map(|e| format!("Windows settings recovery failed: {e}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("\n");
    let mut reply = json!({"ok":error.is_empty(),"failed":failed});
    if !error.is_empty() {
        reply["error"] = json!(error);
    }
    if let Some(window_error) = window_error {
        reply["windowError"] = json!(window_error);
    }
    reply
}

/// Joining the multithreaded apartment once covers request threads without their own apartment.
fn join_multithreaded_apartment() -> Result<()> {
    static COOKIE: OnceLock<std::result::Result<isize, String>> = OnceLock::new();
    COOKIE
        .get_or_init(|| {
            unsafe { CoIncrementMTAUsage() }
                .map(|CO_MTA_USAGE_COOKIE(cookie)| cookie as isize)
                .map_err(|e| e.to_string())
        })
        .clone()
        .map(|_| ())
        .map_err(Into::into)
}

/// A setting `read` can't read shows as unavailable, so it doesn't hide the others.
fn config(
    mut state: journal::State,
    read: impl Fn(Change) -> Result<aeos_agent_core::Value>,
) -> Value {
    let found = found::found();
    let mut changes = vec![];
    for &change in CATALOG {
        let current = if change == Change::NotificationPopups {
            Ok(aeos_agent_core::Value::Number(u32::from(
                state.entries.contains_key(&change),
            )))
        } else {
            read(change)
        };
        let (value, unreadable) = match current {
            Ok(value) => (value, None),
            Err(error) => {
                log::basic(format!("Couldn't read {}: {error}", json!(change)));
                (aeos_agent_core::Value::Absent, Some("Unavailable"))
            }
        };
        let recorded = state.recorded(change, &value);
        let unavailable = unreadable
            .or_else(|| sign_in::unavailable(change, recorded.is_some()))
            .or_else(|| debloat::unavailable(change, found, &value, recorded.is_some()));
        let picked = matches!(change, Change::AutomaticSignIn | Change::FocusDelay);
        let mut reply = json!({"change":change,"group":change.group(),
            "windowsKey":aeos_agent_core::keys::is_windows_key(change),
            "allAccounts":change.affects_all_accounts(),
            "confirm":change.needs_confirmation(),
            "restart":change.needs_restart(),
            "inGroupDefault":change.in_group_default(),
            "unavailable":unavailable,
            "recorded":recorded.is_some(),
            "applied":recorded.map_or(!change.themed() && !picked && change.target(&value) == value,
                |entry| entry.applied == value)});
        if let (Change::FocusDelay, aeos_agent_core::Value::Number(ms)) = (change, &value) {
            reply["value"] = json!(ms);
        }
        changes.push(reply);
    }
    json!({"ok":true,"changes":changes,
        "diagnosticDataOff":found::diagnostic_data_can_be_off(),
        "wallpaperRecorded":state.entries.contains_key(&Change::Wallpaper),
        "allDesktopsWallpaperRecorded":state.entries.contains_key(&Change::AllDesktopsWallpaper),
        "lockScreenRecorded":state.entries.contains_key(&Change::LockScreen)})
}

/// What a request did to one change.
#[derive(Debug, PartialEq)]
enum Outcome {
    Done,
    /// Aeos had nothing recorded to restore.
    Unchanged,
    Skipped(&'static str),
}

fn apply(state: &mut journal::State, change: Change) -> Result<Outcome> {
    if change == Change::NotificationPopups {
        return notifications::enable(state).map(|()| Outcome::Done);
    }
    if change == Change::AutomaticSignIn {
        return Err("Use Settings > Windows to set up automatic sign-in".into());
    }
    if change == Change::FocusDelay {
        return Err("Use aeosctl focus-delay to set the delay".into());
    }
    if !CATALOG.contains(&change) {
        return Err("This change cannot be applied as a switch".into());
    }
    if aeos_agent_core::HOOK_CHANGES.contains(&change) {
        keys::check_feature(change)?;
    }
    if let Some(other) = change.excludes() {
        state.undo(other)?;
    }
    let current = catalog::read(change)?;
    let recorded = state.recorded(change, &current);
    let step = aeos_agent_core::apply(change, current, recorded);
    state.change(change, step)?;
    approval::use_up(Approval::Change(change));
    let theme = *THEME
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(theme) = theme
        && change.themed()
    {
        return sync(state, change, &theme);
    }
    Ok(Outcome::Done)
}

/// Gives a recorded theme change the theme's colors. Skips a value changed in Windows.
fn sync(state: &mut journal::State, change: Change, theme: &theme::Theme) -> Result<Outcome> {
    let current = catalog::read(change)?;
    let recorded = state.recorded(change, &current);
    let step = theme::sync(change, theme, current, recorded);
    if step == aeos_agent_core::Step::Conflict {
        return Ok(Outcome::Skipped("Changed outside Aeos"));
    }
    state.change(change, step).map(|()| Outcome::Done)
}

fn skip_reason(
    state: &journal::State,
    change: Change,
    confirmed: bool,
) -> Result<Option<&'static str>> {
    if change == Change::NotificationPopups {
        return Ok(None);
    }
    if change.needs_confirmation() && !confirmed {
        return Ok(Some("Confirm removal with --confirm-removal"));
    }
    let recorded = state.entries.contains_key(&change);
    if let Some(reason) = sign_in::unavailable(change, recorded) {
        return Ok(Some(reason));
    }
    Ok(debloat::unavailable(
        change,
        found::found(),
        &catalog::read(change)?,
        recorded,
    ))
}

fn apply_group(state: &mut journal::State, group: Group, removals: &[Change]) -> Value {
    results(group_defaults(state, group), |change| {
        let reason = skip_reason(state, change, removals.contains(&change));
        apply_available(change, reason, || apply(state, change))
    })
}

fn apply_available(
    change: Change,
    reason: Result<Option<&'static str>>,
    write: impl FnOnce() -> Result<Outcome>,
) -> Result<Outcome> {
    match reason {
        Ok(Some(reason)) => Ok(Outcome::Skipped(reason)),
        Ok(None) => write(),
        Err(error) => {
            log::basic(format!("Couldn't read {}: {error}", json!(change)));
            Ok(Outcome::Skipped("Unavailable"))
        }
    }
}

/// The changes that turning on the whole group applies.
fn group_defaults(state: &journal::State, group: Group) -> Vec<Change> {
    let win = keys::modifier() == aeos_agent_core::keys::Modifier::Win;
    let keep_ctrl = state.entries.contains_key(&Change::CapsCtrl);
    group_changes(group)
        .into_iter()
        .filter(|change| change.in_group_default())
        .filter(|change| !keep_ctrl || *change != Change::CapsEscape)
        .filter(|change| win || !aeos_agent_core::keys::is_windows_key(*change))
        .collect()
}

fn group_changes(group: Group) -> Vec<Change> {
    CATALOG
        .iter()
        .copied()
        .filter(|change| change.group() == Some(group))
        .collect()
}

/// Attempt every change, even after a failure.
fn results(changes: Vec<Change>, mut step: impl FnMut(Change) -> Result<Outcome>) -> Value {
    let (mut done, mut skipped, mut failed) = (vec![], vec![], vec![]);
    for change in changes {
        match step(change) {
            Ok(Outcome::Done) => done.push(json!(change)),
            Ok(Outcome::Unchanged) => {}
            Ok(Outcome::Skipped(reason)) => skipped.push(json!({"change":change,"reason":reason})),
            Err(e) => failed.push(json!({"change":change,"error":e.to_string()})),
        }
    }
    let error = failed
        .iter()
        .map(|f| {
            format!(
                "{}: {}",
                f["change"].as_str().unwrap_or("?"),
                f["error"].as_str().unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    json!({"ok":failed.is_empty(),"error":error,"done":done,"skipped":skipped,"failed":failed})
}

pub fn offline_revert() -> Result<Value> {
    if !identity::elevated() {
        return Err("Run offline recovery as administrator".into());
    }
    let _lock = identity::single_instance()?;
    let client = Client {
        pid: std::process::id(),
        is_elevated: true,
    };
    execute(Request::RevertAll, client)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn revert_all_attempts_window_recovery_first_and_reports_both_failures() {
        for windows_failed in [false, true] {
            let attempted_windows = Cell::new(false);
            let reply = revert_all(
                || {
                    attempted_windows.set(true);
                    if windows_failed {
                        return Err("window journal unreadable".into());
                    }
                    Ok(())
                },
                || {
                    assert!(attempted_windows.get());
                    Err("changes journal unreadable".into())
                },
            );
            let error = reply["error"].as_str().unwrap();
            assert_eq!(reply["ok"], false);
            assert!(error.contains("Windows settings recovery failed: changes journal unreadable"));
            assert_eq!(
                error.contains("Window recovery failed: window journal unreadable"),
                windows_failed
            );
            assert_eq!(reply["windowError"].is_string(), windows_failed);
        }
    }

    #[test]
    fn a_change_waits_for_another_one_until_its_client_gives_up() -> Result<()> {
        let changing = Mutex::new(());
        let other = changing.lock().unwrap();
        assert!(lock_until(&changing, Instant::now()).is_err());
        thread::scope(|scope| {
            let waiting = scope
                .spawn(|| lock_until(&changing, Instant::now() + Duration::from_secs(10)).is_ok());
            thread::sleep(Duration::from_millis(50));
            assert!(!waiting.is_finished());
            drop(other);
            assert!(waiting.join().unwrap());
        });
        Ok(())
    }

    #[test]
    fn revert_all_lists_each_failed_change() {
        let reply = revert_all(
            || Ok(()),
            || {
                Ok(results(
                    vec![Change::EdgeArrange, Change::Animations],
                    |change| match change {
                        Change::EdgeArrange => Err("Windows did not retain the change".into()),
                        _ => Ok(Outcome::Done),
                    },
                ))
            },
        );
        assert_eq!(
            reply,
            json!({
                "ok": false,
                "failed": [{"change":"edge-arrange","error":"Windows did not retain the change"}],
                "error": "Windows settings recovery failed: edge-arrange: Windows did not retain the change"
            })
        );
        let done = revert_all(|| Ok(()), || Ok(results(vec![], |_| Ok(Outcome::Done))));
        assert_eq!(done, json!({"ok":true,"failed":[]}));
    }

    fn empty_state() -> Result<journal::State> {
        let missing = std::env::temp_dir().join("aeos-no-journal");
        journal::State::load_from(missing.clone(), missing)
    }

    #[test]
    fn logged_requests_leave_out_paths_and_shortcut_names() {
        let wallpaper = Request::PrepareWallpaper {
            path: r"C:\Users\me\private.png".into(),
            lock_screen: true,
        };
        assert_eq!(
            request_name(&wallpaper),
            "prepare-wallpaper, lock screen true"
        );
        let shortcut = Request::RecordKey("signal".into());
        assert_eq!(request_name(&shortcut), "record-key");
        assert_eq!(
            request_name(&Request::Apply(Change::Recall)),
            r#"{"apply":"recall"}"#
        );
        let failed = json!({"ok":false,"error":"recall: Access denied",
            "skipped":[{"change":"copilot-app","reason":"Not installed"}]});
        assert_eq!(
            outcome(&Ok(failed)),
            r#"recall: Access denied, skipped [{"change":"copilot-app","reason":"Not installed"}]"#
        );
        assert_eq!(outcome(&Ok(json!({"ok":true,"error":""}))), "done");
    }

    #[test]
    fn a_setting_that_cannot_be_read_does_not_hide_the_others() -> Result<()> {
        let reply = config(empty_state()?, |change| match change {
            Change::AeroShake => Err("Unexpected registry value type".into()),
            _ => Ok(aeos_agent_core::Value::Absent),
        });
        let changes = reply["changes"].as_array().unwrap();
        assert_eq!(changes.len(), CATALOG.len());
        let shown = |name: &str| {
            let change = changes.iter().find(|change| change["change"] == name);
            change.unwrap()["unavailable"].clone()
        };
        assert_eq!(shown("aero-shake"), "Unavailable");
        assert_eq!(shown("snap-assist"), Value::Null);
        Ok(())
    }

    #[test]
    fn applying_a_group_skips_unreadable_rows_but_reports_write_failures() {
        use Change::{AeroShake, EdgeArrange, SnapAssist};
        let reply = results(vec![AeroShake, EdgeArrange, SnapAssist], |change| {
            let reason = if change == AeroShake {
                Err("Unexpected registry value type".into())
            } else {
                Ok(None)
            };
            apply_available(change, reason, || match change {
                SnapAssist => Ok(Outcome::Done),
                EdgeArrange => Err("Access denied".into()),
                _ => panic!("attempted to write an unreadable setting"),
            })
        });
        assert_eq!(reply["done"], json!(["snap-assist"]));
        assert_eq!(
            reply["skipped"],
            json!([{"change":"aero-shake","reason":"Unavailable"}])
        );
        assert_eq!(
            reply["failed"],
            json!([{"change":"edge-arrange","error":"Access denied"}])
        );
        assert_eq!(reply["ok"], false);
    }

    #[test]
    fn an_unreadable_accent_leaves_other_records_available() -> Result<()> {
        use aeos_agent_core::{Entry, Value as Setting};
        for count in [5, 6] {
            let mut state = empty_state()?;
            let value = Setting::Accent {
                palette: vec![],
                dwords: vec![Some(0); count],
            };
            state.entries.insert(
                Change::AccentColor,
                Entry {
                    original: value.clone(),
                    applied: value,
                    previous: None,
                },
            );
            state.entries.insert(
                Change::NotificationPopups,
                Entry {
                    original: Setting::Banners {
                        banners: Default::default(),
                    },
                    applied: Setting::Number(1),
                    previous: None,
                },
            );
            let reply = config(state, |change| match change {
                Change::AccentColor => Err("Access denied".into()),
                _ => Ok(Setting::Absent),
            });
            let rows = reply["changes"].as_array().unwrap();
            assert!(
                rows.iter()
                    .any(|row| row["change"] == "accent-color"
                        && row["unavailable"] == "Unavailable")
            );
            assert!(
                rows.iter()
                    .any(|row| row["change"] == "notification-popups" && row["applied"] == true)
            );
        }
        Ok(())
    }

    #[test]
    fn a_revert_without_a_record_changes_nothing() -> Result<()> {
        assert!(!empty_state()?.undo(Change::EdgeArrange)?);
        let changes = vec![Change::EdgeArrange, Change::Animations];
        let reply = results(changes, |change| {
            Ok(if change == Change::Animations {
                Outcome::Unchanged
            } else {
                Outcome::Done
            })
        });
        assert_eq!(reply["done"], json!(["edge-arrange"]));
        assert_eq!(reply["skipped"], json!([]));
        Ok(())
    }
}
