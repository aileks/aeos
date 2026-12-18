//! Thin wrappers over the window manager's Win32 calls. Coordinates are physical pixels, since the
//! window manager thread is per-monitor DPI aware.

use crate::identity;
use aeos_agent_core::{
    geometry::{Point, Rect},
    workspaces::{Display, Identity, WindowId},
};
use windows::{
    Win32::{
        Foundation::{CloseHandle, FILETIME, HWND, LPARAM, POINT, RECT, WPARAM},
        Graphics::{Dwm::*, Gdi::*},
        System::Threading::{
            AttachThreadInput, GetCurrentThreadId, GetProcessTimes, OpenProcess,
            PROCESS_QUERY_LIMITED_INFORMATION,
        },
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::BOOL,
};

pub fn id(window: HWND) -> WindowId {
    window.0 as isize as WindowId
}

pub fn hwnd(id: WindowId) -> HWND {
    HWND(id as isize as _)
}

fn rect(from: RECT) -> Rect {
    Rect {
        left: from.left,
        top: from.top,
        right: from.right,
        bottom: from.bottom,
    }
}

pub fn exists(window: HWND) -> bool {
    unsafe { IsWindow(Some(window)).as_bool() }
}

pub fn is_visible(window: HWND) -> bool {
    unsafe { IsWindowVisible(window) }.as_bool()
}

pub fn is_cloaked(window: HWND) -> bool {
    let mut cloaked = 0u32;
    unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        )
    }
    .is_ok_and(|()| cloaked != 0)
}

/// Visible bounds, without the invisible resize border.
pub fn frame(window: HWND) -> Option<Rect> {
    let mut bounds = RECT::default();
    unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut bounds).cast(),
            size_of::<RECT>() as u32,
        )
        .ok()?;
    }
    Some(rect(bounds))
}

fn outer(window: HWND) -> Option<Rect> {
    let mut bounds = RECT::default();
    unsafe { GetWindowRect(window, &mut bounds) }.ok()?;
    Some(rect(bounds))
}

/// The bar is a non-activating waku tool window. Outer bounds are in physical pixels.
pub fn panel_rect(window: HWND) -> Option<Rect> {
    let style = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32;
    if style & WS_EX_NOACTIVATE.0 == 0 || !is_visible(window) || is_cloaked(window) {
        return None;
    }
    outer(window)
}

fn set_position(window: HWND, after: Option<HWND>, bounds: Rect, flags: SET_WINDOW_POS_FLAGS) {
    // Asynchronous, so a hung window can't stall the window manager.
    unsafe {
        let _ = SetWindowPos(
            window,
            after,
            bounds.left,
            bounds.top,
            bounds.width(),
            bounds.height(),
            flags | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
        );
    }
}

/// Moves a window so its visible bounds fill `target`. Adds the invisible border per edge.
pub fn place(window: HWND, target: Rect) {
    if target.width() <= 0 || target.height() <= 0 {
        return;
    }
    let (Some(outer), Some(visible)) = (outer(window), frame(window)) else {
        return;
    };
    let bounds = Rect {
        left: target.left - (visible.left - outer.left),
        top: target.top - (visible.top - outer.top),
        right: target.right + (outer.right - visible.right),
        bottom: target.bottom + (outer.bottom - visible.bottom),
    };
    set_position(window, None, bounds, SWP_NOZORDER | SWP_NOCOPYBITS);
}

/// Keeps a fullscreen window above the bar, or returns it to the normal band.
pub fn set_topmost(window: HWND, topmost: bool) {
    let after = if topmost {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    set_position(
        window,
        Some(after),
        Rect::default(),
        SWP_NOMOVE | SWP_NOSIZE,
    );
}

/// Puts a window behind every other window without changing focus. A topmost window loses its
/// topmost state, as `SetWindowPos` documents for `HWND_BOTTOM`.
pub fn send_to_back(window: HWND) {
    set_position(
        window,
        Some(HWND_BOTTOM),
        Rect::default(),
        SWP_NOMOVE | SWP_NOSIZE,
    );
}

pub fn is_topmost(window: HWND) -> bool {
    unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 }
}

/// Puts a normal window just above another normal window without changing focus.
pub fn stack_before(window: HWND, tile: HWND) {
    if !exists(tile)
        || is_topmost(tile)
        || is_topmost(window)
        || unsafe { IsHungAppWindow(window).as_bool() }
    {
        return;
    }
    let after = unsafe { GetWindow(tile, GW_HWNDPREV) }
        .ok()
        .filter(|&previous| !is_topmost(previous))
        .unwrap_or(HWND_TOP);
    if after != window {
        set_position(
            window,
            Some(after),
            Rect::default(),
            SWP_NOMOVE | SWP_NOSIZE,
        );
    }
}

pub fn close(window: HWND) {
    // Posted, so the window can ask to save and a hung one doesn't block.
    unsafe {
        let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

/// Leaves maximized state without taking the focus.
pub fn restore(window: HWND) {
    unsafe {
        let _ = ShowWindowAsync(window, SW_SHOWNOACTIVATE);
    }
}

pub fn class(window: HWND) -> String {
    let mut buffer = [0u16; 256];
    let length = unsafe { GetClassNameW(window, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

/// Title, read without messaging the window, so a hung window can't block.
pub fn title(window: HWND) -> String {
    let mut buffer = [0u16; 512];
    let length = unsafe { InternalGetWindowText(window, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

pub fn identity(window: HWND) -> Option<Identity> {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    if pid == 0 {
        return None;
    }
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut times = [FILETIME::default(); 4];
    let [created, exited, kernel, user] = &mut times;
    let read = unsafe { GetProcessTimes(process, created, exited, kernel, user) };
    unsafe {
        let _ = CloseHandle(process);
    }
    read.ok()?;
    Some(Identity {
        pid,
        started: (u64::from(times[0].dwHighDateTime) << 32) | u64::from(times[0].dwLowDateTime),
    })
}

/// What the tiler needs to decide whether to manage a window.
pub struct Facts {
    pub process: String,
    pub class: String,
    pub title: String,
    pub identity: Identity,
    pub visible: bool,
    pub cloaked: bool,
    pub minimized: bool,
    pub maximized: bool,
    pub owned: bool,
    pub tool: bool,
    pub caption: bool,
    pub resizable: bool,
}

pub fn facts(window: HWND) -> Option<Facts> {
    if unsafe { GetAncestor(window, GA_ROOT) } != window {
        return None;
    }
    let identity = identity(window)?;
    let process = identity::image_path(identity.pid).ok()?;
    let process = process.rsplit('\\').next().unwrap_or(&process).to_owned();
    let style = unsafe { GetWindowLongPtrW(window, GWL_STYLE) } as u32;
    let extended = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32;
    let owned = unsafe { GetWindow(window, GW_OWNER) }
        .is_ok_and(|owner| !owner.is_invalid() && unsafe { IsWindowVisible(owner) }.as_bool());
    Some(Facts {
        process,
        class: class(window),
        title: title(window),
        identity,
        visible: unsafe { IsWindowVisible(window) }.as_bool(),
        cloaked: is_cloaked(window),
        minimized: unsafe { IsIconic(window) }.as_bool(),
        maximized: unsafe { IsZoomed(window) }.as_bool(),
        owned,
        tool: extended & WS_EX_TOOLWINDOW.0 != 0,
        caption: style & WS_CAPTION.0 == WS_CAPTION.0,
        resizable: style & WS_THICKFRAME.0 != 0,
    })
}

pub fn is_minimized(window: HWND) -> bool {
    unsafe { IsIconic(window) }.as_bool()
}

pub fn is_maximized(window: HWND) -> bool {
    unsafe { IsZoomed(window) }.as_bool()
}

unsafe extern "system" fn collect_window(window: HWND, list: LPARAM) -> BOOL {
    unsafe { (*(list.0 as *mut Vec<HWND>)).push(window) };
    BOOL(1)
}

/// Every top-level window, top of the z-order first.
pub fn top_level_windows() -> Vec<HWND> {
    let mut list: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect_window), LPARAM((&raw mut list) as isize));
    }
    list
}

unsafe extern "system" fn collect_monitor(
    monitor: HMONITOR,
    _: HDC,
    _: *mut RECT,
    list: LPARAM,
) -> BOOL {
    unsafe { (*(list.0 as *mut Vec<HMONITOR>)).push(monitor) };
    BOOL(1)
}

/// Connected displays and their handles, primary first.
pub fn displays() -> Vec<(HMONITOR, Display)> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect_monitor),
            LPARAM((&raw mut handles) as isize),
        );
    }
    let mut list: Vec<(bool, HMONITOR, Display)> = handles
        .into_iter()
        .filter_map(|handle| {
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            unsafe { GetMonitorInfoW(handle, (&raw mut info).cast()) }
                .as_bool()
                .then_some(())?;
            let (mut dpi, mut unused) = (96, 96);
            unsafe {
                let _ = GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi, &mut unused);
            }
            let name = &info.szDevice;
            let length = name.iter().position(|&c| c == 0).unwrap_or(name.len());
            let primary = info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0;
            Some((
                primary,
                handle,
                Display {
                    device: String::from_utf16_lossy(&name[..length]),
                    work: rect(info.monitorInfo.rcWork),
                    bounds: rect(info.monitorInfo.rcMonitor),
                    dpi,
                },
            ))
        })
        .collect();
    list.sort_by_key(|(primary, ..)| !primary);
    list.into_iter()
        .map(|(_, handle, display)| (handle, display))
        .collect()
}

pub fn monitor_of(window: HWND) -> HMONITOR {
    unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) }
}

pub fn monitor_at(point: Point) -> HMONITOR {
    unsafe {
        MonitorFromPoint(
            POINT {
                x: point.x,
                y: point.y,
            },
            MONITOR_DEFAULTTONEAREST,
        )
    }
}

pub fn cursor() -> Point {
    let mut point = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    Point {
        x: point.x,
        y: point.y,
    }
}

pub fn foreground() -> HWND {
    unsafe { GetForegroundWindow() }
}

pub fn desktop() -> HWND {
    unsafe { GetShellWindow() }
}

/// Focuses a window. Windows only lets the foreground thread do that, so the agent joins the
/// foreground and target threads' input for the call. Terminal windows share a UI thread, so
/// joining only the foreground thread can trap the focus there.
pub fn activate(target: HWND) -> bool {
    unsafe {
        let source = GetForegroundWindow();
        if source == target {
            return true;
        }
        if IsHungAppWindow(target).as_bool()
            || (!source.is_invalid() && IsHungAppWindow(source).as_bool())
        {
            return false;
        }
        let own = GetCurrentThreadId();
        let from = GetWindowThreadProcessId(source, None);
        let to = GetWindowThreadProcessId(target, None);
        let joined_from = from != 0 && AttachThreadInput(own, from, true).as_bool();
        let joined_to = to != from && AttachThreadInput(own, to, true).as_bool();
        let _ = SetForegroundWindow(target);
        if joined_to {
            let _ = AttachThreadInput(own, to, false);
        }
        if joined_from {
            let _ = AttachThreadInput(own, from, false);
        }
        GetForegroundWindow() == target
    }
}

/// Desktop, taskbar, and shell windows are never closed.
pub fn is_shell_window(window: HWND) -> bool {
    window.is_invalid()
        || window == desktop()
        || matches!(
            class(window).as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        )
        || identity(window)
            .and_then(|i| identity::image_path(i.pid).ok())
            .is_some_and(|path| path.to_ascii_lowercase().ends_with(r"\waku.exe"))
}

pub fn per_monitor_aware() {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn monitor_number(monitor: HMONITOR) -> i64 {
    monitor.0 as isize as i64
}
