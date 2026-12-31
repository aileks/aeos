//! Explorer's desktop and taskbar, for returning to Windows.

use crate::{Result, identity, log, notifications};
use std::{
    fs, io,
    path::PathBuf,
    process::{Child, Command},
    sync::atomic::{AtomicBool, Ordering},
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
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            SystemInformation::GetSystemWindowsDirectoryW,
        },
        UI::{
            Shell::{ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage},
            WindowsAndMessaging::{
                FindWindowExW, GetShellWindow, GetWindowRect, GetWindowThreadProcessId,
                IsWindowVisible, SPI_SETWORKAREA, SPIF_SENDCHANGE, SW_SHOWNA, ShowWindow,
                SystemParametersInfoW,
            },
        },
    },
    core::{BOOL, HSTRING, PCWSTR},
};
use windows_registry::{CURRENT_USER, Type};

/// How long Explorer gets to show the desktop and taskbar.
const DESKTOP_WAIT: Duration = Duration::from_secs(15);
/// Explorer applies taskbar changes on its own thread.
const TASKBAR_WAIT: Duration = Duration::from_secs(3);
/// How long Windows gets to clear the desktop of an Explorer that ended.
const EXIT_WAIT: Duration = Duration::from_secs(3);
/// How long Explorer has to write nothing before it counts as idle, and how long to wait for that.
const QUIET: Duration = Duration::from_millis(500);
/// How long `RUNTIME` gets to take Explorer's place.
const RUNTIME_WAIT: Duration = Duration::from_secs(5);
/// Windows' own program for Store apps under another shell. It also provides what workspaces need to hide windows.
/// Starting it directly is undocumented. It works on build 26300, including Home.
const RUNTIME: &str = "ShellAppRuntime.exe";
/// Where Explorer keeps the taskbar's settings.
const TASKBAR_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3";

fn windows_folder() -> Result<PathBuf> {
    let mut folder = [0; 260];
    let length = unsafe { GetSystemWindowsDirectoryW(Some(&mut folder)) } as usize;
    if length == 0 || length > folder.len() {
        return Err("Couldn't find the Windows folder".into());
    }
    Ok(PathBuf::from(String::from_utf16(&folder[..length])?))
}

fn explorer() -> Result<PathBuf> {
    Ok(windows_folder()?.join("explorer.exe"))
}

fn runtime() -> Result<PathBuf> {
    Ok(windows_folder()?.join("System32").join(RUNTIME))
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

/// The `RUNTIME` that took Explorer's place, to notice when it stops.
pub(crate) fn runtime_process() -> Option<identity::Process> {
    let window = unsafe { GetShellWindow() };
    if window.is_invalid() {
        return None;
    }
    identity::Process::open(process_of(window), &runtime().ok()?).ok()
}

/// For the agent, which has to do some of Explorer's work without its desktop.
static IS_REPLACED: AtomicBool = AtomicBool::new(false);

pub(crate) fn is_replaced() -> bool {
    IS_REPLACED.load(Ordering::SeqCst)
}

pub(crate) fn set_replaced(is_replaced: bool) {
    if IS_REPLACED.swap(is_replaced, Ordering::SeqCst) != is_replaced {
        let owner = if is_replaced { "Aeos" } else { "Explorer" };
        log::basic(format!("{owner} has the desktop"));
        // Who shows an app's first notification depends on it.
        notifications::settings_changed();
    }
}

/// Call when the agent starts and whenever the desktop changes hands.
pub(crate) fn look_for_replacement() {
    set_replaced(runtime_process().is_some());
}

/// Explorer has to be gone, because `RUNTIME` exits right away beside it.
pub(crate) fn start_runtime() -> Result<()> {
    if runtime_process().is_some() {
        return Ok(());
    }
    if identity::elevated() {
        return Err("Support for Store apps must not run elevated".into());
    }
    let program = runtime()?;
    if !program.is_file() {
        return Err(
            "This version of Windows has no support for Store apps without Explorer".into(),
        );
    }
    let folder = program.parent().ok_or("Missing Windows folder")?;
    Command::new(&program).current_dir(folder).spawn()?;
    if wait_until(RUNTIME_WAIT, || runtime_process().is_some()) {
        return Ok(());
    }
    Err("Support for Store apps didn't start in time".into())
}

/// Explorer opens only a folder window while `RUNTIME` has its place, even if that one is stuck.
pub(crate) fn end_runtime() -> Result<()> {
    let program = runtime()?;
    for pid in processes_named(RUNTIME)? {
        // Another account's or session's belongs to someone else.
        if let Ok(process) = identity::Process::open(pid, &program) {
            process.end()?;
        }
    }
    Ok(())
}

fn processes_named(name: &str) -> Result<Vec<u32>> {
    let mut found = Vec::new();
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    unsafe {
        let snapshot = identity::Owned(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?);
        let mut next = Process32FirstW(snapshot.0, &mut entry);
        while next.is_ok() {
            let length = entry.szExeFile.iter().position(|&unit| unit == 0);
            let program = String::from_utf16_lossy(&entry.szExeFile[..length.unwrap_or(0)]);
            if program.eq_ignore_ascii_case(name) {
                found.push(entry.th32ProcessID);
            }
            next = Process32NextW(snapshot.0, &mut entry);
        }
    }
    Ok(found)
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

/// Moves the edges of what each monitor has left. Windows keeps them until Explorer or a bar sets others.
pub(crate) fn set_work_areas(areas: &[[i32; 4]]) -> Result<()> {
    for &[left, top, right, bottom] in areas {
        let mut area = RECT {
            left,
            top,
            right,
            bottom,
        };
        let area = Some((&raw mut area).cast());
        unsafe { SystemParametersInfoW(SPI_SETWORKAREA, 0, area, SPIF_SENDCHANGE)? };
    }
    let mut expected = areas.to_vec();
    expected.sort_unstable();
    if work_areas() != expected {
        return Err("Windows didn't accept the space for the bar".into());
    }
    Ok(())
}

/// Explorer's taskbars. waku has a hidden window of the same class.
fn taskbars(owner: u32) -> Vec<HWND> {
    windows_of(Some(owner), &["Shell_TrayWnd", "Shell_SecondaryTrayWnd"])
}

/// What ending the Explorer that shows the desktop could interrupt, as the reason to wait. Any file operation counts,
/// because Windows can show one that Explorer runs from another process. Takes a moment, because a copy has no window
/// for about a second and only the files it writes give it away.
pub(crate) fn activity() -> Result<Option<&'static str>> {
    const COPYING: &str = "A file operation is still running.";
    let explorer = process().ok_or("Windows Explorer isn't showing the desktop.")?;
    let is_any_visible = |windows: Vec<HWND>| {
        windows
            .into_iter()
            .any(|window| unsafe { IsWindowVisible(window) }.as_bool())
    };
    let written = explorer.written()?;
    thread::sleep(QUIET);
    let is_writing = explorer.written()? != written;
    if is_writing || is_any_visible(windows_of(None, &["OperationStatusWindow"])) {
        return Ok(Some(COPYING));
    }
    let windows = windows_of(Some(explorer.id()), &["CabinetWClass", "#32770"]);
    Ok(is_any_visible(windows).then_some("Close the open Windows Explorer window to continue."))
}

/// Top-level windows of these classes. Without an owner, any program's count.
fn windows_of(owner: Option<u32>, classes: &[&str]) -> Vec<HWND> {
    let mut found = Vec::new();
    for &class in classes {
        let class = HSTRING::from(class);
        let mut last = None;
        while let Ok(window) = unsafe { FindWindowExW(None, last, &class, PCWSTR::null()) } {
            if owner.is_none_or(|owner| process_of(window) == owner) {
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

/// Gives Explorer a moment, because it writes a little itself after the taskbar changes.
pub(crate) fn settles() -> bool {
    const LIMIT: Duration = Duration::from_secs(5);
    wait_until(LIMIT, || matches!(activity(), Ok(None)))
}

/// Starts Explorer as this process's user. Only the normal-user side may call this.
pub(crate) fn start_explorer() -> Result<Child> {
    if identity::elevated() {
        return Err("Explorer must not run elevated".into());
    }
    end_runtime()?;
    let explorer = explorer()?;
    let folder = explorer.parent().ok_or("Missing Windows folder")?;
    Ok(Command::new(&explorer).current_dir(folder).spawn()?)
}

/// Ends only the Explorer that shows the desktop. Windows doesn't start it again. An Explorer that is asked to close
/// closes every open Store app first.
pub(crate) fn end_explorer() -> Result<()> {
    process().ok_or("Explorer isn't running")?.end()?;
    if wait_until(EXIT_WAIT, || owner().is_none()) {
        return Ok(());
    }
    Err("Another Explorer took the desktop".into())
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

/// Nothing means that Aeos didn't change it.
pub(crate) fn wait_for_auto_hide(expected: Option<bool>) -> Result<()> {
    if expected.is_none_or(|on| wait_until(TASKBAR_WAIT, || is_auto_hidden() == on)) {
        return Ok(());
    }
    Err("Explorer didn't restore the taskbar's auto-hide setting".into())
}

/// Explorer saves this a moment after it changes, so one that was ended can leave the old setting for the next one.
/// Call only while no Explorer shows a taskbar.
pub(crate) fn save_auto_hide(is_on: bool) -> Result<()> {
    let key = CURRENT_USER.options().read().write().open(TASKBAR_KEY)?;
    let saved = key.get_value("Settings")?;
    let settings = with_auto_hide(&saved, is_on).ok_or("Unknown taskbar settings")?;
    if settings[..] != saved[..] {
        key.set_bytes("Settings", Type::Bytes, &settings)?;
    }
    Ok(())
}

/// The format is undocumented. This one is from build 26300, and nothing else gets changed.
fn with_auto_hide(settings: &[u8], is_on: bool) -> Option<Vec<u8>> {
    const HEADER: [u8; 8] = [0x30, 0, 0, 0, 0xFE, 0xFF, 0xFF, 0xFF];
    const AUTO_HIDE: u8 = 1;
    if settings.len() != 0x30 || !settings.starts_with(&HEADER) {
        return None;
    }
    let mut settings = settings.to_vec();
    if is_on {
        settings[HEADER.len()] |= AUTO_HIDE;
    } else {
        settings[HEADER.len()] &= !AUTO_HIDE;
    }
    Some(settings)
}

fn turn_off_auto_hide() {
    let others = app_bar(ABM_GETSTATE, 0) & !(ABS_AUTOHIDE as usize);
    app_bar(ABM_SETSTATE, others as isize);
}

/// Turns auto-hide off if Aeos turned it on.
pub(crate) fn restore_auto_hide(was_auto_hidden: Option<bool>) -> Result<()> {
    if was_auto_hidden == Some(false) && is_auto_hidden() {
        turn_off_auto_hide();
    }
    wait_for_auto_hide(was_auto_hidden)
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
        turn_off_auto_hide();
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
    fn only_auto_hide_changes_in_settings_that_look_familiar() {
        let mut settings = vec![0x30, 0, 0, 0, 0xFE, 0xFF, 0xFF, 0xFF, 0x03, 0, 0, 0, 0x03];
        settings.resize(0x30, 7);
        let off = with_auto_hide(&settings, false).unwrap();
        assert_eq!(off[8], 0x02);
        assert_eq!((&off[..8], &off[9..]), (&settings[..8], &settings[9..]));
        assert_eq!(with_auto_hide(&off, true).unwrap(), settings);
        assert_eq!(with_auto_hide(&off, false).unwrap(), off);

        assert_eq!(with_auto_hide(&settings[..0x2F], false), None);
        settings[4] = 0;
        assert_eq!(with_auto_hide(&settings, false), None);
        assert_eq!(with_auto_hide(&[], false), None);
    }

    #[test]
    fn processes_are_found_by_name() -> Result<()> {
        let program = std::env::current_exe()?;
        let name = program.file_name().unwrap().to_string_lossy();
        assert!(processes_named(&name.to_uppercase())?.contains(&std::process::id()));
        assert!(processes_named("aeos test program that doesn't exist.exe")?.is_empty());
        Ok(())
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
