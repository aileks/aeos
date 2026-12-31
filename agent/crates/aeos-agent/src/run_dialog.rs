//! Windows' own Run dialog, without Explorer's desktop.

use crate::{Result, identity};
use windows::{
    Win32::{
        Foundation::HWND,
        System::LibraryLoader::{GetProcAddress, LoadLibraryW},
        UI::WindowsAndMessaging::HICON,
    },
    core::{HSTRING, PCSTR, PCWSTR, w},
};

/// Undocumented. Checked on Windows 11 build 26300. The documented ways ask Explorer's desktop to show the dialog.
const RUN_FILE_DLG: usize = 61;
type RunFileDlg = unsafe extern "system" fn(HWND, HICON, PCWSTR, PCWSTR, PCWSTR, u32);

/// Returns once the dialog closes, because what it starts belongs to this process.
pub(crate) fn show() -> Result<()> {
    if identity::elevated() {
        return Err("Run this without administrator rights".into());
    }
    let folder = HSTRING::from(std::env::var("USERPROFILE")?);
    unsafe {
        let library = LoadLibraryW(w!("shell32.dll"))?;
        let address = GetProcAddress(library, PCSTR(RUN_FILE_DLG as *const u8))
            .ok_or("This version of Windows has no Run dialog that Aeos can open")?;
        let run = std::mem::transmute::<unsafe extern "system" fn() -> isize, RunFileDlg>(address);
        run(
            HWND::default(),
            HICON::default(),
            PCWSTR(folder.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
    }
    Ok(())
}
