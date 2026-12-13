use crate::{Result, drag, floats, identity};
use aeos_agent_core::{
    Change, Features, HOOK_CHANGES,
    drag::Point,
    keys::{self, Action, Held, Modifier, SwitcherStep},
};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    fs,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    System::{LibraryLoader::GetModuleHandleW, Threading::CREATE_NO_WINDOW},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

/// Failed shell starts in a row after which the hook stays off.
const GUARD_LIMIT: u32 = 3;
/// How long a sign-in waits for the shell before it counts as a failed start.
const GUARD_WAIT: Duration = Duration::from_secs(120);
/// Windows silently removes a hook that is too slow, and nothing reports it, so it is
/// installed again this often.
const REINSTALL_MS: u32 = 60_000;
/// An unassigned virtual key. Pressed before Win is released, it keeps Start closed.
const MASK_KEY: u16 = 0xE8;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static MODIFIER: Mutex<Modifier> = Mutex::new(Modifier::Win);
/// The hook changes that are on, as `Features` bits. The journal is their only source.
static FEATURES: AtomicU32 = AtomicU32::new(0);

/// Whether the hook handles input. Recovery and the crash guard turn it off.
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

pub fn features() -> Features {
    Features(FEATURES.load(Ordering::SeqCst))
}

pub fn set_feature(change: Change, on: bool) {
    FEATURES.store(features().with(change, on).0, Ordering::SeqCst);
}

enum Message {
    Run(Action),
    Recover,
}

struct HookState {
    sender: Sender<Message>,
    drags: Sender<drag::Message>,
    /// Keys whose key-down the hook swallowed, so their key-up is swallowed too.
    swallowed: [bool; 256],
    /// A binding fired while a modifier was held, so its release must not reach apps alone.
    combined: bool,
    /// The button-up message that ends the current Super+drag.
    drag_release: Option<u32>,
    /// Alt+Tab opened the switcher, so releasing Alt switches windows.
    switcher_open: bool,
}

thread_local! {
    static HOOK: RefCell<Option<HookState>> = const { RefCell::new(None) };
}

fn local_app_data() -> Result<PathBuf> {
    Ok(PathBuf::from(
        std::env::var_os("LOCALAPPDATA").ok_or("Missing LOCALAPPDATA")?,
    ))
}

/// Reads the keys modifier from the user's settings. The file is untrusted, and anything other
/// than a known modifier means the default.
fn read_modifier() -> Modifier {
    let path = match local_app_data() {
        Ok(folder) => folder.join(r"aeos\settings.json"),
        Err(_) => return Modifier::default(),
    };
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|settings| serde_json::from_value(settings["keys"]["modifier"].clone()).ok())
        .unwrap_or_default()
}

fn modifier() -> Modifier {
    *MODIFIER.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn reload() -> Value {
    *MODIFIER.lock().unwrap_or_else(|e| e.into_inner()) = read_modifier();
    status()
}

pub fn status() -> Value {
    let bindings: Vec<Value> = keys::describe(modifier(), features())
        .into_iter()
        .map(|(keys, action)| json!({"keys":keys, "action":action}))
        .collect();
    json!({"ok":true, "active":ACTIVE.load(Ordering::SeqCst), "modifier":modifier(),
        "recovery":"Win+Ctrl+Alt+Backspace", "bindings":bindings})
}

pub(crate) fn wakuc(args: &[String]) -> Result<String> {
    let folder = local_app_data()?;
    let output = Command::new(folder.join(r"Microsoft\WindowsApps\wakuc.exe"))
        .arg("--config-home")
        .arg(folder.join(r"Programs\aeos"))
        .args(args)
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr)
            .trim()
            .to_owned()
            .into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn is_held(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

fn held() -> Held {
    Held {
        win: is_held(VK_LWIN) || is_held(VK_RWIN),
        alt: is_held(VK_MENU),
        ctrl: is_held(VK_CONTROL),
        shift: is_held(VK_SHIFT),
    }
}

fn key_input(key: u16, up: bool) -> INPUT {
    // Some apps read scan codes rather than virtual keys.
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
                ..Default::default()
            },
        },
    }
}

/// Releases a modifier after the mask key, so Windows sees a combination instead of a lone tap.
fn release_masked(key: u16) {
    let inputs = [
        key_input(MASK_KEY, false),
        key_input(MASK_KEY, true),
        key_input(key, true),
    ];
    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

pub(crate) fn send_key(key: u16, up: bool) {
    unsafe {
        SendInput(&[key_input(key, up)], size_of::<INPUT>() as i32);
    }
}

impl HookState {
    /// Handles one key event and returns true when it must not reach Windows or apps.
    fn handle(&mut self, down: bool, key: u16) -> bool {
        if key == keys::VK_CAPITAL
            && let Some(target) = keys::caps_lock_target(features())
        {
            // The hook skips injected input, so the sent key can't loop back here.
            send_key(target, !down);
            return true;
        }
        let virtual_key = VIRTUAL_KEY(key);
        let is_win = virtual_key == VK_LWIN || virtual_key == VK_RWIN;
        let is_modifier = is_win
            || [
                VK_MENU,
                VK_LMENU,
                VK_RMENU,
                VK_CONTROL,
                VK_LCONTROL,
                VK_RCONTROL,
                VK_SHIFT,
                VK_LSHIFT,
                VK_RSHIFT,
            ]
            .contains(&virtual_key);
        if is_modifier {
            let is_alt = [VK_MENU, VK_LMENU, VK_RMENU].contains(&virtual_key);
            if !down && is_alt && std::mem::take(&mut self.switcher_open) {
                let _ = self
                    .sender
                    .send(Message::Run(Action::Switcher(SwitcherStep::Commit)));
            }
            // With Win as the modifier a lone Win tap does nothing; Ctrl+Esc still opens Start.
            if !down && ((is_win && modifier() == Modifier::Win) || self.combined) {
                self.combined = false;
                release_masked(key);
                return true;
            }
            return false;
        }
        let index = usize::from(key & 0xFF);
        if !down {
            return std::mem::take(&mut self.swallowed[index]);
        }
        let held = held();
        let message = if keys::is_recovery(held, key) {
            Message::Recover
        } else if let Some(action) =
            keys::switcher_action(features(), held, key, self.switcher_open)
                .or_else(|| keys::action(modifier(), held, key))
                .or_else(|| keys::windows_key_action(modifier(), features(), held, key))
        {
            if let Action::Switcher(step) = action {
                self.switcher_open = step != SwitcherStep::Cancel;
            }
            Message::Run(action)
        } else {
            return false;
        };
        // A held key repeats its key-down; run the action once per press.
        if !self.swallowed[index] {
            let _ = self.sender.send(message);
        }
        self.swallowed[index] = true;
        self.combined = true;
        true
    }

    /// Handles one mouse event and returns true when it must not reach Windows or apps.
    fn handle_mouse(&mut self, message: u32, point: Point) -> bool {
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
        if !pressed
            || !features().contains(Change::SuperDrag)
            || !keys::modifier_held(modifier(), held())
        {
            return false;
        }
        let resize = message == WM_RBUTTONDOWN;
        self.drag_release = Some(if resize { WM_RBUTTONUP } else { WM_LBUTTONUP });
        self.combined = true;
        let _ = self.drags.send(drag::Message::Begin { point, resize });
        true
    }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && ACTIVE.load(Ordering::SeqCst) {
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if (info.flags & LLKHF_INJECTED).0 == 0 {
            let message = wparam.0 as u32;
            let down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
            let swallow = HOOK.with(|state| {
                state
                    .borrow_mut()
                    .as_mut()
                    .is_some_and(|state| state.handle(down, info.vkCode as u16))
            });
            if swallow {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && ACTIVE.load(Ordering::SeqCst) {
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        if info.flags & LLMHF_INJECTED == 0 {
            let point = Point {
                x: info.pt.x,
                y: info.pt.y,
            };
            let swallow = HOOK.with(|state| {
                state
                    .borrow_mut()
                    .as_mut()
                    .is_some_and(|state| state.handle_mouse(wparam.0 as u32, point))
            });
            if swallow {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Installs the keyboard and mouse hooks on the calling thread.
fn install() -> Result<[HHOOK; 2]> {
    unsafe {
        let module = GetModuleHandleW(None)?;
        let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), Some(module.into()), 0)?;
        match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), Some(module.into()), 0) {
            Ok(mouse) => Ok([keyboard, mouse]),
            Err(error) => {
                let _ = UnhookWindowsHookEx(keyboard);
                Err(error.into())
            }
        }
    }
}

fn run_hook(sender: Sender<Message>, drags: Sender<drag::Message>) -> Result<()> {
    HOOK.with(|state| {
        *state.borrow_mut() = Some(HookState {
            sender,
            drags,
            swallowed: [false; 256],
            combined: false,
            drag_release: None,
            switcher_open: false,
        })
    });
    let mut hooks = install()?;
    // Out of context, so it runs on this thread's message loop.
    let _focus = floats::watch();
    unsafe {
        SetTimer(None, 0, REINSTALL_MS, None);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.message == WM_TIMER {
                let next = install()?;
                for hook in hooks {
                    let _ = UnhookWindowsHookEx(hook);
                }
                hooks = next;
            }
        }
    }
    Ok(())
}

fn run_actions(receiver: std::sync::mpsc::Receiver<Message>) {
    for message in receiver {
        let _ = match message {
            Message::Run(Action::Float) => wakuc(&Action::Float.wakuc_args()).inspect(|answer| {
                floats::record_answer(unsafe { GetForegroundWindow() }, answer);
            }),
            Message::Run(action) => wakuc(&action.wakuc_args()),
            Message::Recover => {
                ACTIVE.store(false, Ordering::SeqCst);
                wakuc(&["taskbar".into(), "show".into()])
            }
        };
    }
}

fn guard_path() -> Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name(format!("guard-{}.txt", identity::sid()?)))
}

fn failed_starts() -> u32 {
    guard_path()
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

fn watch_shell_start(failures: u32) {
    let deadline = Instant::now() + GUARD_WAIT;
    let started = loop {
        if wakuc(&["status".into()]).is_ok_and(|status| status.contains("error=none")) {
            break true;
        }
        if Instant::now() > deadline {
            break false;
        }
        thread::sleep(Duration::from_secs(2));
    };
    let failures = if started { 0 } else { failures + 1 };
    if failures >= GUARD_LIMIT {
        ACTIVE.store(false, Ordering::SeqCst);
    }
    if let Ok(path) = guard_path() {
        let _ = fs::write(path, failures.to_string());
    }
}

pub fn start() {
    reload();
    if let Ok(state) = crate::journal::State::load() {
        for change in HOOK_CHANGES {
            set_feature(change, state.entries.contains_key(&change));
        }
    }
    let failures = failed_starts();
    thread::spawn(move || watch_shell_start(failures));
    if failures >= GUARD_LIMIT {
        return;
    }
    let (sender, receiver) = channel();
    thread::spawn(move || run_actions(receiver));
    let (drags, drag_receiver) = channel();
    thread::spawn(move || drag::run(drag_receiver));
    ACTIVE.store(true, Ordering::SeqCst);
    thread::spawn(move || {
        if run_hook(sender, drags).is_err() {
            ACTIVE.store(false, Ordering::SeqCst);
        }
    });
}
