//! Pauses Windows' focus follows mouse (active window tracking) while Aeos moves windows under a
//! still pointer. Windows sends a mouse move when the window under the pointer changes, and focus
//! follows mouse acts on it like a real one. A new tile then lost the focus to the window under a
//! hidden pointer (seen on build 26300).
//!
//! A pause changes only the in-memory value, never the saved one. The next real mouse move ends
//! it, and so do a catalog write, the window manager stopping, and the next sign-in.

use std::{
    ffi::c_void,
    sync::{
        Mutex, MutexGuard, TryLockError,
        atomic::{AtomicBool, Ordering},
    },
};
use windows::{
    Win32::UI::WindowsAndMessaging::{
        SPI_GETACTIVEWINDOWTRACKING, SPI_SETACTIVEWINDOWTRACKING, SystemParametersInfoW,
    },
    core::BOOL,
};
use windows_registry::CURRENT_USER;

static PAUSED: AtomicBool = AtomicBool::new(false);
/// Held while the value changes, so a resume can't land inside a pause or a catalog write.
static CHANGING: Mutex<()> = Mutex::new(());

fn lock() -> MutexGuard<'static, ()> {
    CHANGING.lock().unwrap_or_else(|e| e.into_inner())
}

fn is_on() -> bool {
    let mut on = BOOL(0);
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETACTIVEWINDOWTRACKING,
            0,
            Some((&raw mut on).cast()),
            Default::default(),
        )
    };
    read.is_ok() && on.as_bool()
}

/// Sets the in-memory value only.
fn set(on: bool) -> bool {
    unsafe {
        SystemParametersInfoW(
            SPI_SETACTIVEWINDOWTRACKING,
            0,
            Some(usize::from(on) as *mut c_void),
            Default::default(),
        )
    }
    .is_ok()
}

pub fn is_paused() -> bool {
    PAUSED.load(Ordering::SeqCst)
}

/// Turns focus follows mouse off until the next real mouse move, if it's on. Needs the mouse hook
/// to end the pause.
pub fn pause() {
    if is_paused() || !crate::keys::is_active() {
        return;
    }
    let _changing = lock();
    if !is_paused() && is_on() && set(false) {
        PAUSED.store(true, Ordering::SeqCst);
    }
}

/// Called by the mouse hook for each real move, so it never waits. A move while the lock is held
/// leaves the pause for the next move.
pub fn resume() {
    if !is_paused() {
        return;
    }
    let _changing = match CHANGING.try_lock() {
        Ok(guard) => guard,
        Err(TryLockError::Poisoned(e)) => e.into_inner(),
        Err(TryLockError::WouldBlock) => return,
    };
    if is_paused() && set(true) {
        PAUSED.store(false, Ordering::SeqCst);
    }
}

/// Ends any pause, then runs `change` with no pause able to start, so it reads and writes the
/// real value.
pub fn unpaused<T>(change: impl FnOnce() -> T) -> T {
    let _changing = lock();
    if is_paused() && set(true) {
        PAUSED.store(false, Ordering::SeqCst);
    }
    change()
}

/// Ends a pause an earlier agent left behind: focus follows mouse saved as on but off in memory.
/// Bit 0 of `UserPreferencesMask` holds the saved value (it matched on build 26300).
pub fn restore_saved() {
    let saved_on = CURRENT_USER
        .open(r"Control Panel\Desktop")
        .and_then(|key| key.get_bytes("UserPreferencesMask"))
        .is_ok_and(|mask| mask.first().is_some_and(|byte| byte & 1 == 1));
    if saved_on && !is_on() {
        set(true);
    }
}
