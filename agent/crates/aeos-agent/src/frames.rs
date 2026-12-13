//! Window frames that follow the theme: the focus border, square corners, and title bar
//! colors. Windows draws them through DWM attributes, which work on other processes' windows
//! (checked on build 26300). A thread with its own message loop watches focus changes and newly
//! shown windows. The journal is the only source of what is on, as for the hook changes.
//!
//! Some apps, such as Electron apps, set their own border color right after they gain or lose
//! focus (seen on build 26300). So after a focus change the agent sets both windows again a few
//! times.

use aeos_agent_core::{Change, Value};
use std::{cell::Cell, sync::Mutex, thread};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM},
        Graphics::Dwm::*,
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::BOOL,
};

#[derive(Clone, Copy, Default)]
struct Frames {
    /// Focused and other windows, as 0xRRGGBB.
    border: Option<(u32, u32)>,
    /// Title bar and title text, as 0xRRGGBB.
    title: Option<(u32, u32)>,
    square: bool,
}

static FRAMES: Mutex<Frames> = Mutex::new(Frames {
    border: None,
    title: None,
    square: false,
});

/// DWM takes colors as COLORREF, 0x00BBGGRR.
fn colorref(rgb: u32) -> u32 {
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

fn set_attribute(window: HWND, attribute: DWMWINDOWATTRIBUTE, value: u32) {
    // A window that closed meanwhile, or one DWM doesn't frame, just refuses.
    unsafe {
        let _ = DwmSetWindowAttribute(
            window,
            attribute,
            (&raw const value).cast(),
            size_of::<u32>() as u32,
        );
    }
}

/// Which attributes to set. Only the changes that are on, plus one just turned off, so an app's
/// own frame colors stay while Aeos doesn't change them.
#[derive(Clone, Copy)]
struct Touch {
    border: bool,
    title: bool,
    corners: bool,
}

impl Touch {
    fn on(frames: Frames) -> Self {
        Self {
            border: frames.border.is_some(),
            title: frames.title.is_some(),
            corners: frames.square,
        }
    }

    fn with(mut self, change: Change) -> Self {
        match change {
            Change::FocusBorder => self.border = true,
            Change::ThemedTitleBars => self.title = true,
            Change::SquareCorners => self.corners = true,
            _ => (),
        }
        self
    }
}

fn frame(window: HWND, frames: Frames, focused: bool, touch: Touch) {
    let default = DWMWA_COLOR_DEFAULT;
    if touch.border {
        let (focus, other) = frames.border.map_or((default, default), |(focus, other)| {
            (colorref(focus), colorref(other))
        });
        set_attribute(
            window,
            DWMWA_BORDER_COLOR,
            if focused { focus } else { other },
        );
    }
    if touch.title {
        let (bar, text) = frames.title.map_or((default, default), |(bar, text)| {
            (colorref(bar), colorref(text))
        });
        set_attribute(window, DWMWA_CAPTION_COLOR, bar);
        set_attribute(window, DWMWA_TEXT_COLOR, text);
    }
    if touch.corners {
        let corners = if frames.square {
            DWMWCP_DONOTROUND
        } else {
            DWMWCP_DEFAULT
        };
        set_attribute(window, DWMWA_WINDOW_CORNER_PREFERENCE, corners.0 as u32);
    }
}

fn current() -> Frames {
    FRAMES.lock().map(|frames| *frames).unwrap_or_default()
}

fn is_on(frames: Frames) -> bool {
    frames.border.is_some() || frames.title.is_some() || frames.square
}

/// Frames every shown top-level window. Turning a change off resets its attribute this way too.
fn frame_all(frames: Frames, touch: Touch) {
    unsafe extern "system" fn each(window: HWND, both: LPARAM) -> BOOL {
        let (frames, touch) = unsafe { *(both.0 as *const (Frames, Touch)) };
        if unsafe { IsWindowVisible(window).as_bool() } {
            frame(
                window,
                frames,
                window == unsafe { GetForegroundWindow() },
                touch,
            );
        }
        true.into()
    }
    let both = (frames, touch);
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM((&raw const both) as isize));
    }
}

fn pair(value: &Value) -> Option<(u32, u32)> {
    match value {
        Value::Numbers(colors) if colors.len() == 2 => Some((colors[0], colors[1])),
        _ => None,
    }
}

/// What a frame change holds now: its colors, 1 for square corners, or Absent when off.
pub fn read(change: Change) -> Value {
    let frames = current();
    let colors =
        |pair: Option<(u32, u32)>| pair.map_or(Value::Absent, |(a, b)| Value::Numbers(vec![a, b]));
    match change {
        Change::FocusBorder => colors(frames.border),
        Change::ThemedTitleBars => colors(frames.title),
        Change::SquareCorners if frames.square => Value::Number(1),
        _ => Value::Absent,
    }
}

pub fn write(change: Change, value: &Value) -> crate::Result<()> {
    let valid =
        matches!(value, Value::Absent) || pair(value).is_some() || *value == Value::Number(1);
    if !valid {
        return Err("Invalid value for a window frame".into());
    }
    let frames = {
        let mut frames = FRAMES
            .lock()
            .map_err(|_| "Window frame state is unavailable")?;
        match change {
            Change::FocusBorder => frames.border = pair(value),
            Change::ThemedTitleBars => frames.title = pair(value),
            Change::SquareCorners => frames.square = *value == Value::Number(1),
            _ => return Err("Not a window frame change".into()),
        }
        *frames
    };
    frame_all(frames, Touch::on(frames).with(change));
    Ok(())
}

static FOCUSED: Mutex<isize> = Mutex::new(0);
/// The window that lost focus last, set again with the focused one.
static UNFOCUSED: Mutex<isize> = Mutex::new(0);

const REPEAT_MS: u32 = 150;
const REPEATS: u32 = 4;

thread_local! {
    static REPEATS_LEFT: Cell<u32> = const { Cell::new(0) };
    /// The thread timer's id, reused so focus changes in a row share one timer.
    static TIMER: Cell<usize> = const { Cell::new(0) };
}

fn stored(window: &Mutex<isize>) -> Option<HWND> {
    let window = HWND(*window.lock().ok()? as _);
    unsafe { IsWindow(Some(window)).as_bool() }.then_some(window)
}

/// Sets the last focus change's windows again, for apps that reset their own border.
fn repeat_focus() {
    let frames = current();
    if is_on(frames) {
        if let Some(window) = stored(&UNFOCUSED) {
            frame(window, frames, false, Touch::on(frames));
        }
        if let Some(window) = stored(&FOCUSED) {
            frame(window, frames, true, Touch::on(frames));
        }
    }
    REPEATS_LEFT.with(|left| left.set(left.get().saturating_sub(1)));
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    let frames = current();
    if !is_on(frames) || object != OBJID_WINDOW.0 || child != CHILDID_SELF as i32 {
        return;
    }
    if unsafe { GetAncestor(window, GA_ROOT) } != window {
        return;
    }
    if event == EVENT_SYSTEM_FOREGROUND {
        let previous = FOCUSED
            .lock()
            .map(|mut focused| std::mem::replace(&mut *focused, window.0 as isize));
        if let Ok(previous) = previous
            && previous != 0
            && previous != window.0 as isize
        {
            if let Ok(mut unfocused) = UNFOCUSED.lock() {
                *unfocused = previous;
            }
            if unsafe { IsWindow(Some(HWND(previous as _))).as_bool() } {
                frame(HWND(previous as _), frames, false, Touch::on(frames));
            }
        }
        frame(window, frames, true, Touch::on(frames));
        // The callback runs on the frames thread, so the timer's messages come to its loop.
        REPEATS_LEFT.with(|left| left.set(REPEATS));
        TIMER.with(|timer| timer.set(unsafe { SetTimer(None, timer.get(), REPEAT_MS, None) }));
    } else {
        let focused = window == unsafe { GetForegroundWindow() };
        frame(window, frames, focused, Touch::on(frames));
    }
}

/// Loads what the journal turned on and starts watching windows.
pub fn start(journal: &aeos_agent_core::Journal) {
    for change in [
        Change::FocusBorder,
        Change::ThemedTitleBars,
        Change::SquareCorners,
    ] {
        if let Some(entry) = journal.get(&change) {
            let _ = write(change, &entry.applied);
        }
    }
    thread::spawn(|| unsafe {
        // Out of context, so both run on this thread's message loop.
        let _focus = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let _shown = SetWinEventHook(
            EVENT_OBJECT_SHOW,
            EVENT_OBJECT_SHOW,
            None,
            Some(on_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            if message.message == WM_TIMER && message.hwnd.is_invalid() {
                repeat_focus();
                if REPEATS_LEFT.with(Cell::get) == 0 {
                    let _ = KillTimer(None, message.wParam.0);
                    TIMER.with(|timer| timer.set(0));
                }
                continue;
            }
            DispatchMessageW(&message);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_become_colorrefs() {
        assert_eq!(colorref(0xD6C99A), 0x9AC9D6);
    }
}
