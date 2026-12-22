//! On build 26300, moving windows under a stationary pointer triggers a mouse move
//! that can steal focus from a new tile. Pause active window tracking in memory
//! until the mouse hook sees a real move.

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

pub fn pause() {
    // Tests move windows too, and would leave the developer's own setting off when they exit.
    if cfg!(test) || is_paused() || !crate::keys::is_active() {
        return;
    }
    let _changing = lock();
    if !is_paused() && is_on() && set(false) {
        PAUSED.store(true, Ordering::SeqCst);
    }
}

/// Never block the mouse hook. If the lock is busy, retry on the next move.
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

/// Keep tracking unpaused while the catalog reads or writes the setting.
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
