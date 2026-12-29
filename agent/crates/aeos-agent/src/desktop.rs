//! Explorer's desktop and taskbar, for returning to Windows.

use crate::{Result, identity};
use std::{
    fs, io,
    path::PathBuf,
    process::{Child, Command},
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
            MONITORINFO, MonitorFromWindow,
        },
        System::SystemInformation::GetSystemWindowsDirectoryW,
        UI::{
            Shell::{ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage},
            WindowsAndMessaging::{
                FindWindowExW, GetShellWindow, GetWindowRect, GetWindowThreadProcessId,
                IsWindowVisible, SW_SHOWNA, ShowWindow,
            },
        },
    },
    core::{BOOL, HSTRING, PCWSTR},
};

/// How long Explorer gets to show the desktop and taskbar.
const DESKTOP_WAIT: Duration = Duration::from_secs(15);
/// Explorer applies taskbar changes on its own thread.
const TASKBAR_WAIT: Duration = Duration::from_secs(3);

fn explorer() -> Result<PathBuf> {
    let mut folder = [0; 260];
    let length = unsafe { GetSystemWindowsDirectoryW(Some(&mut folder)) } as usize;
    if length == 0 || length > folder.len() {
        return Err("Couldn't find the Windows folder".into());
    }
    Ok(PathBuf::from(String::from_utf16(&folder[..length])?).join("explorer.exe"))
}

fn process_of(window: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    pid
}

/// Process ID of the Explorer that owns the desktop. A folder window or waku's tray doesn't count.
fn owner() -> Option<u32> {
    let window = unsafe { GetShellWindow() };
    if window.is_invalid() {
        return None;
    }
    let pid = process_of(window);
    identity::Process::open(pid, &explorer().ok()?).ok()?;
    Some(pid)
}

/// The Explorer that owns the desktop, to notice when it stops.
pub(crate) fn process() -> Option<identity::Process> {
    identity::Process::open(owner()?, &explorer().ok()?).ok()
}

/// What each monitor has left for windows, after the taskbar and other bars.
pub(crate) fn work_areas() -> Vec<[i32; 4]> {
    unsafe extern "system" fn add(monitor: HMONITOR, _: HDC, _: *mut RECT, areas: LPARAM) -> BOOL {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        unsafe {
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                let area = info.rcWork;
                let areas = &mut *(areas.0 as *mut Vec<[i32; 4]>);
                areas.push([area.left, area.top, area.right, area.bottom]);
            }
        }
        true.into()
    }
    let mut areas = Vec::new();
    let _ =
        unsafe { EnumDisplayMonitors(None, None, Some(add), LPARAM((&raw mut areas) as isize)) };
    areas.sort_unstable();
    areas
}

/// Explorer's taskbars. waku has a hidden window of the same class.
fn taskbars(owner: u32) -> Vec<HWND> {
    let mut found = Vec::new();
    for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        let class = HSTRING::from(class);
        let mut last = None;
        while let Ok(window) = unsafe { FindWindowExW(None, last, &class, PCWSTR::null()) } {
            if process_of(window) == owner {
                found.push(window);
            }
            last = Some(window);
        }
    }
    found
}

fn wait_until(limit: Duration, mut ready: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    loop {
        if ready() {
            return true;
        }
        if Instant::now() > deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// Whether Explorer started moments ago and may still be setting up its windows.
pub(crate) fn is_explorer_new() -> bool {
    const SETUP: Duration = Duration::from_secs(10);
    owner().is_some_and(|owner| identity::uptime(owner).is_ok_and(|uptime| uptime < SETUP))
}

pub(crate) fn is_ready() -> bool {
    owner().is_some_and(|owner| !taskbars(owner).is_empty())
}

/// Starts Explorer as this process's user. Only the normal-user side may call this.
pub(crate) fn start_explorer() -> Result<Child> {
    if identity::elevated() {
        return Err("Explorer must not run elevated".into());
    }
    let explorer = explorer()?;
    let folder = explorer.parent().ok_or("Missing Windows folder")?;
    Ok(Command::new(&explorer).current_dir(folder).spawn()?)
}

pub(crate) fn wait_until_ready() -> Result<()> {
    if wait_until(DESKTOP_WAIT, is_ready) {
        return Ok(());
    }
    Err("Explorer didn't show the desktop and taskbar".into())
}

fn app_bar(message: u32, state: isize) -> usize {
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        lParam: LPARAM(state),
        ..Default::default()
    };
    unsafe { SHAppBarMessage(message, &mut data) }
}

fn is_auto_hidden() -> bool {
    app_bar(ABM_GETSTATE, 0) & ABS_AUTOHIDE as usize != 0
}

/// Whether the taskbar takes its space from the work area, so maximized windows don't cover it.
fn has_space(taskbar: HWND) -> bool {
    let mut edges = RECT::default();
    let mut monitor = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        let on = MonitorFromWindow(taskbar, MONITOR_DEFAULTTONEAREST);
        if GetWindowRect(taskbar, &mut edges).is_err()
            || !GetMonitorInfoW(on, &mut monitor).as_bool()
        {
            return false;
        }
    }
    !overlaps(&edges, &monitor.rcWork)
}

fn overlaps(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

/// Shows the taskbar, turns auto-hide off if Aeos turned it on, and checks the result. waku must be gone,
/// because it hides the taskbar again every second.
pub(crate) fn restore_taskbar(was_auto_hidden: Option<bool>) -> Result<()> {
    let owner = owner().ok_or("Explorer isn't running")?;
    let taskbars = taskbars(owner);
    if taskbars.is_empty() {
        return Err("Explorer has no taskbar".into());
    }
    for &taskbar in &taskbars {
        if !unsafe { IsWindowVisible(taskbar) }.as_bool() {
            let _ = unsafe { ShowWindow(taskbar, SW_SHOWNA) };
        }
    }
    if was_auto_hidden == Some(false) && is_auto_hidden() {
        let others = app_bar(ABM_GETSTATE, 0) & !(ABS_AUTOHIDE as usize);
        app_bar(ABM_SETSTATE, others as isize);
    }
    let is_restored = || {
        let is_hidden = is_auto_hidden();
        taskbars
            .iter()
            .all(|&bar| unsafe { IsWindowVisible(bar) }.as_bool() && (is_hidden || has_space(bar)))
            && !(was_auto_hidden == Some(false) && is_hidden)
    };
    if wait_until(TASKBAR_WAIT, is_restored) {
        return Ok(());
    }
    Err("Explorer didn't restore the taskbar".into())
}

/// Whether the taskbar was on auto-hide before waku changed it. waku 0.13.4 saves this before each change
/// and deletes it when it stops. Nothing means that waku didn't change the taskbar.
pub(crate) fn saved_auto_hide() -> Option<bool> {
    parse_saved(&fs::read_to_string(waku_record().ok()?).ok()?)
}

fn waku_record() -> Result<PathBuf> {
    let local = PathBuf::from(std::env::var("LOCALAPPDATA")?);
    Ok(local.join(r"waku\taskbar_hidden.marker"))
}

/// waku leaves its record behind if it was ended. The next waku would turn off auto-hide because of it, even if
/// the user turned it on in the meantime. Call only once the taskbar is restored and waku is gone.
pub(crate) fn forget_saved() -> Result<()> {
    match fs::remove_file(waku_record()?) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

fn parse_saved(text: &str) -> Option<bool> {
    let mut lines = text.lines().map(str::trim);
    if lines.next()? != "taskbar hidden by waku" {
        return None;
    }
    match lines.find_map(|line| line.strip_prefix("previous_autohide="))? {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waku_saves_the_earlier_auto_hide_setting() {
        let saved = |value| {
            parse_saved(&format!(
                "taskbar hidden by waku\r\npid=528\r\nprevious_autohide={value}\r\nwindows_were_visible=1\r\n"
            ))
        };
        assert_eq!(saved("0"), Some(false));
        assert_eq!(saved("1"), Some(true));
        assert_eq!(saved(""), None);
        assert_eq!(parse_saved("previous_autohide=0\n"), None);
        assert_eq!(parse_saved(""), None);
    }

    #[test]
    fn a_taskbar_beside_the_work_area_has_its_space() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        let bar = |top| RECT {
            left: 0,
            top,
            right: 1920,
            bottom: 1080,
        };
        assert!(!overlaps(&bar(1032), &work));
        assert!(overlaps(&bar(1031), &work));
    }

    #[test]
    fn explorer_comes_from_the_windows_folder() -> Result<()> {
        assert!(explorer()?.is_file());
        Ok(())
    }
}
