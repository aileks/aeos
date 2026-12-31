use crate::{Result, catalog, desktop, identity::Owned, journal::State, keys, log};
use aeos_agent_core::{Banner, Change, Entry, Request, Value};
use serde_json::json;
use std::{
    collections::BTreeMap,
    sync::{Condvar, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};
use windows::{
    UI::Notifications::Management::{
        UserNotificationListener, UserNotificationListenerAccessStatus,
    },
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0},
        System::{
            Registry::{
                HKEY, REG_NOTIFY_CHANGE_LAST_SET, REG_NOTIFY_CHANGE_NAME, RegNotifyChangeKeyValue,
            },
            Threading::{CreateEventW, INFINITE, WaitForSingleObject},
        },
    },
};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE, Type};

const CHANGE: Change = Change::NotificationPopups;
const SETTINGS: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const BANNER: &str = "ShowBanner";
const PUSH_NOTIFICATIONS: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";
/// Undocumented. On build 26300, Windows writes the notification access setting here.
const ACCESS: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userNotificationListener";
/// How long the shell gets to answer or reconnect.
const TIMEOUT: Duration = Duration::from_secs(15);
const REPORT_AFTER: Duration = Duration::from_secs(2);
/// Windows shows a new app's first banner. The shell must see that message before it takes the app
/// over, or it would show the message again.
const SETTLE: Duration = Duration::from_secs(1);

type Banners = BTreeMap<String, Banner>;

pub(crate) struct Session {
    /// Aeos may have turned banners off. True at first, because an earlier agent may have.
    suppressed: bool,
    /// When the shell last asked for a check.
    answered: Option<Instant>,
}

static SESSION: Mutex<Session> = Mutex::new(Session {
    suppressed: true,
    answered: None,
});
static ANSWERED: Condvar = Condvar::new();

pub(crate) fn session() -> MutexGuard<'static, Session> {
    SESSION.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn disable(state: &mut State) -> Result<()> {
    let mut session = session();
    let mut current = State::user()?;
    if current.entries.contains_key(&CHANGE) {
        restore(&mut current)?;
        current.entries.remove(&CHANGE);
        current.save_banners()?;
    }
    state.entries.remove(&CHANGE);
    session.suppressed = false;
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

pub(crate) fn settings_changed() {
    if !cfg!(test) {
        thread::spawn(tell_shell);
    }
}

/// Asks the connected shell to check again. Until then, it stops its pop-ups if Windows shows the banners.
fn request_check() -> Result<()> {
    let suppressed = session().suppressed;
    crate::pipe::tell_shell(&json!({"changed":true, "bannersDisabled":suppressed}))
}

fn tell_shell() {
    if request_check().is_err() {
        // A shell that isn't connected connects now.
        let _ = crate::waku::send(&[
            "call".into(),
            "aeos".into(),
            "notificationSettingsChanged".into(),
        ]);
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
        .open(PUSH_NOTIFICATIONS)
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
fn senders(root: &Key) -> Result<Vec<(String, Key)>> {
    let mut found = Vec::new();
    let mut names: Vec<_> = root.keys()?.collect();
    while let Some(name) = names.pop() {
        let Some(key) = sender(root, &name)? else {
            continue;
        };
        // Path-based app IDs, such as Windows PowerShell's, span several registry keys.
        let remaining = names.len();
        names.extend(key.keys()?.map(|child| format!(r"{name}\{child}")));
        if names.len() == remaining || key.values()?.next().is_some() {
            found.push((name, key));
        }
    }
    Ok(found)
}

fn sync(state: &mut State, root: &Key) -> Result<Vec<String>> {
    let mut banners = originals(state)?.clone();
    let mut managed = Vec::new();
    let mut pending = Vec::new();
    for (name, key) in senders(root)? {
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
    let available = match request {
        Request::NotificationListener { available } => Some(listener(pid)? && available),
        _ => None,
    };
    let mut session = session();
    if available.is_some() {
        if received.elapsed() >= crate::waku::TIMEOUT
            || session.answered.is_some_and(|last| last > received)
        {
            return Err("Expired notification listener request.".into());
        }
        session.answered = Some(received);
        ANSWERED.notify_all();
    }
    let mut state = State::user()?;
    let enabled = state.entries.contains_key(&CHANGE);
    let mut managed = Vec::new();
    // Without Explorer, Windows can't be relied on to show a new app's first banner. The shell shows every
    // notification then, except from these apps.
    let mut muted_apps: Option<Vec<String>> = None;
    let mut problem = None;
    if enabled && let Some(available) = available {
        problem = warning(available);
        if let Some(problem) = problem {
            if session.suppressed {
                log::basic(format!("Windows banners are back: {problem}"));
            }
            release(&mut session, &mut state)?;
        } else {
            let root = CURRENT_USER.open(SETTINGS)?;
            let was_suppressed = session.suppressed;
            session.suppressed = true;
            match sync(&mut state, &root) {
                Ok(apps) => {
                    if !was_suppressed {
                        log::basic(
                            "Aeos shows notification pop-ups now, so Windows banners are off",
                        );
                    }
                    if desktop::is_replaced() {
                        let names = senders(&root)?.into_iter().map(|(name, _)| name);
                        muted_apps = Some(names.filter(|name| !apps.contains(name)).collect());
                    }
                    managed = apps;
                }
                Err(error) => {
                    log::basic(format!("Notification pop-ups failed: {error}"));
                    release(&mut session, &mut state)?;
                    return Ok(banners_are_back(&error.to_string()));
                }
            }
        }
    }
    let reply = json!({"ok":true, "enabled":enabled, "durationMs":duration, "warning":problem,
        "bannersDisabled":enabled && session.suppressed, "managedApps":managed, "mutedApps":muted_apps});
    if serde_json::to_vec(&reply)?.len() >= crate::pipe::MAX_ANSWER_BYTES {
        release(&mut session, &mut state)?;
        return Ok(banners_are_back(
            "Too many notification senders for the Aeos agent.",
        ));
    }
    Ok(reply)
}

/// Gives the banners back to Windows, and tries again in the background after a failure.
fn release(session: &mut Session, state: &mut State) -> Result<()> {
    let restored = restore(state);
    session.suppressed = restored.is_err();
    if restored.is_err() {
        let failed = Instant::now();
        thread::spawn(move || give_back(failed, "A second try worked"));
    }
    restored
}

/// Gives the banners back unless the shell has asked for a check since. After repeated failures, the
/// record stays for the next notification, disconnection, or agent start.
fn give_back(since: Instant, reason: &str) {
    for wait in [0, 1, 5] {
        thread::sleep(Duration::from_secs(wait));
        let mut session = session();
        if !session.suppressed || session.answered.is_some_and(|last| last >= since) {
            return;
        }
        let restored = State::user().and_then(|mut state| {
            let is_enabled = state.entries.contains_key(&CHANGE);
            if is_enabled {
                restore(&mut state)?;
            }
            Ok(is_enabled)
        });
        match restored {
            Ok(is_enabled) => {
                session.suppressed = false;
                drop(session);
                if is_enabled {
                    log::basic(format!("Windows banners are back: {reason}"));
                }
                tell_shell();
                return;
            }
            Err(error) => log::basic(format!("Couldn't give Windows banners back: {error}")),
        }
    }
}

/// The shell reconnects after losing only the connection, and shows pop-ups until then. A shell that
/// stopped can't.
pub(crate) fn disconnected() {
    let lost = Instant::now();
    if !session().suppressed {
        return;
    }
    let reason = if crate::waku::keeps_running(TIMEOUT) {
        "The shell didn't reconnect"
    } else {
        "The shell stopped"
    };
    give_back(lost, reason);
}

/// Unlike `give_back`, tries once and returns the error.
pub(crate) fn release_now() -> Result<()> {
    let mut session = session();
    let mut state = State::user()?;
    if state.entries.contains_key(&CHANGE) {
        restore(&mut state)?;
    }
    session.suppressed = false;
    Ok(())
}

/// Aeos stops showing pop-ups once its shortcuts are disabled for this sign-in.
pub(crate) fn recover(reason: &'static str) {
    thread::spawn(move || give_back(Instant::now(), reason));
}

/// Asks the shell to check after Windows recorded a notification or a changed setting. A frozen shell
/// can't show the next one either, so Windows shows the banners again.
fn ask_shell() {
    let asked = Instant::now();
    let is_enabled = {
        let _session = session();
        State::user().is_ok_and(|state| state.entries.contains_key(&CHANGE))
    };
    if is_enabled && request_check().is_ok() {
        // The supervisor's own wait starts early, so a frozen shell is back soon after the banners.
        for wait in [REPORT_AFTER, TIMEOUT - REPORT_AFTER] {
            let (session, waited) = ANSWERED
                .wait_timeout_while(session(), wait, |session| {
                    session.answered.is_none_or(|last| last < asked)
                })
                .unwrap_or_else(|e| e.into_inner());
            drop(session);
            if !waited.timed_out() {
                break;
            }
            if wait == REPORT_AFTER {
                crate::supervisor::report(crate::supervision::Part::Shell);
            }
        }
    }
    give_back(asked, "The shell didn't answer");
}

/// Registry keys to wait for. Windows writes to an app's key for each of its notifications.
struct Changes {
    _keys: Vec<Key>,
    event: Owned,
}

impl Changes {
    fn watch<'a>(keys: impl IntoIterator<Item = (&'a Key, &'a str, bool)>) -> Result<Self> {
        let event = Owned(unsafe { CreateEventW(None, true, false, None)? });
        let keys = keys
            .into_iter()
            .map(|(root, path, subkeys)| watch_key(root, path, subkeys, event.0))
            .collect::<Result<_>>()?;
        Ok(Self { _keys: keys, event })
    }

    fn wait(&self, limit: u32) -> bool {
        unsafe { WaitForSingleObject(self.event.0, limit) == WAIT_OBJECT_0 }
    }
}

/// Watches the closest existing parent of a missing key until Windows creates the next one.
fn watch_key(root: &Key, path: &str, subkeys: bool, event: HANDLE) -> Result<Key> {
    let mut existing = path;
    let key = loop {
        if let Some(key) = catalog::optional(root.open(existing))? {
            break key;
        }
        existing = existing.rsplit_once('\\').ok_or("Missing registry key")?.0;
    };
    let is_found = existing == path;
    let filter = if is_found {
        REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET
    } else {
        REG_NOTIFY_CHANGE_NAME
    };
    unsafe {
        RegNotifyChangeKeyValue(
            HKEY(key.as_raw()),
            is_found && subkeys,
            filter,
            Some(event),
            true,
        )
        .ok()?
    };
    Ok(key)
}

fn watch_settings() -> Result<Changes> {
    Changes::watch([
        (CURRENT_USER, SETTINGS, true),
        (CURRENT_USER, PUSH_NOTIFICATIONS, false),
        (CURRENT_USER, ACCESS, true),
        (LOCAL_MACHINE, ACCESS, true),
    ])
}

/// Runs `check` after each change. Returns only when a watch fails.
fn check_changes(
    mut watch: impl FnMut() -> Result<Changes>,
    settle: Duration,
    mut check: impl FnMut(),
) -> Result<()> {
    let mut changes = watch()?;
    loop {
        changes.wait(INFINITE);
        thread::sleep(settle);
        // Before the check, so a change during it isn't missed.
        changes = watch()?;
        check();
    }
}

pub fn start() {
    thread::spawn(|| {
        // Also tells a shell that stopped trying to connect that the agent is back.
        give_back(Instant::now(), "The agent started");
        loop {
            if let Err(error) = check_changes(watch_settings, SETTLE, ask_shell) {
                log::basic(format!("Couldn't watch notification settings: {error}"));
                thread::sleep(Duration::from_secs(60));
            }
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
    fn a_change_to_a_watched_key_or_a_new_key_ends_the_wait() -> Result<()> {
        let name = format!("aeos-watch-test-{}", std::process::id());
        let root = CURRENT_USER.create(format!(r"Software\{name}"))?;
        let path = format!(r"Software\{name}\Settings\Apps");
        let watch = || Changes::watch([(CURRENT_USER, path.as_str(), true)]);
        let assert_ends = |change: &dyn Fn()| -> Result<()> {
            let changes = watch()?;
            assert!(!changes.wait(0));
            change();
            assert!(changes.wait(1000));
            Ok(())
        };
        for missing in ["Settings", r"Settings\Apps", r"Settings\Apps\New"] {
            assert_ends(&|| drop(root.create(missing).unwrap()))?;
        }
        let app = root.create(r"Settings\Apps\New")?;
        assert_ends(&|| app.set_u64("LastNotificationAddedTime", 1).unwrap())?;
        // Changes made while nothing watches don't count later.
        app.set_u32(BANNER, 0)?;
        assert!(!watch()?.wait(100));
        CURRENT_USER.remove_tree(format!(r"Software\{name}"))?;
        Ok(())
    }

    #[test]
    fn a_change_during_a_check_leads_to_another_one() -> Result<()> {
        let path = format!(r"Software\aeos-check-test-{}", std::process::id());
        let key = CURRENT_USER.create(&path)?;
        let watched = path.clone();
        let (ended, has_ended) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let change = |number| key.set_u32("Change", number).unwrap();
            let mut watches = 0;
            let watch = || {
                watches += 1;
                if watches == 4 {
                    return Err("The test is over".into());
                }
                let changes = Changes::watch([(CURRENT_USER, watched.as_str(), true)])?;
                if watches == 1 {
                    change(0);
                }
                Ok(changes)
            };
            let mut checks = 0;
            let result = check_changes(watch, Duration::ZERO, || {
                checks += 1;
                change(checks);
            });
            assert!(result.is_err());
            ended.send(checks).unwrap();
        });
        let checks = has_ended.recv_timeout(Duration::from_secs(5));
        CURRENT_USER.remove_tree(&path)?;
        assert_eq!(checks, Ok(2));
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
