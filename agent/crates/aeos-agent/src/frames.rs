//! DWM accepts frame attributes for other processes' windows on build 26300.
//! Some apps reset their borders on focus changes, so retry on both affected windows.
//! This thread also sets Central Command's icon because waku lacks a window icon property.

use crate::identity;
use aeos_agent_core::{Change, Value};
use std::{cell::Cell, sync::Mutex, thread};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT, WPARAM},
        Graphics::{Dwm::*, Gdi::ClientToScreen},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Accessibility::*, HiDpi::*, WindowsAndMessaging::*},
    },
    core::{BOOL, PCWSTR},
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
pub(crate) fn colorref(rgb: u32) -> u32 {
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

pub(crate) fn set_attribute(window: HWND, attribute: DWMWINDOWATTRIBUTE, value: u32) {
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

/// Only touch enabled attributes and those just disabled to preserve app colors.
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

/// Whether the app's content covers the title bar, as in Task Manager. DWM would paint
/// the color behind the top part of the app's taller bar.
fn draws_own_title_bar(window: HWND) -> bool {
    let mut outer = RECT::default();
    let mut content = POINT::default();
    unsafe {
        GetWindowRect(window, &mut outer).is_ok()
            && ClientToScreen(window, &mut content).as_bool()
            && content.y - outer.top < GetSystemMetrics(SM_CYCAPTION)
    }
}

/// Title bar and title text colors as DWM takes them.
fn title_colors(window: HWND, colors: Option<(u32, u32)>) -> (u32, u32) {
    match colors {
        Some((bar, text)) if !draws_own_title_bar(window) => (colorref(bar), colorref(text)),
        _ => (DWMWA_COLOR_DEFAULT, DWMWA_COLOR_DEFAULT),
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
        let (bar, text) = title_colors(window, frames.title);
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

pub fn square_corners() -> bool {
    current().square
}

fn is_on(frames: Frames) -> bool {
    frames.border.is_some() || frames.title.is_some() || frames.square
}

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

const SHELL_TITLE: &str = "Central Command";
/// Icon resource id in aeos.rc.
const ICON_ID: usize = 1;

pub fn is_central_command(window: HWND) -> bool {
    let mut title = [0u16; SHELL_TITLE.len() + 2];
    let length = unsafe { GetWindowTextW(window, &mut title) };
    String::from_utf16_lossy(&title[..length.max(0) as usize]) == SHELL_TITLE
        && identity::is_waku(window)
}

fn set_shell_icon(window: HWND) {
    if !is_central_command(window) {
        return;
    }
    let dpi = match unsafe { GetDpiForWindow(window) } {
        0 => 96,
        dpi => dpi,
    };
    let Ok(module) = (unsafe { GetModuleHandleW(None) }) else {
        return;
    };
    for (kind, width, height) in [
        (ICON_SMALL, SM_CXSMICON, SM_CYSMICON),
        (ICON_BIG, SM_CXICON, SM_CYICON),
    ] {
        // Shared icons stay loaded across repeated window openings.
        let icon = unsafe {
            LoadImageW(
                Some(module.into()),
                PCWSTR(ICON_ID as *const u16),
                IMAGE_ICON,
                GetSystemMetricsForDpi(width, dpi),
                GetSystemMetricsForDpi(height, dpi),
                LR_SHARED,
            )
        };
        if let Ok(icon) = icon {
            // Posted, so a hung window can't stall this thread.
            unsafe {
                let _ = PostMessageW(
                    Some(window),
                    WM_SETICON,
                    WPARAM(kind as usize),
                    LPARAM(icon.0 as isize),
                );
            }
        }
    }
}

fn set_shell_icons() {
    unsafe extern "system" fn each(window: HWND, _: LPARAM) -> BOOL {
        if unsafe { IsWindowVisible(window).as_bool() } {
            set_shell_icon(window);
        }
        true.into()
    }
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(0));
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
static UNFOCUSED: Mutex<isize> = Mutex::new(0);

const REPEAT_MS: u32 = 150;
const REPEATS: u32 = 4;

thread_local! {
    static REPEATS_LEFT: Cell<u32> = const { Cell::new(0) };
    /// Thread timer id, reused so focus changes in a row share one timer.
    static TIMER: Cell<usize> = const { Cell::new(0) };
}

fn stored(window: &Mutex<isize>) -> Option<HWND> {
    let window = HWND(*window.lock().ok()? as _);
    unsafe { IsWindow(Some(window)).as_bool() }.then_some(window)
}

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
    if object != OBJID_WINDOW.0 || child != CHILDID_SELF as i32 {
        return;
    }
    if unsafe { GetAncestor(window, GA_ROOT) } != window {
        return;
    }
    if event == EVENT_OBJECT_SHOW {
        set_shell_icon(window);
    }
    let frames = current();
    if !is_on(frames) {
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
        // Callback runs on the frames thread, so the timer's messages reach its loop.
        REPEATS_LEFT.with(|left| left.set(REPEATS));
        TIMER.with(|timer| timer.set(unsafe { SetTimer(None, timer.get(), REPEAT_MS, None) }));
    } else {
        let focused = window == unsafe { GetForegroundWindow() };
        frame(window, frames, focused, Touch::on(frames));
    }
}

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
        let _hooks = [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_SHOW].map(|event| {
            SetWinEventHook(
                event,
                event,
                None,
                Some(on_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        });
        // Central Command may already be open when the agent restarts.
        set_shell_icons();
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
    use windows::{Win32::Foundation::LRESULT, core::w};

    #[test]
    fn colors_become_colorrefs() {
        assert_eq!(colorref(0xD6C99A), 0x9AC9D6);
    }

    unsafe extern "system" fn has_standard_bar(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe { DefWindowProcW(window, message, wparam, lparam) }
    }

    /// Like Task Manager, its content covers the area Windows reserves for the title bar.
    unsafe extern "system" fn draws_own_bar(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_NCCALCSIZE => LRESULT(0),
            _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
        }
    }

    #[test]
    fn only_a_standard_title_bar_takes_the_theme_colors() {
        let create = |class: PCWSTR, procedure: WNDPROC| unsafe {
            let instance = GetModuleHandleW(None).unwrap();
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: procedure,
                hInstance: instance.into(),
                lpszClassName: class,
                ..Default::default()
            });
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                class,
                WS_OVERLAPPEDWINDOW,
                100,
                100,
                400,
                300,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap()
        };
        let standard = create(w!("AeosStandardBarTest"), Some(has_standard_bar));
        let own = create(w!("AeosOwnBarTest"), Some(draws_own_bar));
        let colors = Some((0x171717, 0xD6C99A));
        let default = (DWMWA_COLOR_DEFAULT, DWMWA_COLOR_DEFAULT);
        assert_eq!(title_colors(standard, colors), (0x171717, 0x9AC9D6));
        assert_eq!(title_colors(standard, None), default);
        assert_eq!(title_colors(own, colors), default);
        for window in [standard, own] {
            unsafe { DestroyWindow(window) }.unwrap();
        }
    }
}
