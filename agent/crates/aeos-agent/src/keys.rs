//! The keyboard hook. It owns every Aeos binding, runs each through a fixed wakuc command, and
//! keeps a lone Win tap from opening Start. A crash guard skips the hook after repeated failed
//! shell starts, and Win+Ctrl+Alt+Backspace turns it off until the next sign-in.

use crate::{Result, identity};
use aeos_agent_core::keys::{self, Action, Held, Modifier};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    fs,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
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

enum Message {
    Run(Action),
    Recover,
}

struct HookState {
    sender: Sender<Message>,
    /// Keys whose key-down the hook swallowed, so their key-up is swallowed too.
    swallowed: [bool; 256],
    /// A binding fired while a modifier was held, so its release must not reach apps alone.
    combined: bool,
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
    let bindings: Vec<Value> = keys::describe(modifier())
        .into_iter()
        .map(|(keys, action)| json!({"keys":keys, "action":action}))
        .collect();
    json!({"ok":true, "active":ACTIVE.load(Ordering::SeqCst), "modifier":modifier(),
        "recovery":"Win+Ctrl+Alt+Backspace", "bindings":bindings})
}

fn wakuc(args: &[String]) -> Result<String> {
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
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(key),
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

impl HookState {
    /// Handles one key event and returns true when it must not reach Windows or apps.
    fn handle(&mut self, down: bool, key: u16) -> bool {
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
        } else if let Some(action) = keys::action(modifier(), held, key) {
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

fn install() -> Result<HHOOK> {
    unsafe {
        let module = GetModuleHandleW(None)?;
        Ok(SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(hook_proc),
            Some(module.into()),
            0,
        )?)
    }
}

fn run_hook(sender: Sender<Message>) -> Result<()> {
    HOOK.with(|state| {
        *state.borrow_mut() = Some(HookState {
            sender,
            swallowed: [false; 256],
            combined: false,
        })
    });
    let mut hook = install()?;
    unsafe {
        SetTimer(None, 0, REINSTALL_MS, None);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.message == WM_TIMER {
                let next = install()?;
                let _ = UnhookWindowsHookEx(hook);
                hook = next;
            }
        }
    }
    Ok(())
}

fn run_actions(receiver: std::sync::mpsc::Receiver<Message>) {
    for message in receiver {
        let _ = match message {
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

/// Waits for the shell after sign-in and counts the start as good or failed.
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

/// Starts the hook, its action worker and the crash guard, unless the guard has tripped.
pub fn start() {
    reload();
    let failures = failed_starts();
    thread::spawn(move || watch_shell_start(failures));
    if failures >= GUARD_LIMIT {
        return;
    }
    let (sender, receiver) = channel();
    thread::spawn(move || run_actions(receiver));
    ACTIVE.store(true, Ordering::SeqCst);
    thread::spawn(move || {
        if run_hook(sender).is_err() {
            ACTIVE.store(false, Ordering::SeqCst);
        }
    });
}
