use crate::{Result, catalog, journal::State, keys, log};
use aeos_agent_core::{Banner, Change, Entry, Request, Value};
use serde_json::json;
use std::{
    collections::BTreeMap,
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};
use windows::UI::Notifications::Management::{
    UserNotificationListener, UserNotificationListenerAccessStatus,
};
use windows_registry::{CURRENT_USER, Key, Type};

const CHANGE: Change = Change::NotificationPopups;
const SETTINGS: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const BANNER: &str = "ShowBanner";
const TIMEOUT: Duration = Duration::from_secs(15);
static LAST_READY: Mutex<Option<Instant>> = Mutex::new(None);

type Banners = BTreeMap<String, Banner>;

pub(crate) fn session() -> std::sync::MutexGuard<'static, Option<Instant>> {
    LAST_READY.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn disable(state: &mut State) -> Result<()> {
    let mut ready = session();
    let mut current = State::user()?;
    if current.entries.contains_key(&CHANGE) {
        restore(&mut current)?;
        current.entries.remove(&CHANGE);
        current.save_banners()?;
    }
    state.entries.remove(&CHANGE);
    *ready = None;
    settings_changed();
    Ok(())
}

pub fn enable(state: &mut State) -> Result<()> {
    let _lock = session();
    if state.entries.contains_key(&CHANGE) {
        return Ok(());
    }
    // Setup can run before the shell. Wait for the listener before writing to Windows.
    state.entries.insert(
        CHANGE,
        Entry {
            original: Value::Banners {
                banners: Banners::new(),
            },
            applied: Value::Number(1),
            previous: None,
        },
    );
    state.save_banners()?;
    settings_changed();
    Ok(())
}

// A CLI change can enable banners while the shell has no heartbeat running.
fn settings_changed() {
    if !cfg!(test) {
        thread::spawn(|| {
            let _ = crate::waku::send(&[
                "call".into(),
                "aeos".into(),
                "notificationSettingsChanged".into(),
            ]);
        });
    }
}

fn originals(state: &State) -> Result<&Banners> {
    match &state.entries[&CHANGE].original {
        Value::Banners { banners } => Ok(banners),
        _ => Err("Invalid notification recovery record".into()),
    }
}

fn save(state: &mut State, banners: Banners) -> Result<()> {
    if originals(state)? != &banners {
        state.entries.get_mut(&CHANGE).unwrap().original = Value::Banners { banners };
        state.save_banners()?;
    }
    Ok(())
}

fn setting(key: &Key, name: &str) -> Result<Option<u32>> {
    match catalog::optional(key.get_type(name))? {
        Some(Type::U32) => Ok(Some(key.get_u32(name)?)),
        Some(_) => Err("Unexpected Windows notification setting type".into()),
        None => Ok(None),
    }
}

fn eligible(key: &Key) -> Result<bool> {
    Ok(setting(key, "Enabled")? != Some(0) && setting(key, "ShowInActionCenter")? != Some(0))
}

fn sender(root: &Key, name: &str) -> Result<Option<Key>> {
    if name.contains('\0') || name.split('\\').any(|part| matches!(part, "" | "." | "..")) {
        return Err("Invalid notification sender".into());
    }
    catalog::optional(root.options().read().write().open(name))
}

fn restore_sender(root: &Key, name: &str, original: Option<u32>) -> Result<()> {
    if original == Some(0) {
        return Ok(());
    }
    if let Some(key) = sender(root, name)?
        && setting(&key, BANNER)? == Some(0)
    {
        match original {
            Some(value) => key.set_u32(BANNER, value)?,
            None => key.remove_value(BANNER)?,
        }
    }
    Ok(())
}

fn restore(state: &mut State) -> Result<()> {
    match catalog::optional(CURRENT_USER.open(SETTINGS))? {
        Some(root) => restore_banners(state, &root),
        None => save(state, Banners::new()),
    }
}

fn restore_banners(state: &mut State, root: &Key) -> Result<()> {
    let mut banners = originals(state)?.clone();
    if banners
        .values()
        .all(|entry| *entry == Banner::ChangedOutsideAeos)
    {
        return Ok(());
    }
    banners.retain(|name, entry| match entry {
        Banner::ChangedOutsideAeos => true,
        Banner::Original(original) => restore_sender(root, name, *original).is_err(),
    });
    let failed = banners
        .values()
        .any(|entry| matches!(entry, Banner::Original(_)));
    save(state, banners)?;
    if failed {
        return Err(
            "Some Windows notification banners could not be restored. Retry Disable.".into(),
        );
    }
    Ok(())
}

/// waku's available flag only checks that a source exists. Revocation can return an empty list.
fn listener_access() -> bool {
    UserNotificationListener::Current()
        .and_then(|listener| listener.GetAccessStatus())
        .is_ok_and(|access| access == UserNotificationListenerAccessStatus::Allowed)
}

fn warning(available: bool) -> Option<&'static str> {
    if let Some(reason) = keys::disabled() {
        return Some(reason);
    }
    if CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications")
        .and_then(|key| key.get_u32("ToastEnabled"))
        == Ok(0)
    {
        return Some("Turn on notifications in Windows Settings > System > Notifications.");
    }
    if !available || !listener_access() {
        return Some(
            "Allow notification access in Windows Settings > Privacy & security > Notifications, then reload Aeos.",
        );
    }
    None
}

fn track(previous: Option<&Banner>, current: Option<u32>) -> Banner {
    match previous {
        None => Banner::Original(current),
        Some(entry) if current == Some(0) => entry.clone(),
        Some(_) => Banner::ChangedOutsideAeos,
    }
}

/// Discovers senders from the fixed Windows key. The shell never supplies registry paths.
fn sync(state: &mut State, root: &Key) -> Result<Vec<String>> {
    let mut banners = originals(state)?.clone();
    let mut managed = Vec::new();
    let mut pending = Vec::new();
    let mut senders: Vec<_> = root.keys()?.collect();
    while let Some(name) = senders.pop() {
        let Some(key) = sender(root, &name)? else {
            continue;
        };
        // Path-based app IDs, such as Windows PowerShell's, span several registry keys.
        let remaining = senders.len();
        senders.extend(key.keys()?.map(|child| format!(r"{name}\{child}")));
        if senders.len() != remaining && key.values()?.next().is_none() {
            continue;
        }
        if !eligible(&key)? {
            if let Some(Banner::Original(original)) = banners.get(&name) {
                restore_sender(root, &name, *original)?;
                banners.remove(&name);
            }
            continue;
        }
        let current = setting(&key, BANNER)?;
        let entry = track(banners.get(&name), current);
        if matches!(entry, Banner::Original(_)) {
            if current == Some(0) {
                managed.push(name.clone());
            } else {
                pending.push((name.clone(), current));
            }
        }
        banners.insert(name, entry);
    }
    // Journal the whole batch before suppressing the first banner.
    save(state, banners)?;
    for (name, expected) in pending {
        if let Some(key) = sender(root, &name)?
            && eligible(&key)?
            && setting(&key, BANNER)? == expected
        {
            key.set_u32(BANNER, 0)?;
            if setting(&key, BANNER)? == Some(0) {
                managed.push(name);
            }
        }
    }
    Ok(managed)
}

pub(crate) fn listener(pid: u32) -> Result<bool> {
    let reply = crate::waku::send(&[
        "call".into(),
        "aeos".into(),
        "notificationListener".into(),
        pid.to_string(),
    ])?;
    match reply.as_str() {
        "ready" => Ok(true),
        "unavailable" => Ok(false),
        _ => Err("Only the installed notification listener can change banners.".into()),
    }
}

/// A failure after which Windows shows the banners, so the shell stops its own pop-ups.
fn banners_are_back(error: &str) -> serde_json::Value {
    json!({"ok":false, "error":error, "bannersDisabled":false})
}

pub fn status(request: Request, pid: u32) -> Result<serde_json::Value> {
    let duration = catalog::message_duration_ms()?;
    let received = Instant::now();
    let listening = matches!(request, Request::NotificationListener { .. }) && listener(pid)?;
    let mut ready = session();
    if received.elapsed() >= crate::waku::TIMEOUT || ready.is_some_and(|last| last > received) {
        return Err("Expired notification listener request.".into());
    }
    let was_ready = ready.is_some();
    let mut state = State::user()?;
    let enabled = state.entries.contains_key(&CHANGE);
    let mut managed = Vec::new();
    let mut problem = None;
    if enabled && let Request::NotificationListener { available } = request {
        problem = warning(available && listening);
        if problem.is_none() {
            let root = CURRENT_USER.open(SETTINGS)?;
            match sync(&mut state, &root) {
                Ok(apps) => {
                    if !was_ready {
                        log::basic(
                            "Aeos shows notification pop-ups now, so Windows banners are off",
                        );
                    }
                    *ready = Some(received);
                    managed = apps;
                }
                Err(error) => {
                    *ready = Some(received);
                    log::basic(format!("Notification pop-ups failed: {error}"));
                    restore_banners(&mut state, &root)?;
                    *ready = None;
                    return Ok(banners_are_back(&error.to_string()));
                }
            }
        } else {
            if was_ready && let Some(problem) = problem {
                log::basic(format!("Windows banners are back: {problem}"));
            }
            restore(&mut state)?;
            *ready = None;
        }
    }
    let reply = json!({"ok":true, "enabled":enabled, "durationMs":duration, "warning":problem,
        "bannersDisabled":enabled && ready.is_some(), "managedApps":managed});
    if serde_json::to_vec(&reply)?.len() >= crate::pipe::MAX_ANSWER_BYTES {
        restore(&mut state)?;
        *ready = None;
        return Ok(banners_are_back(
            "Too many notification senders for the Aeos agent.",
        ));
    }
    Ok(reply)
}

/// A crashed shell can't request restoration. Also recovers writes from an earlier agent.
pub fn start() {
    thread::spawn(|| {
        let mut startup = true;
        loop {
            {
                let mut ready = session();
                if ready.map_or(startup, |last| {
                    last.elapsed() >= TIMEOUT || keys::disabled().is_some()
                }) && let Ok(mut state) = State::user()
                    && (!state.entries.contains_key(&CHANGE) || restore(&mut state).is_ok())
                {
                    if ready.is_some() {
                        log::basic("Windows banners are back, because the shell stopped answering");
                    }
                    *ready = None;
                    startup = false;
                }
            }
            thread::sleep(Duration::from_secs(5));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppress_and_restore_isolated_senders_across_restart() -> Result<()> {
        let name = format!("aeos-banner-test-{}", std::process::id());
        let folder = std::env::temp_dir().join(&name);
        std::fs::create_dir(&folder)?;
        let software = CURRENT_USER.open("Software")?;
        assert!(
            software
                .open(&name)
                .is_err_and(|e| catalog::is_not_found(&e))
        );
        let root = software.create(&name)?;
        let load = || State::load_from(folder.join("user.json"), folder.join("machine.json"));
        let mut state = load()?;
        let mut unrelated = load()?;
        enable(&mut state)?;
        unrelated.entries.insert(
            Change::FocusDelay,
            Entry {
                original: Value::Number(0),
                applied: Value::Number(50),
                previous: None,
            },
        );
        unrelated.save()?;
        assert!(load()?.entries.contains_key(&CHANGE));
        let default = root.create("Default")?;
        let off = root.create("Off")?;
        off.set_u32(BANNER, 0)?;
        let silent = root.create("Silent")?;
        silent.set_u32("Enabled", 0)?;
        let history_off = root.create("NoHistory")?;
        history_off.set_u32("ShowInActionCenter", 0)?;
        let mut managed = sync(&mut state, &root)?;
        managed.sort();
        assert_eq!(managed, ["Default", "Off"]);
        assert_eq!(setting(&default, BANNER)?, Some(0));
        assert_eq!(setting(&silent, BANNER)?, None);
        assert_eq!(setting(&history_off, BANNER)?, None);
        let path = r"{folder}\Tools\New.exe";
        let new = root.create(path)?;
        new.set_u32(BANNER, 1)?;
        off.set_u32(BANNER, 1)?;
        let mut state = load()?;
        let managed = sync(&mut state, &root)?;
        assert!(managed.iter().any(|app| app == path));
        assert_eq!(setting(&root.open("{folder}")?, BANNER)?, None);
        assert!(!managed.iter().any(|app| app == "Off"));
        assert_eq!(setting(&new, BANNER)?, Some(0));
        restore_banners(&mut load()?, &root)?;
        assert!(load()?.entries.contains_key(&Change::FocusDelay));
        assert_eq!(setting(&default, BANNER)?, None);
        assert_eq!(setting(&new, BANNER)?, Some(1));
        assert_eq!(setting(&off, BANNER)?, Some(1));
        CURRENT_USER.remove_tree(format!(r"Software\{name}"))?;
        std::fs::remove_file(folder.join("user.json"))?;
        std::fs::remove_dir(folder)?;
        Ok(())
    }

    #[test]
    fn remember_defaults_and_respect_manual_changes() {
        for original in [None, Some(0), Some(1)] {
            let recorded = track(None, original);
            assert_eq!(recorded, Banner::Original(original));
            assert_eq!(track(Some(&recorded), Some(0)), recorded);
            for changed in [None, Some(1)] {
                let external = track(Some(&recorded), changed);
                assert_eq!(external, Banner::ChangedOutsideAeos);
                assert_eq!(track(Some(&external), Some(0)), external);
            }
        }
    }
}
