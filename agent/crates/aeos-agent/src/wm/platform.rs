//! Coordinates are physical pixels because the window manager thread is per-monitor DPI aware.

use crate::{identity, log};
use aeos_agent_core::{
    geometry::{Point, Rect},
    workspaces::{Display, Identity, WindowId},
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT, WPARAM},
        Graphics::{Dwm::*, Gdi::*},
        System::{
            Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
            Threading::{AttachThreadInput, GetCurrentThreadId},
        },
        UI::{
            HiDpi::*,
            Shell::{IVirtualDesktopManager, VirtualDesktopManager},
            WindowsAndMessaging::*,
        },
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

/// True if Windows doesn't say, because Aeos doesn't use virtual desktops itself. Needs COM on this thread.
pub fn is_on_current_desktop(window: HWND) -> bool {
    unsafe {
        CoCreateInstance::<_, IVirtualDesktopManager>(
            &VirtualDesktopManager,
            None,
            CLSCTX_INPROC_SERVER,
        )
        .and_then(|desktops| desktops.IsWindowOnCurrentVirtualDesktop(window))
    }
    .map_or(true, |is_on| is_on.as_bool())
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

pub fn outer(window: HWND) -> Option<Rect> {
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

fn set_position(
    window: HWND,
    after: Option<HWND>,
    bounds: Rect,
    flags: SET_WINDOW_POS_FLAGS,
) -> windows::core::Result<()> {
    unsafe {
        SetWindowPos(
            window,
            after,
            bounds.left,
            bounds.top,
            bounds.width(),
            bounds.height(),
            flags | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
        )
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
    let _ = set_position(window, None, bounds, SWP_NOZORDER | SWP_NOCOPYBITS);
}

pub fn pin(window: HWND) -> windows::core::Result<()> {
    set_position(
        window,
        Some(HWND_TOPMOST),
        Rect::default(),
        SWP_NOMOVE | SWP_NOSIZE,
    )
}

/// HWND_NOTOPMOST would put the float ahead of a fullscreen app on the same monitor.
pub fn unpin(window: HWND, fullscreen: Option<HWND>) -> windows::core::Result<()> {
    let after =
        if fullscreen.is_some_and(|app| app != window && monitor_of(app) == monitor_of(window)) {
            HWND_BOTTOM
        } else {
            HWND_NOTOPMOST
        };
    set_position(
        window,
        Some(after),
        Rect::default(),
        SWP_NOMOVE | SWP_NOSIZE,
    )
}

pub fn is_topmost(window: HWND) -> bool {
    unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 }
}

/// HWND_BOTTOM would also clear an app's own always-on-top setting.
pub fn send_to_back(window: HWND) {
    if !is_topmost(window) {
        let _ = set_position(
            window,
            Some(HWND_BOTTOM),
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

/// Asks a window to show or hide itself without taking the focus. A hung one ignores this.
pub fn set_visible(window: HWND, visible: bool) {
    let command = if visible { SW_SHOWNA } else { SW_HIDE };
    unsafe {
        let _ = ShowWindowAsync(window, command);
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
    Some(Identity {
        pid,
        started: identity::started(pid).ok()?,
    })
}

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

/// Full path of the program that owns a window.
pub fn program(window: HWND) -> Option<String> {
    identity::image_path(identity(window)?.pid).ok()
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
        .is_ok_and(|owner| !owner.is_invalid() && is_visible(owner));
    Some(Facts {
        process,
        class: class(window),
        title: title(window),
        identity,
        visible: is_visible(window),
        cloaked: is_cloaked(window),
        minimized: is_minimized(window),
        maximized: is_maximized(window),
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

#[cfg(test)]
thread_local! {
    pub(super) static WORKSPACE_FOCUS: std::cell::Cell<Option<HWND>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub fn request_workspace_focus(target: HWND) {
    WORKSPACE_FOCUS.set(Some(target));
}

/// A loading game can stop pumping messages before Windows considers it hung.
/// Keep both input queues separate and let the workspace timer check the result.
#[cfg(not(test))]
pub fn request_workspace_focus(target: HWND) {
    let source = foreground();
    if target.is_invalid() || source == target {
        return;
    }
    let (accepted, ms) = log::timed(|| unsafe { SetForegroundWindow(target).as_bool() });
    log::detailed(|| {
        format!(
            "Workspace focus {} to {}: SetForegroundWindow {ms} ms (accepted {accepted})",
            id(source),
            id(target)
        )
    });
}

/// Join both input queues to transfer focus. Joining only the foreground queue
/// can trap focus in Terminal, whose windows share a UI thread. Joining a hung
/// queue would hang the agent too, so a hung foreground app is left out.
pub fn activate(target: HWND) -> bool {
    unsafe {
        let source = GetForegroundWindow();
        if source == target {
            return true;
        }
        let (is_target_hung, target_ms) = log::timed(|| IsHungAppWindow(target).as_bool());
        if is_target_hung {
            log::detailed(|| {
                format!(
                    "Skipped focus from {} to {}: IsHungAppWindow returned true after {target_ms} ms",
                    id(source),
                    id(target)
                )
            });
            return false;
        }
        let (is_source_hung, source_ms) =
            log::timed(|| !source.is_invalid() && IsHungAppWindow(source).as_bool());
        let own = GetCurrentThreadId();
        let from = GetWindowThreadProcessId(source, None);
        let to = GetWindowThreadProcessId(target, None);
        let (joined_from, join_from_ms) = log::timed(|| {
            from != 0 && !is_source_hung && AttachThreadInput(own, from, true).as_bool()
        });
        let (joined_to, join_to_ms) =
            log::timed(|| to != from && AttachThreadInput(own, to, true).as_bool());
        let (accepted, set_ms) = log::timed(|| SetForegroundWindow(target).as_bool());
        let (_, detach_to_ms) =
            log::timed(|| joined_to && AttachThreadInput(own, to, false).as_bool());
        let (_, detach_from_ms) =
            log::timed(|| joined_from && AttachThreadInput(own, from, false).as_bool());
        let focused = GetForegroundWindow() == target;
        log::detailed(|| {
            format!(
                "Focus {} to {}: IsHungAppWindow target {target_ms} ms, source {source_ms} ms (hung {is_source_hung}), \
                 AttachThreadInput source {join_from_ms} ms (joined {joined_from}), target {join_to_ms} ms (joined {joined_to}), \
                 SetForegroundWindow {set_ms} ms (accepted {accepted}), detach target {detach_to_ms} ms, source {detach_from_ms} ms, focused {focused}",
                id(source),
                id(target)
            )
        });
        focused
    }
}

pub fn is_desktop_or_taskbar(window: HWND) -> bool {
    window.is_invalid()
        || window == desktop()
        || matches!(
            class(window).as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        )
}

pub fn is_shell_window(window: HWND) -> bool {
    is_desktop_or_taskbar(window)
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
