//! Keeps the windows Aeos floats above other windows. waku's tiler doesn't say which windows
//! float, and a tiled window that takes the focus covers them. So the agent records the windows
//! it floats itself, through Super+drag and the float binding, and raises them whenever another
//! top-level window takes the focus. Windows that waku floats on its own, through float rules or
//! a title-bar drag, are not recorded.

use std::sync::Mutex;
use windows::Win32::{
    Foundation::HWND,
    UI::{Accessibility::*, WindowsAndMessaging::*},
};

/// Window handles, as numbers so the list can be shared between threads.
static FLOATS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

pub fn record(window: HWND, floating: bool) {
    let Ok(mut floats) = FLOATS.lock() else {
        return;
    };
    floats.retain(|&handle| handle != window.0 as isize);
    if floating {
        floats.push(window.0 as isize);
    }
}

/// Records the focused window from what `wakuc tile toggle` or `tile float` answered.
pub fn record_answer(window: HWND, answer: &str) {
    match answer.trim() {
        "ok: floating" | "ok: unchanged" => record(window, true),
        "ok: tiled" => record(window, false),
        _ => {}
    }
}

unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    window: HWND,
    object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    // Only a top-level window of its own covers the floats. An owned window, such as a dialog,
    // stays above its owner anyway.
    let owned = unsafe { GetWindow(window, GW_OWNER) }.is_ok_and(|owner| !owner.is_invalid());
    if !crate::keys::is_active() || object != OBJID_WINDOW.0 || owned {
        return;
    }
    let Ok(mut floats) = FLOATS.lock() else {
        return;
    };
    floats.retain(|&handle| unsafe { IsWindow(Some(HWND(handle as _))) }.as_bool());
    if floats.contains(&(window.0 as isize)) {
        return;
    }
    for &handle in floats.iter() {
        let float = HWND(handle as _);
        if unsafe { !IsWindowVisible(float).as_bool() || IsIconic(float).as_bool() } {
            continue;
        }
        // Asynchronous, so a hung window can't stall the hook thread.
        unsafe {
            let _ = SetWindowPos(
                float,
                Some(HWND_TOP),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
            );
        }
    }
}

/// Watches focus changes. Call it on a thread that runs a message loop.
pub fn watch() -> HWINEVENTHOOK {
    unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    }
}
