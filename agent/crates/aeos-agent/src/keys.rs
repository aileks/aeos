use crate::{Result, desktop, drag, identity, journal, log, settings, wm};
use aeos_agent_core::{
    Change, Features, HOOK_CHANGES,
    geometry::Point,
    keys::{self, Action, Binding, Chord, Held, Modifier, Overrides, SwitcherStep},
};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::VecDeque,
    fs,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

/// Retry interval for a failed hook installation.
const RETRY_MS: u32 = 60_000;
const RESTART_HOOKS: u32 = WM_APP + 1;
/// How long `aeosctl keys record` waits for a shortcut.
const RECORD_WAIT: Duration = Duration::from_secs(10);
/// Unassigned virtual key. Pressed before Win is released, it keeps Start closed.
const MASK_KEY: u16 = 0xE8;
/// Marks keys Aeos sends, so the hook passes them through.
const OWN_INPUT: usize = 0x4145_4F53;

static INSTALLED: AtomicBool = AtomicBool::new(false);
/// Set once per session, so neither a refresh nor a manual restart undoes recovery.
static DISABLED: OnceLock<&str> = OnceLock::new();
pub(crate) const RECOVERY: &str = "Aeos is off until you start it or sign in again.";
static HOOK_ERROR: Mutex<Option<String>> = Mutex::new(None);
static JOURNAL_ERROR: OnceLock<String> = OnceLock::new();
static COMMAND_ERROR: Mutex<Option<String>> = Mutex::new(None);
static HOOK_ATTEMPTS: AtomicU32 = AtomicU32::new(0);
static DIAGNOSTICS: Mutex<Option<VecDeque<Value>>> = Mutex::new(None);
static MATCHES: AtomicU32 = AtomicU32::new(0);
static DROPPED: AtomicU32 = AtomicU32::new(0);

pub fn diagnostics(enabled: bool) -> Value {
    let is_shell_running = matches!(crate::waku::status(), Ok((_, None)));
    let mut history = DIAGNOSTICS.lock().unwrap();
    if !enabled {
        *history = None;
    } else if history.is_none() {
        *history = Some(VecDeque::new());
    }
    json!({"ok":true, "enabled":enabled, "active":is_active(), "hookAttempts":HOOK_ATTEMPTS.load(Ordering::Relaxed),
        "shellStarted":is_shell_running, "hookError":*HOOK_ERROR.lock().unwrap(),
        "journalError": JOURNAL_ERROR.get(),
        "matched":MATCHES.load(Ordering::Relaxed), "dropped":DROPPED.load(Ordering::Relaxed),
        "commandError":*COMMAND_ERROR.lock().unwrap(), "disabledReason":DISABLED.get(), "recent":*history})
}

type RestartReply = Sender<std::result::Result<(), String>>;
static HOOK_THREAD: OnceLock<(u32, Sender<RestartReply>)> = OnceLock::new();
/// Hook changes that are on, as `Features` bits. The journal is their only source.
static FEATURES: AtomicU32 = AtomicU32::new(0);

/// Only without Explorer, which otherwise opens Start.
static WIN_TAP_OPENS_LAUNCHER: AtomicBool = AtomicBool::new(false);

struct Bindings {
    features: Features,
    modifier: Modifier,
    overrides: Overrides,
    shell: Vec<String>,
    /// Older queued shell actions index a different list.
    shell_since: Instant,
    list: Vec<Binding>,
    table: Vec<(Chord, Action)>,
    optional: Vec<(Chord, Action)>,
    /// In use only while Aeos has the desktop.
    explorer: Vec<(Chord, Action)>,
    /// Problem with the settings themselves, kept when an optional change rebuilds the shortcuts.
    settings_error: Option<String>,
    error: Option<String>,
}

static BINDINGS: Mutex<Option<Arc<Bindings>>> = Mutex::new(None);
/// Held from reading the settings or bindings until the new ones are in place, so an older list can't
/// replace a newer one. The keyboard hook never takes it.
static UPDATING: Mutex<()> = Mutex::new(());
/// Divert the next shortcut to Settings. Esc sends None.
static RECORDING: Mutex<Option<Sender<Option<Chord>>>> = Mutex::new(None);

pub fn is_active() -> bool {
    INSTALLED.load(Ordering::SeqCst) && DISABLED.get().is_none()
}

/// Why recovery turned Aeos's keys off for the current session.
pub fn disabled() -> Option<&'static str> {
    DISABLED.get().copied()
}

pub fn features() -> Features {
    Features(FEATURES.load(Ordering::SeqCst))
}

pub fn set_feature(change: Change, on: bool) {
    let _updating = UPDATING.lock().unwrap_or_else(|e| e.into_inner());
    FEATURES.store(features().with(change, on).0, Ordering::SeqCst);
    with_bindings(|b| {
        use_bindings(
            b.modifier,
            b.overrides.clone(),
            b.shell.clone(),
            b.settings_error.clone(),
        )
    });
}

/// Resolves the shortcuts. Invalid custom shortcuts fall back to the defaults, with an error.
fn use_bindings(
    modifier: Modifier,
    overrides: Overrides,
    shell: Vec<String>,
    settings_error: Option<String>,
) {
    let features = features();
    let (list, error) = match keys::resolve(modifier, features, &overrides, &shell) {
        Ok(list) => (list, settings_error.clone()),
        Err(e) => (
            keys::resolve(modifier, features, &Overrides::new(), &shell)
                .or_else(|_| keys::resolve(modifier, features, &Overrides::new(), &[]))
                .unwrap_or_default(),
            Some(custom_shortcuts_disabled(&e)),
        ),
    };
    if let Some(error) = &error {
        log::basic("Custom shortcuts are disabled, because one can't be used");
        // The error can name the user's apps.
        log::detailed(|| error.clone());
    }
    let shell_since = with_bindings(|old| (old.shell == shell).then_some(old.shell_since))
        .flatten()
        .unwrap_or_else(Instant::now);
    let table = keys::table(&list);
    let optional = keys::optional_table(modifier, features);
    let next = Arc::new(Bindings {
        features,
        modifier,
        overrides,
        shell,
        shell_since,
        explorer: keys::explorer_keys(&[table.as_slice(), &optional].concat()),
        table,
        optional,
        list,
        settings_error,
        error,
    });
    let _previous = BINDINGS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .replace(next);
}

fn custom_shortcuts_disabled(error: &str) -> String {
    format!("Custom shortcuts are disabled: {error}")
}

fn with_bindings<T>(read: impl FnOnce(&Bindings) -> T) -> Option<T> {
    let current = BINDINGS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    current.as_deref().map(read)
}

/// Modifier keys by side, in Win, Alt, Ctrl, Shift pairs.
const MODIFIER_KEYS: [VIRTUAL_KEY; 8] = [
    VK_LWIN,
    VK_RWIN,
    VK_LMENU,
    VK_RMENU,
    VK_LCONTROL,
    VK_RCONTROL,
    VK_LSHIFT,
    VK_RSHIFT,
];

/// Track modifiers locally. Other hooks can swallow a press before Windows
/// records it, so `GetAsyncKeyState` can miss it.
#[derive(Default)]
struct Modifiers {
    down: [bool; MODIFIER_KEYS.len()],
    /// Infer a missed release only if Windows saw the key go down.
    seen_by_windows: [bool; MODIFIER_KEYS.len()],
}

impl Modifiers {
    /// Modifier's index in `MODIFIER_KEYS`. A key with no side counts as left.
    fn slot(key: VIRTUAL_KEY) -> Option<usize> {
        let key = match key {
            VK_MENU => VK_LMENU,
            VK_CONTROL => VK_LCONTROL,
            VK_SHIFT => VK_LSHIFT,
            other => other,
        };
        MODIFIER_KEYS.iter().position(|&modifier| modifier == key)
    }

    /// Records a press or release. Returns true for a new press, not a repeat.
    fn set(&mut self, slot: usize, down: bool) -> bool {
        let pressed = down && !self.down[slot];
        if pressed || !down {
            self.seen_by_windows[slot] = false;
        }
        self.down[slot] = down;
        pressed
    }

    fn forget_missed_releases(&mut self) {
        for (slot, &key) in MODIFIER_KEYS.iter().enumerate() {
            if !self.down[slot] {
                continue;
            }
            if is_held(key) {
                self.seen_by_windows[slot] = true;
            } else if self.seen_by_windows[slot] {
                self.set(slot, false);
            }
        }
    }

    fn held(&self) -> Held {
        let pair = |first: usize| self.down[first] || self.down[first + 1];
        Held {
            win: pair(0),
            alt: pair(2),
            ctrl: pair(4),
            shift: pair(6),
        }
    }
}

#[derive(Clone, Copy)]
struct KeyEvent {
    key: u16,
    down: bool,
    injected: bool,
}

struct HookState {
    sender: Sender<(Instant, Action)>,
    drags: Sender<drag::Message>,
    modifiers: Modifiers,
    caps_target: Option<u16>,
    caps_canceled_switcher: bool,
    /// Keys whose key-down the hook swallowed, so their key-up is swallowed too.
    swallowed: [bool; 256],
    drag_release: Option<u32>,
    switcher_open: bool,
    /// Win is down, and nothing else was pressed since.
    is_win_tap: bool,
}

thread_local! {
    static HOOK: RefCell<Option<HookState>> = const { RefCell::new(None) };
}

pub(crate) fn modifier() -> Modifier {
    with_bindings(|b| b.modifier).unwrap_or_default()
}

pub fn reload() -> Value {
    if let Ok(level) = settings::log_level() {
        log::use_level(level);
    }
    reload_from(settings::keys);
    wm::reload();
    status()
}

fn reload_from(read: impl FnOnce() -> std::result::Result<settings::Keys, String>) {
    let _updating = UPDATING.lock().unwrap_or_else(|e| e.into_inner());
    use_settings(read());
}

/// Keeps the current shortcuts when the settings file can't be read, as the shell does.
fn use_settings(read: std::result::Result<settings::Keys, String>) {
    match read {
        Ok(read) => {
            WIN_TAP_OPENS_LAUNCHER.store(read.win_tap_opens_launcher, Ordering::SeqCst);
            use_bindings(
                read.modifier,
                read.overrides,
                read.shell,
                read.error.as_deref().map(custom_shortcuts_disabled),
            );
        }
        Err(error) => match with_bindings(|b| (b.modifier, b.overrides.clone(), b.shell.clone())) {
            Some((modifier, overrides, shell)) => {
                let error = format!("Shortcut changes weren't loaded: {error}");
                use_bindings(modifier, overrides, shell, Some(error));
            }
            None => use_bindings(
                Modifier::default(),
                Overrides::new(),
                vec![],
                Some(custom_shortcuts_disabled(&error)),
            ),
        },
    }
}

pub fn status() -> Value {
    let (actions, error, modifier, features, explorer) = with_bindings(|b| {
        let actions: Vec<Value> = b
            .list
            .iter()
            .map(|binding| {
                json!({"id":binding.id, "category":binding.action.category(),
                    "action":binding.action.describe(),
                    "keys":binding.keys.and_then(Chord::name),
                    "default":binding.default.and_then(Chord::name)})
            })
            .collect();
        let explorer = if desktop::is_replaced() {
            b.explorer.clone()
        } else {
            vec![]
        };
        (actions, b.error.clone(), b.modifier, b.features, explorer)
    })
    .unwrap_or_default();
    let explorer = explorer
        .into_iter()
        .filter_map(|(keys, action)| Some((keys.name()?, action.describe())));
    let extras: Vec<Value> = keys::describe_extras(modifier, features)
        .into_iter()
        .chain(explorer)
        .map(|(keys, action)| json!({"keys":keys, "action":action}))
        .collect();
    json!({"ok":true, "build":crate::BUILD, "active":is_active(), "modifier":modifier,
        "canRestart": DISABLED.get().is_none() && HOOK_THREAD.get().is_some(),
        "disabledReason": DISABLED.get(),
        "supervisorFailed": crate::supervision::has_given_up(),
        "hookError": *HOOK_ERROR.lock().unwrap(),
        "journalError": JOURNAL_ERROR.get(),
        "commandError": *COMMAND_ERROR.lock().unwrap(),
        "bindingError": error,
        "recovery":"Win+Ctrl+Alt+Backspace", "actions":actions, "extras":extras})
}

/// Next shortcut the hook sees, Some(None) for Esc, or None if nothing is pressed in time.
fn wait_for_chord(wait: Duration) -> Result<Option<Option<Chord>>> {
    let (sender, recorded) = channel();
    {
        let mut recording = RECORDING.lock().unwrap_or_else(|e| e.into_inner());
        if recording.is_some() {
            return Err("Another shortcut is being recorded".into());
        }
        *recording = Some(sender);
    }
    if let Ok(chord) = recorded.recv_timeout(wait) {
        return Ok(Some(chord));
    }
    // The hook takes the sender and uses it under this lock, so the slot is either still ours or
    // the key just arrived.
    let mut recording = RECORDING.lock().unwrap_or_else(|e| e.into_inner());
    let late = recorded.try_recv().ok();
    if late.is_none() {
        *recording = None;
    }
    Ok(late)
}

/// Validate without saving so Settings can confirm Windows shortcut overrides.
pub fn record(id: &str) -> Result<Value> {
    if !is_active() {
        return Err("Hotkeys are disabled".into());
    }
    if with_bindings(|b| b.list.iter().any(|binding| binding.id == id)) != Some(true) {
        return Err(format!("Unknown action {id:?}").into());
    }
    let chord = match wait_for_chord(RECORD_WAIT)? {
        Some(Some(chord)) => chord,
        Some(None) => return Ok(json!({"ok":false, "canceled":true})),
        None => return Ok(json!({"ok":false, "error":"No shortcut was pressed"})),
    };
    let name = chord.name();
    let checked =
        with_bindings(|b| keys::check(b.modifier, b.features, &b.overrides, &b.shell, id, chord))
            .ok_or("Shortcuts aren't loaded")?;
    Ok(match checked {
        Ok(replaces) => json!({"ok":true, "keys":name, "replaces":replaces}),
        Err(error) => json!({"ok":false, "keys":name, "error":error}),
    })
}

pub fn check_modifier(modifier: Modifier) -> Value {
    let checked =
        with_bindings(|b| keys::resolve(modifier, b.features, &b.overrides, &b.shell).map(|_| ()));
    match checked {
        Some(Err(error)) => json!({"ok":false, "error":error}),
        _ => json!({"ok":true}),
    }
}

/// Whether turning on an optional change would take a shortcut a binding uses.
pub fn check_feature(change: Change) -> std::result::Result<(), String> {
    let next = features().with(change, true);
    with_bindings(|b| keys::resolve(b.modifier, next, &b.overrides, &b.shell).map(|_| ()))
        .unwrap_or(Ok(()))
}

pub fn restart() -> Result<Value> {
    if let Some(reason) = DISABLED.get() {
        return Err((*reason).into());
    }
    let (id, requests) = HOOK_THREAD.get().ok_or("The hook thread isn't running.")?;
    let (reply, result) = channel();
    requests.send(reply)?;
    unsafe { PostThreadMessageW(*id, RESTART_HOOKS, WPARAM(0), LPARAM(0))? };
    result
        .recv_timeout(Duration::from_secs(2))
        .map_err(|_| "The hook thread didn't answer.")??;
    Ok(status())
}

fn is_held(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

fn is_shift(key: VIRTUAL_KEY) -> bool {
    [VK_SHIFT, VK_LSHIFT, VK_RSHIFT].contains(&key)
}

fn key_input(key: u16, up: bool) -> INPUT {
    // Some apps read scan codes, not virtual keys.
    let scan = unsafe { MapVirtualKeyW(u32::from(key), MAPVK_VK_TO_VSC) } as u16;
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(key),
                wScan: scan,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                dwExtraInfo: OWN_INPUT,
                ..Default::default()
            },
        },
    }
}

#[cfg(test)]
thread_local! {
    /// Keys the hook would send, as (virtual key, key-up), so tests never type on the desktop.
    static SENT: RefCell<Vec<(u16, bool)>> = const { RefCell::new(Vec::new()) };
}

fn send_keys(inputs: &[INPUT]) {
    #[cfg(test)]
    SENT.with(|sent| {
        sent.borrow_mut().extend(inputs.iter().map(|input| {
            let key = unsafe { input.Anonymous.ki };
            (key.wVk.0, key.dwFlags.contains(KEYEVENTF_KEYUP))
        }))
    });
    #[cfg(not(test))]
    unsafe {
        SendInput(inputs, size_of::<INPUT>() as i32);
    }
}

/// Taps the mask key, so Windows sees a held Win or Alt in a combination, not a lone tap.
fn mask() {
    send_keys(&[key_input(MASK_KEY, false), key_input(MASK_KEY, true)]);
}

impl HookState {
    fn new(sender: Sender<(Instant, Action)>, drags: Sender<drag::Message>) -> Self {
        Self {
            sender,
            drags,
            modifiers: Modifiers::default(),
            caps_target: None,
            caps_canceled_switcher: false,
            swallowed: [false; 256],
            drag_release: None,
            switcher_open: false,
            is_win_tap: false,
        }
    }

    fn reset(&mut self) {
        self.caps(false, None);
        if self.drag_release.take().is_some() {
            let _ = self.drags.send(drag::Message::End);
        }
        if self.switcher_open {
            self.queue(Action::Switcher(SwitcherStep::Cancel));
        }
        self.switcher_open = false;
        self.is_win_tap = false;
        self.modifiers = Modifiers::default();
        self.swallowed.fill(false);
    }

    fn queue(&self, action: Action) {
        MATCHES.fetch_add(1, Ordering::Relaxed);
        if self.sender.send((Instant::now(), action)).is_err() {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn release_modifier(&mut self, key: VIRTUAL_KEY) {
        let is_alt = [VK_MENU, VK_LMENU, VK_RMENU].contains(&key);
        if is_alt && std::mem::take(&mut self.switcher_open) {
            // The user's own key took back the right to pass on the focus.
            mask();
            self.queue(Action::Switcher(SwitcherStep::Commit));
        }
        // A desktop change can lose a key-up. Don't let a previous chord block the next.
        if !is_shift(key) {
            self.swallowed.fill(false);
        }
    }

    fn caps(&mut self, down: bool, remap: Option<u16>) -> bool {
        if self.caps_canceled_switcher {
            self.caps_canceled_switcher = down;
            return true;
        }
        if down && self.caps_target.is_none() && remap == Some(VK_ESCAPE.0) && self.switcher_open {
            self.caps_canceled_switcher = true;
            self.switcher_open = false;
            self.queue(Action::Switcher(SwitcherStep::Cancel));
            return true;
        }
        if down && self.caps_target.is_some() {
            return true;
        }
        let Some(target) = (if down { remap } else { self.caps_target.take() }) else {
            return false;
        };
        if down {
            self.caps_target = Some(target);
        }
        if !Modifiers::slot(VIRTUAL_KEY(target)).is_some_and(|slot| self.modifiers.down[slot]) {
            send_keys(&[key_input(target, !down)]);
        }
        true
    }

    fn held(&self) -> Held {
        let mut held = self.modifiers.held();
        held.ctrl |= self.caps_target == Some(VK_LCONTROL.0);
        held
    }

    /// Handles one key event. Returns true when it must not reach Windows or apps.
    /// Releases what the other shortcuts hold. The modifiers can still be down for another try.
    fn stop_shortcuts(&mut self) {
        let modifiers = std::mem::take(&mut self.modifiers);
        self.reset();
        self.modifiers = modifiers;
    }

    /// Only the recovery shortcut works while Aeos is off, so it can retry what failed.
    fn handle_while_off(&mut self, event: KeyEvent) -> bool {
        if self.caps_target.is_some() || self.switcher_open {
            self.stop_shortcuts();
        }
        self.modifiers.forget_missed_releases();
        if let Some(slot) = Modifiers::slot(VIRTUAL_KEY(event.key)) {
            self.modifiers.set(slot, event.down);
            return false;
        }
        let index = usize::from(event.key & 0xFF);
        if !event.down {
            return std::mem::take(&mut self.swallowed[index]);
        }
        let repeat = self.swallowed[index];
        if !repeat && keys::is_recovery(self.held(), event.key) {
            self.swallowed[index] = true;
            request_recovery();
        }
        self.swallowed[index]
    }

    /// Programs that send Win themselves mean a combination.
    fn follow_win_tap(&mut self, event: KeyEvent, is_new: bool) {
        if !event.down && std::mem::take(&mut self.is_win_tap) {
            if desktop::is_replaced() && WIN_TAP_OPENS_LAUNCHER.load(Ordering::SeqCst) {
                self.queue(Action::Launcher);
            }
        } else if is_new {
            let only_win = Held {
                win: true,
                ..Held::default()
            };
            self.is_win_tap = !event.injected && self.held() == only_win;
        }
    }

    fn handle(&mut self, event: KeyEvent) -> bool {
        let is_win = event.key == VK_LWIN.0 || event.key == VK_RWIN.0;
        if !is_win && event.down {
            self.is_win_tap = false;
        }
        if event.key == keys::VK_CAPITAL {
            return self.caps(event.down, keys::caps_lock_target(features()));
        }
        self.modifiers.forget_missed_releases();
        let virtual_key = VIRTUAL_KEY(event.key);
        if let Some(slot) = Modifiers::slot(virtual_key) {
            return self.handle_modifier(event, slot);
        }
        let index = usize::from(event.key & 0xFF);
        if !event.down {
            return std::mem::take(&mut self.swallowed[index]);
        }
        let repeat = self.swallowed[index];
        let held = self.held();
        let swallow = self.press(event.key, held);
        // Sending a key also gives the agent the right to pass on the focus. Without it, a panel that opens loses the
        // focus right away and closes again.
        if swallow && !repeat {
            mask();
        }
        swallow
    }

    fn handle_modifier(&mut self, event: KeyEvent, slot: usize) -> bool {
        let key = VIRTUAL_KEY(event.key);
        let pressed = self.modifiers.set(slot, event.down);
        if self.caps_target == Some(MODIFIER_KEYS[slot].0) {
            return true;
        }
        // A desktop switch can lose both releases from the previous chord.
        if pressed && !is_shift(key) {
            self.swallowed.fill(false);
        }
        if !event.down {
            self.release_modifier(key);
        }
        // Emacs swallows Win-down and needs the real release. Windows processes
        // the injected mask first, so Start stays closed without swallowing Win-up.
        if !(key == VK_LWIN || key == VK_RWIN) {
            return false;
        }
        self.follow_win_tap(event, pressed);
        if modifier() != Modifier::Win {
            return false;
        }
        if !event.down && !event.injected {
            mask();
        }
        // Emacs injects both events together. Resend the release so the mask comes first.
        if !event.down && event.injected {
            send_keys(&[
                key_input(MASK_KEY, false),
                key_input(MASK_KEY, true),
                key_input(event.key, true),
            ]);
            return true;
        }
        false
    }

    fn press(&mut self, key: u16, held: Held) -> bool {
        let index = usize::from(key & 0xFF);
        if keys::is_recovery(held, key) {
            let _ = DISABLED.set(RECOVERY);
            self.stop_shortcuts();
            self.swallowed[index] = true;
            request_recovery();
            return true;
        }
        if self.swallowed[index] {
            return true;
        }
        if let Some(recorded) = recording(held, key) {
            if let Some(sender) = RECORDING.lock().unwrap_or_else(|e| e.into_inner()).take() {
                let _ = sender.send(recorded);
            }
            self.swallowed[index] = true;
            return true;
        }
        let Some(action) = keys::switcher_action(features(), held, key, self.switcher_open)
            .or_else(|| {
                with_bindings(|b| {
                    keys::find(&b.table, held, key)
                        .or_else(|| keys::find(&b.optional, held, key))
                        .or_else(|| {
                            let explorer = desktop::is_replaced().then_some(&b.explorer)?;
                            keys::find(explorer, held, key)
                        })
                })
                .flatten()
            })
            // Windows has no window switcher without Explorer.
            .or_else(|| {
                let all = features().with(Change::SwitcherKey, desktop::is_replaced());
                keys::switcher_action(all, held, key, self.switcher_open)
            })
        else {
            return false;
        };
        if let Action::Switcher(step) = action {
            self.switcher_open = step != SwitcherStep::Cancel;
        }
        self.queue(action);
        self.swallowed[index] = true;
        true
    }

    /// Handles one mouse event. Returns true when it must not reach Windows or apps.
    fn handle_mouse(&mut self, message: u32, point: Point) -> bool {
        self.is_win_tap &= message == WM_MOUSEMOVE;
        if let Some(release) = self.drag_release {
            if message == WM_MOUSEMOVE {
                let _ = self.drags.send(drag::Message::Move(point));
            } else if message == release {
                self.drag_release = None;
                let _ = self.drags.send(drag::Message::End);
                return true;
            }
            return false;
        }
        let pressed = message == WM_LBUTTONDOWN || message == WM_RBUTTONDOWN;
        // With Alt as the modifier, a click on the open switcher looks like the start of a drag.
        if !pressed || self.switcher_open || !features().contains(Change::SuperDrag) {
            return false;
        }
        self.modifiers.forget_missed_releases();
        if !keys::modifier_held(modifier(), self.held()) {
            return false;
        }
        let resize = message == WM_RBUTTONDOWN;
        self.drag_release = Some(if resize { WM_RBUTTONUP } else { WM_LBUTTONUP });
        mask();
        let _ = self.drags.send(drag::Message::Begin { point, resize });
        true
    }
}

/// While Settings records a shortcut: Some(chord) for a key with Win, Ctrl, or Alt held, Some(None)
/// for Esc alone, which cancels, and None for keys that pass through.
fn recording(held: Held, key: u16) -> Option<Option<Chord>> {
    if RECORDING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_none()
    {
        return None;
    }
    let chord = Chord { held, key };
    if !(held.win || held.ctrl || held.alt) {
        return (key == VK_ESCAPE.0 && !held.shift).then_some(None);
    }
    chord.name().map(|_| Some(chord))
}

/// SendInput can reenter the hook. Pass nested events through to avoid a second borrow.
fn with_hook(handle: impl FnOnce(&mut HookState) -> bool) -> bool {
    HOOK.with(|local| {
        let Ok(mut state) = local.try_borrow_mut() else {
            return false;
        };
        state.as_mut().is_some_and(handle)
    })
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && INSTALLED.load(Ordering::SeqCst) {
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        // Other programs' sent keys count. Emacs swallows Win+1 and resends it this way.
        if info.dwExtraInfo != OWN_INPUT {
            let message = wparam.0 as u32;
            let event = KeyEvent {
                key: info.vkCode as u16,
                down: message == WM_KEYDOWN || message == WM_SYSKEYDOWN,
                injected: (info.flags & LLKHF_INJECTED).0 != 0,
            };
            let is_off = DISABLED.get().is_some();
            if with_hook(|state| {
                if is_off {
                    state.handle_while_off(event)
                } else {
                    state.handle(event)
                }
            }) {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && is_active() {
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        if info.flags & LLMHF_INJECTED == 0 {
            if wparam.0 as u32 == WM_MOUSEMOVE {
                crate::active_tracking::resume();
            }
            let point = Point {
                x: info.pt.x,
                y: info.pt.y,
            };
            if with_hook(|state| state.handle_mouse(wparam.0 as u32, point)) {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

struct Hooks(Vec<HHOOK>);

/// A failed mouse install also drops the new keyboard hook.
fn install() -> Result<Hooks> {
    unsafe {
        let module = GetModuleHandleW(None)?;
        let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), Some(module.into()), 0)?;
        let mut hooks = Hooks(vec![keyboard]);
        if DISABLED.get().is_none() {
            hooks.0.push(SetWindowsHookExW(
                WH_MOUSE_LL,
                Some(mouse_proc),
                Some(module.into()),
                0,
            )?);
        }
        Ok(hooks)
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        for &hook in &self.0 {
            unsafe {
                let _ = UnhookWindowsHookEx(hook);
            }
        }
    }
}

fn run_hook(
    state: HookState,
    retry_ms: u32,
    mut install: impl FnMut() -> Result<Hooks>,
) -> Result<()> {
    HOOK.with(|local| *local.borrow_mut() = Some(state));
    let mut hooks = None;
    let mut refresh = || {
        HOOK_ATTEMPTS.fetch_add(1, Ordering::Relaxed);
        let result = match install() {
            Ok(next) => {
                hooks = Some(next);
                Ok(())
            }
            Err(e) if hooks.is_some() => Err(format!(
                "Hook installation failed. The current hooks still work. {e}"
            )),
            Err(e) => Err(format!(
                "Hook installation failed. Retrying automatically. {e}"
            )),
        };
        INSTALLED.store(hooks.is_some(), Ordering::SeqCst);
        let mut shown = HOOK_ERROR.lock().unwrap();
        match &result {
            Ok(()) => log::basic("Keyboard and mouse hooks installed"),
            // It retries every minute.
            Err(error) if shown.as_ref() != Some(error) => log::basic(error),
            Err(_) => {}
        }
        *shown = result.clone().err();
        drop(shown);
        result
    };
    let (requests, restarts) = channel();
    let timer = unsafe { SetTimer(None, 0, retry_ms, None) };
    if timer == 0 {
        return Err("Could not start the hook retry timer.".into());
    }
    let _ = HOOK_THREAD.set((unsafe { GetCurrentThreadId() }, requests));
    let _ = refresh();
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        if message.message == WM_TIMER && message.wParam.0 == timer {
            // Reinstalling working hooks would reorder them against other programs' hooks.
            if !INSTALLED.load(Ordering::SeqCst) {
                let _ = refresh();
            }
        } else if message.message == RESTART_HOOKS {
            for reply in restarts.try_iter() {
                let result = refresh();
                if result.is_ok() {
                    HOOK.with(|local| local.borrow_mut().as_mut().unwrap().reset());
                }
                let _ = reply.send(result);
            }
        }
    }
    HOOK.with(|local| {
        if let Some(mut state) = local.borrow_mut().take() {
            state.reset();
        }
    });
    INSTALLED.store(false, Ordering::SeqCst);
    Err("Hook message loop stopped.".into())
}

/// Runs window actions at once. The others wait in their own queue, because the shell can be slow to answer.
fn split_actions(
    receiver: Receiver<(Instant, Action)>,
    commands: Sender<(Instant, Action)>,
    mut manage: impl FnMut(Instant, Action),
) {
    for (pressed, action) in receiver {
        if action.manages_windows() {
            manage(pressed, action);
        } else if commands.send((pressed, action)).is_err() {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn manage_windows(pressed: Instant, action: Action) {
    if !is_active() {
        DROPPED.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let started = Instant::now();
    wm::key(action);
    record_result(pressed, started, action, None);
}

fn run_commands(receiver: Receiver<(Instant, Action)>) {
    let mut discard_before = None;
    for (pressed, action) in receiver {
        if !is_active() || discard_before.is_some_and(|cutoff| pressed < cutoff) {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        let (shell, since) = with_bindings(|b| (b.shell.clone(), b.shell_since))
            .unwrap_or_else(|| (vec![], Instant::now()));
        if matches!(action, Action::Shell(_)) && pressed < since {
            DROPPED.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        let started = Instant::now();
        // A custom command may open no window, so only apps give the next window the focus.
        let launches = match action {
            Action::Terminal | Action::Files | Action::Run => true,
            Action::Shell(index) => shell
                .get(usize::from(index))
                .is_some_and(|id| settings::is_app(id)),
            _ => false,
        };
        if launches {
            wm::launching();
        }
        let sent = action
            .wakuc_args(&shell)
            .ok_or_else(|| "This action has no shell command.".into())
            .and_then(|args| crate::waku::send(&args));
        if launches {
            match &sent {
                Ok(reply) if reply.trim() == "focused" => wm::launch_reuses_focus(),
                Ok(_) => {}
                Err(_) => wm::launch_failed(),
            }
        }
        if started.elapsed() >= crate::waku::TIMEOUT {
            discard_before = Some(Instant::now());
        }
        let error = sent.err().map(|e| e.to_string());
        if let Some(error) = &error {
            log::basic(format!("The shell didn't run a shortcut: {error}"));
        }
        record_result(pressed, started, action, error.as_deref());
        *COMMAND_ERROR.lock().unwrap() = error;
    }
}

fn record_result(pressed: Instant, started: Instant, action: Action, error: Option<&str>) {
    log::detailed(|| {
        let waited = started.duration_since(pressed).as_millis();
        let took = started.elapsed().as_millis();
        format!("Shortcut {action:?} waited {waited} ms and took {took} ms")
    });
    if let Some(history) = DIAGNOSTICS.lock().unwrap().as_mut() {
        if history.len() == 32 {
            history.pop_front();
        }
        history.push_back(json!({"action":format!("{action:?}"),"queueMs":started.duration_since(pressed).as_millis(),
            "durationMs":started.elapsed().as_millis(),"error":error}));
    }
}

fn remember_disabled() -> Result<()> {
    // A rollback can bring back 1.0.0, which keeps shortcuts off for good if the reason is missing.
    fs::write(
        journal::user_path("recovery", "txt")?,
        format!("{} recovery", identity::logon_time()?),
    )?;
    Ok(())
}

/// Turns shortcuts off for this sign-in, except the recovery shortcut. A new agent process stays off too.
pub(crate) fn suspend() {
    if DISABLED.set(RECOVERY).is_ok() {
        log::basic(RECOVERY);
    }
    if let Err(error) = remember_disabled() {
        log::basic(format!("Couldn't save that Aeos is off: {error}"));
    }
}

/// Lets the next agent process turn shortcuts on. This one stays off.
pub(crate) fn resume() -> Result<()> {
    match fs::remove_file(journal::user_path("recovery", "txt")?) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// Returns to Windows without holding up the keyboard hook. Pressing the shortcut again during a run changes
/// nothing.
fn request_recovery() {
    static RUNNING: Mutex<()> = Mutex::new(());
    if cfg!(test) {
        return;
    }
    thread::spawn(|| {
        let Ok(_running) = RUNNING.try_lock() else {
            return;
        };
        suspend();
        crate::notifications::recover(RECOVERY);
        *COMMAND_ERROR.lock().unwrap() = crate::supervisor::return_to_windows().problem();
    });
}

fn disabled_this_session() -> Result<Option<&'static str>> {
    let path = journal::user_path("recovery", "txt")?;
    if !path.try_exists()? {
        return Ok(None);
    }
    let saved = fs::read_to_string(&path)?;
    let time = saved.split(' ').next().ok_or("Invalid recovery record")?;
    if time.parse::<i64>()? != identity::logon_time()? {
        fs::remove_file(path)?;
        return Ok(None);
    }
    Ok(Some(RECOVERY))
}

/// Turns on the recorded optional changes, then loads the shortcuts once.
fn load(journal: Result<journal::State>, settings: std::result::Result<settings::Keys, String>) {
    match journal {
        Ok(state) => {
            let features = HOOK_CHANGES
                .into_iter()
                .filter(|change| state.entries.contains_key(change))
                .fold(Features::default(), |on, change| on.with(change, true));
            FEATURES.store(features.0, Ordering::SeqCst);
        }
        Err(error) => {
            let error = format!("Couldn't load optional hotkey changes. {error}");
            log::basic(&error);
            let _ = JOURNAL_ERROR.set(error);
        }
    }
    use_settings(settings);
}

pub fn start() {
    desktop::look_for_replacement();
    load(journal::State::load(), settings::keys());
    if let Some(reason) =
        disabled_this_session().unwrap_or(Some("Could not verify the recovery state."))
    {
        log::basic(reason);
        let _ = DISABLED.set(reason);
    }
    // Even while Aeos is off, the recovery shortcut has to work.
    let (sender, receiver) = channel();
    let (commands, command_receiver) = channel();
    thread::spawn(move || split_actions(receiver, commands, manage_windows));
    thread::spawn(move || run_commands(command_receiver));
    let (drags, drag_receiver) = channel();
    thread::spawn(move || drag::run(drag_receiver));
    thread::spawn(move || {
        if let Err(error) = run_hook(HookState::new(sender, drags), RETRY_MS, install) {
            *HOOK_ERROR.lock().unwrap() = Some(error.to_string());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests that press keys share the bindings and recording state.
    static SHARED: Mutex<()> = Mutex::new(());

    const WIN: Held = Held {
        win: true,
        alt: false,
        ctrl: false,
        shift: false,
    };

    fn physical(key: u16, down: bool) -> KeyEvent {
        KeyEvent {
            key,
            down,
            injected: false,
        }
    }

    fn simulated(key: u16, down: bool) -> KeyEvent {
        KeyEvent {
            injected: true,
            ..physical(key, down)
        }
    }

    fn sent_keys() -> Vec<(u16, bool)> {
        SENT.with(|sent| sent.take())
    }

    const MASK: [(u16, bool); 2] = [(MASK_KEY, false), (MASK_KEY, true)];

    #[test]
    fn window_shortcuts_do_not_wait_for_the_shell() {
        let (sender, receiver) = channel();
        let (commands, waiting) = channel();
        let pressed = Instant::now();
        for action in [
            Action::Launcher,
            Action::Goto(2),
            Action::Terminal,
            Action::Close,
        ] {
            sender.send((pressed, action)).unwrap();
        }
        drop(sender);
        let mut managed = vec![];
        // Nothing reads the shell's queue, like during a command that gets no answer.
        split_actions(receiver, commands, |_, action| managed.push(action));
        assert_eq!(managed, [Action::Goto(2), Action::Close]);
        assert!(
            waiting
                .iter()
                .map(|(_, action)| action)
                .eq([Action::Launcher, Action::Terminal])
        );
    }

    #[test]
    fn only_the_recovery_shortcut_works_while_aeos_is_off() {
        let (sender, actions) = channel();
        let mut state = HookState::new(sender, channel().0);
        for key in [VK_LWIN, VK_LCONTROL, VK_LMENU] {
            assert!(!state.handle_while_off(physical(key.0, true)));
        }
        assert!(!state.handle_while_off(physical(VK_SPACE.0, true)));
        assert!(!state.handle_while_off(physical(VK_SPACE.0, false)));
        // Held, released, and pressed again without letting go of the modifiers.
        for down in [true, true, false, true, false] {
            assert!(state.handle_while_off(physical(VK_BACK.0, down)));
        }
        assert!(!state.handle_while_off(physical(VK_LWIN.0, false)));
        assert!(!state.handle_while_off(physical(VK_BACK.0, true)));
        assert!(actions.try_recv().is_err());
    }

    #[test]
    fn nested_input_passes_through_without_panicking() {
        HOOK.with(|local| *local.borrow_mut() = Some(HookState::new(channel().0, channel().0)));
        assert!(with_hook(|_| !with_hook(|_| true)));
        HOOK.with(|local| local.borrow_mut().take());
    }

    #[test]
    fn caps_escape_cancels_without_committing_on_alt_release() {
        let (sender, actions) = channel();
        let mut state = HookState::new(sender, channel().0);
        state.switcher_open = true;
        assert!(state.caps(true, Some(VK_ESCAPE.0)));
        assert!(state.caps(false, None));
        state.release_modifier(VK_LMENU);
        assert_eq!(
            actions.try_recv().unwrap().1,
            Action::Switcher(SwitcherStep::Cancel)
        );
        assert!(actions.try_recv().is_err());
    }

    #[test]
    fn a_click_on_the_switcher_is_not_a_drag_with_alt_as_the_modifier() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Alt, Overrides::new(), vec![], None);
        let before = features();
        FEATURES.store(before.with(Change::SuperDrag, true).0, Ordering::SeqCst);
        let mut state = HookState::new(channel().0, channel().0);
        state.handle(physical(VK_LMENU.0, true));
        let point = Point { x: 0, y: 0 };
        state.switcher_open = true;
        assert!(!state.handle_mouse(WM_LBUTTONDOWN, point));
        state.switcher_open = false;
        assert!(state.handle_mouse(WM_LBUTTONDOWN, point));
        FEATURES.store(before.0, Ordering::SeqCst);
    }

    #[test]
    fn caps_release_survives_remap_changes_and_physical_ctrl() {
        let mut state = HookState::new(channel().0, channel().0);
        let ctrl = VK_LCONTROL.0;
        SENT.with(|s| s.borrow_mut().clear());
        assert!(state.caps(true, Some(ctrl)));
        assert!(state.caps(false, None));
        assert!(!state.held().ctrl);
        assert!(state.caps(true, Some(ctrl)));
        assert!(state.handle(physical(ctrl, true)));
        assert!(state.caps(false, None));
        assert!(state.held().ctrl);
        assert!(!state.handle(physical(ctrl, false)));
        assert!(!state.held().ctrl);
        SENT.with(|s| assert_eq!(*s.borrow(), [(ctrl, false), (ctrl, true), (ctrl, false)]));
    }

    #[test]
    fn recovery_uses_a_stable_sign_in_time() {
        let time = identity::logon_time().unwrap();
        assert!(time > 0);
        assert_eq!(identity::logon_time().unwrap(), time);
    }

    #[test]
    fn successive_desktops_repeat_and_missed_release() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Win, Overrides::new(), vec![], None);
        let (sender, actions) = channel();
        let mut state = HookState::new(sender, channel().0);
        let one = u16::from(b'1');
        let two = u16::from(b'2');
        assert!(state.press(two, WIN));
        assert!(state.press(two, WIN));
        assert!(state.handle(physical(two, false)));
        assert!(state.press(one, WIN));
        // First 1-up is missing. A fresh Win+1 must still work.
        state.release_modifier(VK_LWIN);
        assert!(state.press(one, WIN));
        assert!(state.handle(physical(one, false)));
        assert!(state.press(two, WIN));
        state.reset();
        assert!(state.press(two, WIN));
        assert_eq!(
            actions
                .try_iter()
                .map(|(_, action)| action)
                .collect::<Vec<_>>(),
            [2, 1, 1, 2, 2].map(Action::Goto)
        );
    }

    #[test]
    fn a_fresh_modifier_clears_a_chord_with_both_releases_missing() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Win, Overrides::new(), vec![], None);
        let (sender, actions) = channel();
        let mut state = HookState::new(sender, channel().0);
        let key = u16::from(b'D');
        assert!(state.press(key, WIN));
        assert!(!state.handle(physical(VK_LWIN.0, true)));
        assert!(state.press(key, WIN));
        assert_eq!(actions.try_iter().count(), 2);
    }

    #[test]
    fn win_shortcuts_work_when_windows_never_saw_win() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Win, Overrides::new(), vec![], None);
        let (sender, actions) = channel();
        let mut state = HookState::new(sender, channel().0);
        let one = u16::from(b'1');
        // Emacs swallows Win after this hook, so GetAsyncKeyState never reports it.
        sent_keys();
        assert!(!state.handle(physical(VK_LWIN.0, true)));
        assert!(state.handle(physical(one, true)));
        assert!(state.handle(physical(one, false)));
        assert_eq!(sent_keys(), MASK);
        assert!(!state.handle(physical(VK_LWIN.0, false)));
        assert_eq!(sent_keys(), MASK);
        assert_eq!(
            actions
                .try_iter()
                .map(|(_, action)| action)
                .collect::<Vec<_>>(),
            [Action::Goto(1)]
        );
    }

    #[test]
    fn a_win_tap_sends_the_mask_key_with_the_release() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Win, Overrides::new(), vec![], None);
        let mut state = HookState::new(channel().0, channel().0);
        sent_keys();
        assert!(!state.handle(physical(VK_LWIN.0, true)));
        assert_eq!(sent_keys(), []);
        assert!(!state.handle(physical(VK_LWIN.0, false)));
        assert_eq!(sent_keys(), MASK);
    }

    #[test]
    fn explorers_shortcuts_work_only_while_aeos_has_the_desktop() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Alt, Overrides::new(), vec![], None);
        assert_eq!(pressed(b'E'), None);
        desktop::set_replaced(true);
        assert_eq!(pressed(b'E'), Some(Action::Files));
        assert_eq!(pressed(b'S'), Some(Action::Launcher));
        let (sender, actions) = channel();
        let mut state = HookState::new(sender, channel().0);
        sent_keys();
        assert!(!state.handle(physical(VK_LCONTROL.0, true)));
        assert!(state.handle(physical(VK_ESCAPE.0, true)));
        assert_eq!(actions.try_recv().unwrap().1, Action::Launcher);
        assert_eq!(sent_keys(), [(MASK_KEY, false), (MASK_KEY, true)]);
        state.handle(physical(VK_LCONTROL.0, false));
        assert!(!state.handle(physical(VK_LMENU.0, true)));
        assert!(state.handle(physical(VK_TAB.0, true)));
        assert!(!state.handle(physical(VK_LMENU.0, false)));
        assert_eq!(sent_keys(), [MASK, MASK].concat());
        let switcher = [SwitcherStep::Next, SwitcherStep::Commit].map(Action::Switcher);
        assert!(actions.try_iter().map(|(_, action)| action).eq(switcher));
        desktop::set_replaced(false);
        assert_eq!(pressed(b'E'), None);
    }

    #[test]
    fn a_win_tap_opens_the_launcher_only_without_explorer_and_other_keys() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Alt, Overrides::new(), vec![], None);
        let (sender, actions) = channel();
        let mut state = HookState::new(sender, channel().0);
        let mut tap = |between: &dyn Fn(&mut HookState)| {
            state.handle(physical(VK_LWIN.0, true));
            state.handle(physical(VK_LWIN.0, true));
            between(&mut state);
            state.handle(physical(VK_LWIN.0, false));
            actions.try_iter().count() == 1
        };
        let nothing = |_: &mut HookState| {};
        desktop::set_replaced(true);
        assert!(!tap(&nothing));
        WIN_TAP_OPENS_LAUNCHER.store(true, Ordering::SeqCst);
        assert!(tap(&nothing));
        assert!(!tap(&|state| {
            state.handle(physical(u16::from(b'Q'), true));
            state.handle(physical(u16::from(b'Q'), false));
        }));
        assert!(!tap(&|state| {
            state.handle(physical(VK_LSHIFT.0, true));
            state.handle(physical(VK_LSHIFT.0, false));
        }));
        assert!(!tap(&|state| {
            state.handle_mouse(WM_LBUTTONDOWN, Point { x: 0, y: 0 });
        }));
        assert!(tap(&nothing));
        desktop::set_replaced(false);
        assert!(!tap(&nothing));
        WIN_TAP_OPENS_LAUNCHER.store(false, Ordering::SeqCst);
    }

    #[test]
    fn a_sent_win_tap_stays_a_combination() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Win, Overrides::new(), vec![], None);
        let mut state = HookState::new(channel().0, channel().0);
        sent_keys();
        assert!(!state.handle(simulated(VK_LWIN.0, true)));
        assert!(state.handle(simulated(VK_LWIN.0, false)));
        assert_eq!(sent_keys(), [MASK[0], MASK[1], (VK_LWIN.0, true)]);
    }

    #[test]
    fn recording_takes_the_next_chord_instead_of_running_it() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        use_bindings(Modifier::Win, Overrides::new(), vec![], None);
        let (sender, actions) = channel();
        let mut state = HookState::new(sender, channel().0);
        let (recorder, recorded) = channel();
        *RECORDING.lock().unwrap() = Some(recorder);
        assert!(!state.press(u16::from(b'A'), Held::default()));
        assert!(state.press(u16::from(b'D'), WIN));
        assert_eq!(
            recorded.try_recv().unwrap(),
            Some(Chord::parse("Win+D").unwrap())
        );
        assert!(RECORDING.lock().unwrap().is_none());
        assert_eq!(actions.try_iter().count(), 0);
    }

    fn saved_keys(key: &str, error: Option<&str>) -> settings::Keys {
        settings::Keys {
            modifier: Modifier::Win,
            overrides: [("close".to_owned(), Some(key.to_owned()))].into(),
            win_tap_opens_launcher: false,
            shell: vec![],
            error: error.map(Into::into),
        }
    }

    fn pressed(key: u8) -> Option<Action> {
        let (sender, actions) = channel();
        HookState::new(sender, channel().0).press(u16::from(key), WIN);
        actions.try_recv().ok().map(|(_, action)| action)
    }

    #[test]
    fn a_second_recording_is_refused_and_the_first_gets_its_key() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        let first = thread::spawn(|| wait_for_chord(Duration::from_secs(5)).unwrap());
        while RECORDING.lock().unwrap().is_none() {
            thread::sleep(Duration::from_millis(1));
        }
        assert!(wait_for_chord(Duration::ZERO).is_err());
        assert_eq!(pressed(b'D'), None);
        assert_eq!(first.join().unwrap(), Some(Chord::parse("Win+D").ok()));
        assert_eq!(wait_for_chord(Duration::ZERO).unwrap(), None);
        assert!(RECORDING.lock().unwrap().is_none());
    }

    #[test]
    fn an_unreadable_settings_file_keeps_the_current_shortcuts() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        *BINDINGS.lock().unwrap() = None;
        use_settings(Err("unreadable".into()));
        assert_eq!(pressed(b'Y'), None);
        assert!(status()["bindingError"].is_string());
        use_settings(Ok(saved_keys("Win+Y", None)));
        assert_eq!(pressed(b'Y'), Some(Action::Close));
        assert!(status()["bindingError"].is_null());
        use_settings(Err("unreadable".into()));
        assert_eq!(pressed(b'Y'), Some(Action::Close));
        assert!(status()["bindingError"].is_string());
        use_settings(Ok(saved_keys("Win+U", None)));
        assert_eq!(pressed(b'Y'), None);
        assert!(status()["bindingError"].is_null());
    }

    #[test]
    fn startup_turns_on_recorded_changes_and_keeps_the_settings_error() -> Result<()> {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        let missing = std::env::temp_dir().join("aeos-no-journal");
        let mut journal = journal::State::load_from(missing.clone(), missing)?;
        for change in [Change::PowerUserKey, Change::OverviewKey] {
            let aeos_agent_core::Step::Apply(entry) =
                aeos_agent_core::apply(change, aeos_agent_core::Value::Absent, None)
            else {
                panic!("Expected a new record");
            };
            journal.entries.insert(change, entry);
        }
        load(Ok(journal), Ok(saved_keys("Win+Y", Some("invalid"))));
        assert_eq!(pressed(b'X'), Some(Action::PowerUser));
        assert_eq!(pressed(VK_TAB.0 as u8), Some(Action::Overview));
        assert_eq!(pressed(b'Y'), Some(Action::Close));
        let error = status()["bindingError"].clone();
        assert!(error.as_str().is_some_and(|e| e.ends_with("invalid")));
        for change in [Change::PowerUserKey, Change::OverviewKey] {
            set_feature(change, false);
        }
        assert_eq!(pressed(b'X'), None);
        assert_eq!(status()["bindingError"], error);
        Ok(())
    }

    #[test]
    fn a_reader_can_finish_while_the_hook_uses_new_shortcuts() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        reload_from(|| Ok(saved_keys("Win+Y", None)));
        let (release, wait) = channel();
        let (started, ready) = channel();
        let reader = thread::spawn(move || {
            with_bindings(|b| {
                started.send(()).unwrap();
                wait.recv_timeout(Duration::from_secs(3)).unwrap();
                b.overrides.clone()
            })
        });
        ready.recv().unwrap();
        reload_from(|| Ok(saved_keys("Win+U", None)));
        assert_eq!(pressed(b'U'), Some(Action::Close));
        assert_eq!(pressed(b'Y'), None);
        release.send(()).unwrap();
        assert_eq!(
            reader.join().unwrap().unwrap(),
            saved_keys("Win+Y", None).overrides
        );
    }

    #[test]
    fn changing_a_feature_never_brings_back_older_bindings() {
        let _shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        reload_from(|| Ok(saved_keys("Win+Y", None)));
        let done = std::sync::Arc::new(AtomicBool::new(false));
        let stop = done.clone();
        let changes = thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                set_feature(Change::PowerUserKey, true);
                set_feature(Change::PowerUserKey, false);
            }
        });
        let stale = (0..20).any(|turn| {
            let (keys, key) = [("Win+Y", b'Y'), ("Win+U", b'U')][turn % 2];
            reload_from(|| Ok(saved_keys(keys, None)));
            thread::sleep(Duration::from_micros(200));
            pressed(key) != Some(Action::Close)
        });
        done.store(true, Ordering::SeqCst);
        changes.join().unwrap();
        assert!(!stale);
    }

    #[test]
    fn hook_loop_retries_failed_installs_and_respects_recovery() {
        // Real message loop, without intercepting input on the test machine.
        let (attempt, attempts) = channel();
        let fail = std::sync::Arc::new(AtomicBool::new(true));
        let failed = fail.clone();
        let hook = thread::spawn(move || {
            let state = HookState::new(channel().0, channel().0);
            run_hook(state, 50, || {
                let failure = failed.load(Ordering::SeqCst);
                attempt.send(failure).unwrap();
                if failure {
                    Err("test failure".into())
                } else {
                    Ok(Hooks(vec![]))
                }
            })
            .unwrap_err();
        });
        let tick = || attempts.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(tick());
        assert!(tick());
        assert!(!is_active());
        fail.store(false, Ordering::SeqCst);
        while tick() {}
        assert!(attempts.recv_timeout(Duration::from_millis(250)).is_err());
        assert!(is_active());
        fail.store(true, Ordering::SeqCst);
        assert!(restart().is_err());
        assert!(is_active());
        assert!(status()["hookError"].is_string());
        fail.store(false, Ordering::SeqCst);
        assert!(restart().unwrap()["hookError"].is_null());
        DISABLED.set(RECOVERY).unwrap();
        assert!(restart().is_err());
        assert!(!is_active());
        let id = HOOK_THREAD.get().unwrap().0;
        unsafe { PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0)).unwrap() };
        hook.join().unwrap();
    }
}
