//! The recovery window. A plain Windows dialog, so it works without waku, the agent, or Explorer.

use crate::{Result, incident::Incident, log};
use std::sync::Mutex;
use windows::{
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, S_FALSE, S_OK, WPARAM},
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
            LibraryLoader::{GetProcAddress, LoadLibraryW},
        },
        UI::{
            Controls::{
                TASKDIALOG_BUTTON, TASKDIALOGCONFIG, TD_INFORMATION_ICON, TD_WARNING_ICON,
                TDF_ALLOW_DIALOG_CANCELLATION, TDM_CLICK_BUTTON, TDN_BUTTON_CLICKED, TDN_CREATED,
                TDN_DESTROYED,
            },
            Shell::ShellExecuteW,
            WindowsAndMessaging::{
                HWND_TOPMOST, IDCANCEL, PostMessageW, SW_SHOWNORMAL, SWP_NOMOVE, SWP_NOSIZE,
                SetForegroundWindow, SetWindowPos,
            },
        },
    },
    core::{BOOL, HRESULT, HSTRING, PCWSTR, s, w},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Button {
    RestartAeos = 101,
    StayInWindows,
    Retry,
    ViewLogs,
    OpenTaskManager,
    ReturnToWindows,
}

impl Button {
    const ALL: [Self; 6] = [
        Self::RestartAeos,
        Self::StayInWindows,
        Self::Retry,
        Self::ViewLogs,
        Self::OpenTaskManager,
        Self::ReturnToWindows,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::RestartAeos => "Restart Aeos",
            Self::StayInWindows => "Stay in Windows",
            Self::Retry => "Retry",
            Self::ViewLogs => "View Logs",
            Self::OpenTaskManager => "Open Task Manager",
            Self::ReturnToWindows => "Return to Windows",
        }
    }

    /// Opens something and leaves the window open.
    fn open(self) -> bool {
        let target = match self {
            Self::ViewLogs => match log::folder() {
                Ok(folder) => HSTRING::from(folder.as_os_str()),
                Err(_) => return true,
            },
            Self::OpenTaskManager => HSTRING::from("taskmgr.exe"),
            _ => return false,
        };
        unsafe { ShellExecuteW(None, w!("open"), &target, None, None, SW_SHOWNORMAL) };
        true
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    pub title: &'static str,
    pub text: String,
    pub is_warning: bool,
    pub buttons: Vec<Button>,
    pub default: Button,
}

static OPEN: Mutex<Option<usize>> = Mutex::new(None);

/// A new incident calls this, because an open window would show an outcome that no longer holds.
pub(crate) fn close() {
    if let Some(window) = *OPEN.lock().unwrap_or_else(|e| e.into_inner()) {
        click(HWND(window as *mut _), IDCANCEL.0);
    }
}

fn click(window: HWND, button: i32) {
    let message = TDM_CLICK_BUTTON.0 as u32;
    let _ = unsafe { PostMessageW(Some(window), message, WPARAM(button as usize), LPARAM(0)) };
}

/// Takes over from the incident's pop-up and waits for an answer. Nothing means a newer incident closed the
/// window. Closing it changes nothing, like "Stay in Windows".
pub(crate) fn show(notice: &Notice, incident: Incident) -> Result<Option<Button>> {
    let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    let answer = ask(notice, incident);
    if initialized {
        unsafe { CoUninitialize() };
    }
    let clicked = answer?;
    if !incident.is_newest() {
        return Ok(None);
    }
    let button = Button::ALL
        .into_iter()
        .find(|&button| button as i32 == clicked);
    Ok(Some(button.unwrap_or(Button::StayInWindows)))
}

type TaskDialog =
    unsafe extern "system" fn(*const TASKDIALOGCONFIG, *mut i32, *mut i32, *mut BOOL) -> HRESULT;

/// Looked up at run time, because programs without this one's manifest get a version that lacks it, and
/// couldn't start at all.
fn task_dialog() -> Result<TaskDialog> {
    unsafe {
        let library = LoadLibraryW(w!("comctl32.dll"))?;
        let address = GetProcAddress(library, s!("TaskDialogIndirect"))
            .ok_or("Windows has no task dialog for this program")?;
        Ok(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            TaskDialog,
        >(address))
    }
}

fn ask(notice: &Notice, incident: Incident) -> Result<i32> {
    let labels: Vec<_> = notice
        .buttons
        .iter()
        .map(|button| HSTRING::from(button.label()))
        .collect();
    let buttons: Vec<_> = notice
        .buttons
        .iter()
        .zip(&labels)
        .map(|(&button, label)| TASKDIALOG_BUTTON {
            nButtonID: button as i32,
            pszButtonText: PCWSTR(label.as_ptr()),
        })
        .collect();
    let (title, text) = (
        HSTRING::from(notice.title),
        HSTRING::from(notice.text.as_str()),
    );
    let mut config = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hInstance: HINSTANCE::default(),
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
        pszWindowTitle: w!("Aeos"),
        pszMainInstruction: PCWSTR(title.as_ptr()),
        pszContent: PCWSTR(text.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: notice.default as i32,
        pfCallback: Some(respond),
        lpCallbackData: &raw const incident as isize,
        ..Default::default()
    };
    config.Anonymous1.pszMainIcon = if notice.is_warning {
        TD_WARNING_ICON
    } else {
        TD_INFORMATION_ICON
    };
    let mut clicked = 0;
    unsafe {
        task_dialog()?(
            &config,
            &mut clicked,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
        .ok()?
    };
    Ok(clicked)
}

unsafe extern "system" fn respond(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    _: LPARAM,
    incident: isize,
) -> HRESULT {
    let open = || OPEN.lock().unwrap_or_else(|e| e.into_inner());
    if message == TDN_CREATED.0 as u32 {
        *open() = Some(window.0 as usize);
        let incident = unsafe { *(incident as *const Incident) };
        if incident.is_newest() {
            incident.close();
        } else {
            click(window, IDCANCEL.0);
        }
        // Windows doesn't let a background program take the focus, so at least keep this in view.
        unsafe {
            let flags = SWP_NOMOVE | SWP_NOSIZE;
            let _ = SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
            let _ = SetForegroundWindow(window);
        }
    } else if message == TDN_DESTROYED.0 as u32 {
        *open() = None;
    } else if message == TDN_BUTTON_CLICKED.0 as u32 {
        let button = Button::ALL
            .into_iter()
            .find(|&button| button as usize == wparam.0);
        if button.is_some_and(Button::open) {
            return S_FALSE;
        }
    }
    S_OK
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::incident;
    use std::{thread, time::Duration};
    use windows::Win32::System::ApplicationInstallationAndServicing::{
        ACTCTXW, ActivateActCtx, CreateActCtxW,
    };

    /// From winbase.h.
    const ACTCTX_FLAG_RESOURCE_NAME_VALID: u32 = 0x8;

    /// Test programs have no manifest, so this borrows the one in shell32.dll.
    #[test]
    #[ignore = "shows a window on the desktop"]
    fn the_window_returns_the_clicked_button_and_closes_for_a_newer_one() -> Result<()> {
        let source = HSTRING::from(r"C:\Windows\System32\shell32.dll");
        unsafe {
            let context = CreateActCtxW(&ACTCTXW {
                cbSize: size_of::<ACTCTXW>() as u32,
                dwFlags: ACTCTX_FLAG_RESOURCE_NAME_VALID,
                lpSource: PCWSTR(source.as_ptr()),
                lpResourceName: PCWSTR(124 as _),
                ..Default::default()
            })?;
            let mut cookie = 0;
            ActivateActCtx(Some(context), &mut cookie)?;
        }
        let notice = Notice {
            title: "Returned to Windows",
            text: "Aeos is paused until you restart it or sign in again. Your apps are still open."
                .into(),
            is_warning: false,
            buttons: vec![Button::RestartAeos, Button::StayInWindows, Button::ViewLogs],
            default: Button::StayInWindows,
        };
        let shown_for = Duration::from_millis(1500);
        let after = |action: fn()| {
            thread::spawn(move || {
                thread::sleep(shown_for);
                action();
            })
        };
        let begin = || incident::begin("Returning to Windows", "");
        let incident = begin();
        after(|| {
            let window = OPEN.lock().unwrap().expect("the window is open");
            click(HWND(window as *mut _), Button::RestartAeos as i32);
        });
        assert_eq!(show(&notice, incident)?, Some(Button::RestartAeos));
        assert!(!incident.is_open());
        assert!(OPEN.lock().unwrap().is_none());

        let incident = begin();
        after(|| {
            incident::begin("Starting Aeos", "");
        });
        assert_eq!(show(&notice, incident)?, None);
        // It was already outdated when it opened.
        assert_eq!(show(&notice, incident)?, None);
        Ok(())
    }
}
