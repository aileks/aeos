mod active_tracking;
mod catalog;
mod drag;
mod found;
mod frames;
mod identity;
mod journal;
mod keys;
mod lock_screen;
mod notifications;
mod packages;
mod pipe;
mod restore;
mod settings;
mod sign_in;
mod waku;
mod wallpaper;
mod wm;

use aeos_agent_core::{CATALOG, Change, FOCUS_DELAY_MAX_MS, Group, Request, debloat, theme};
use serde_json::{Value, json};
use std::{
    error::Error,
    sync::{Mutex, OnceLock},
};
use windows::Win32::System::Com::{CO_MTA_USAGE_COOKIE, CoIncrementMTAUsage};
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Held while a request changes Windows, so changes run one at a time.
static CHANGING: Mutex<()> = Mutex::new(());
/// Theme the shell sent last, so a theme change turned on later can follow it at once.
static THEME: Mutex<Option<theme::Theme>> = Mutex::new(None);

pub use pipe::{send, serve};

fn execute(request: Request, client: Option<u32>) -> Result<Value> {
    match request {
        Request::Notifications | Request::NotificationListener { .. } => {
            join_multithreaded_apartment()?;
            notifications::status(request, client)
        }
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
        Request::Status => {
            join_multithreaded_apartment()?;
            status(&journal::State::load()?)
        }
        // The shell needs its radii at sign-in, before a full status query can finish.
        Request::SquareCorners => Ok(json!({"ok":true,"square":frames::square_corners()})),
        request @ (Request::PrepareWallpaper { .. }
        | Request::ConfirmWallpaper
        | Request::ConfigureSignIn
        | Request::FocusDelay(_)
        | Request::Apply(_)
        | Request::Theme(_)
        | Request::ConfirmedApply(_)
        | Request::Revert(_)
        | Request::ApplyGroup(_)
        | Request::ConfirmedApplyGroup { .. }
        | Request::RevertGroup(_)
        | Request::RevertAll) => execute_change(request),
    }
}

fn execute_change(request: Request) -> Result<Value> {
    // A Windows password dialog must not block recovery or other Windows changes.
    let setup = if matches!(request, Request::ConfigureSignIn) {
        join_multithreaded_apartment()?;
        Some(sign_in::prompt()?)
    } else {
        None
    };
    let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    if matches!(request, Request::RevertAll) {
        return Ok(revert_all(
            || wm::request(&Request::RestoreWindows).map(|_| ()),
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
            journal::State::for_change(change)?.undo(change)?;
            return Ok(json!({"ok":true}));
        }
        Request::RevertGroup(group) => return Ok(undo_changes(group_changes(group))),
        _ => {}
    }
    let mut state = journal::State::load()?;
    match request {
        Request::PrepareWallpaper { path, lock_screen } => {
            let current = state.prepare_wallpaper(&path, lock_screen)?;
            return Ok(json!({"ok":true,"current":current}));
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
        Request::Apply(change) => apply(&mut state, change, false)?,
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
        Request::ConfirmedApply(change) => apply(&mut state, change, true)?,

        Request::ApplyGroup(group) => return Ok(apply_group(&mut state, group, &[])),
        Request::ConfirmedApplyGroup { group, removals } => {
            return Ok(apply_group(&mut state, group, &removals));
        }

        _ => unreachable!("Only Windows changes reach execute_change"),
    }
    Ok(json!({"ok":true}))
}

fn undo_changes(changes: Vec<Change>) -> Value {
    results(changes, |change| {
        journal::State::for_change(change)?
            .undo(change)
            .map(|()| None)
    })
}

/// Lists each failed Windows change in `failed` and a window recovery failure in `windowError`, so
/// the shell can name them. `error` holds both as text for the CLI.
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

/// WinRT and WMI need COM. Joining the process-wide multithreaded apartment once covers every
/// request thread that hasn't chosen its own.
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

fn status(state: &journal::State) -> Result<Value> {
    let found = found::found();
    let mut changes = vec![];
    for &change in CATALOG {
        let recorded = state.entries.get(&change);
        let current = if change == Change::NotificationPopups {
            Ok(aeos_agent_core::Value::Number(u32::from(
                recorded.is_some(),
            )))
        } else {
            catalog::read(change)
        };
        let (value, unreadable) = match current {
            Ok(value) => (value, None),
            Err(_) if change.group() == Some(Group::SignIn) => {
                (aeos_agent_core::Value::Absent, Some("Unavailable"))
            }
            Err(error) => return Err(error),
        };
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
            // A theme change is on while recorded. Its target comes from the theme.
            "applied":recorded.map_or(!change.themed() && !picked && change.target(&value) == value,
                |entry| entry.applied == value)});
        if let (Change::FocusDelay, aeos_agent_core::Value::Number(ms)) = (change, &value) {
            reply["value"] = json!(ms);
        }
        changes.push(reply);
    }
    Ok(json!({"ok":true,"changes":changes,
        "diagnosticDataOff":found::diagnostic_data_can_be_off(),
        "wallpaperRecorded":state.entries.contains_key(&Change::Wallpaper),
        "allDesktopsWallpaperRecorded":state.entries.contains_key(&Change::AllDesktopsWallpaper),
        "lockScreenRecorded":state.entries.contains_key(&Change::LockScreen)}))
}

fn apply(state: &mut journal::State, change: Change, confirmed: bool) -> Result<()> {
    if change == Change::NotificationPopups {
        return notifications::enable(state);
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
    if let Some(reason) = skip_reason(state, change, confirmed)? {
        return Err(reason.into());
    }
    if aeos_agent_core::HOOK_CHANGES.contains(&change) {
        keys::check_feature(change)?;
    }
    if let Some(other) = change.excludes() {
        state.undo(other)?;
    }
    let step = aeos_agent_core::apply(change, catalog::read(change)?, state.entries.get(&change));
    state.change(change, step)?;
    let theme = *THEME
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    match theme {
        Some(theme) if change.themed() => sync(state, change, &theme).map(|_| ()),
        _ => Ok(()),
    }
}

/// Gives a recorded theme change the theme's colors. Skips a value changed in Windows.
fn sync(
    state: &mut journal::State,
    change: Change,
    theme: &theme::Theme,
) -> Result<Option<&'static str>> {
    let step = theme::sync(
        change,
        theme,
        catalog::read(change)?,
        state.entries.get(&change),
    );
    if step == aeos_agent_core::Step::Conflict {
        return Ok(Some("Changed outside Aeos"));
    }
    state.change(change, step).map(|()| None)
}

/// Why a change in a request is left alone: missing here, or a removal the user didn't confirm.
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

/// Applies a group's default changes. Only the listed removals count as confirmed.
fn apply_group(state: &mut journal::State, group: Group, removals: &[Change]) -> Value {
    let win = keys::modifier() == aeos_agent_core::keys::Modifier::Win;
    let keep_ctrl = state.entries.contains_key(&Change::CapsCtrl);
    let defaults = group_changes(group)
        .into_iter()
        .filter(|change| change.in_group_default())
        .filter(|change| !keep_ctrl || *change != Change::CapsEscape)
        .filter(|change| win || !aeos_agent_core::keys::is_windows_key(*change))
        .collect();
    results(defaults, |change| {
        let confirmed = removals.contains(&change);
        match skip_reason(state, change, confirmed)? {
            Some(reason) => Ok(Some(reason)),
            None => apply(state, change, confirmed).map(|()| None),
        }
    })
}

fn group_changes(group: Group) -> Vec<Change> {
    CATALOG
        .iter()
        .copied()
        .filter(|change| change.group() == Some(group))
        .collect()
}

/// Runs every step, so one failure doesn't stop the rest. Reports each change as done, skipped with
/// a reason, or failed.
fn results(
    changes: Vec<Change>,
    mut step: impl FnMut(Change) -> Result<Option<&'static str>>,
) -> Value {
    let (mut done, mut skipped, mut failed) = (vec![], vec![], vec![]);
    for change in changes {
        match step(change) {
            Ok(None) => done.push(json!(change)),
            Ok(Some(reason)) => skipped.push(json!({"change":change,"reason":reason})),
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
    execute(Request::RevertAll, None)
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
    fn revert_all_lists_each_failed_change() {
        let reply = revert_all(
            || Ok(()),
            || {
                Ok(results(
                    vec![Change::EdgeArrange, Change::Animations],
                    |change| match change {
                        Change::EdgeArrange => Err("Windows did not retain the change".into()),
                        _ => Ok(None),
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
        let done = revert_all(|| Ok(()), || Ok(results(vec![], |_| Ok(None))));
        assert_eq!(done, json!({"ok":true,"failed":[]}));
    }
}
