//! Turns on Windows Spotlight for the desktop, the background of a new Windows 11 account.
//! Windows has no documented call for it, so this applies the background of the Spotlight theme
//! Windows ships. The undocumented `IThemeManager2` lists it on Windows 11 build 26300. Its layout and
//! flags come from Auto Dark Mode (GPL-3.0).

use crate::{Result, restore::windows_folder};
use std::{thread, time::Duration};
use windows::{
    Win32::{
        Foundation::HWND,
        System::Com::{
            CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
        },
        UI::Shell::SHLoadIndirectString,
    },
    core::HSTRING,
};
use windows_core::{BSTR, GUID, HRESULT, IUnknown, interface};
use windows_registry::CURRENT_USER;

const SETTINGS: &str = r"Software\Microsoft\Windows\CurrentVersion\DesktopSpotlight\Settings";
const THEME_MANAGER: GUID = GUID::from_u128(0x9324DA94_50EC_4A14_A770_E90CA03E7C8F);
/// `DisplayName` in Windows' `spotlight.theme`.
const THEME_NAME: &str = r"System32\themeui.dll,-2320";
/// Leaves the cursors, desktop icons, colors, sounds, and screen saver alone.
const ONLY_BACKGROUND: u32 = 1 << 1 | 1 << 2 | 1 << 3 | 1 << 4 | 1 << 5;
const NO_HOURGLASS: u32 = 1 << 8;

// Only the methods Aeos calls matter. The others hold their table slots.
#[interface("c1e8c83e-845d-4d95-81db-e283fdffc000")]
unsafe trait IThemeManager2: IUnknown {
    fn init(&self, flags: u32) -> HRESULT;
    fn init_async(&self) -> HRESULT;
    fn refresh(&self) -> HRESULT;
    fn refresh_async(&self) -> HRESULT;
    fn refresh_complete(&self) -> HRESULT;
    fn get_theme_count(&self, count: *mut i32) -> HRESULT;
    fn get_theme(&self, index: i32, theme: *mut Option<ITheme>) -> HRESULT;
    fn is_theme_disabled(&self) -> HRESULT;
    fn get_current_theme(&self) -> HRESULT;
    fn set_current_theme(
        &self,
        parent: HWND,
        index: i32,
        apply_now: i32,
        apply_flags: u32,
        pack_flags: u32,
    ) -> HRESULT;
}

#[interface("26e4185f-0528-475f-acaf-abe89ba6017d")]
unsafe trait ITheme: IUnknown {
    fn get_display_name(&self, name: *mut BSTR) -> HRESULT;
}

pub fn is_enabled() -> bool {
    CURRENT_USER
        .open(SETTINGS)
        .and_then(|key| key.get_u32("EnabledState"))
        .is_ok_and(|state| state == 1)
}

/// The theme's name in the user's language.
fn theme_name() -> Result<String> {
    let source = HSTRING::from(format!("@{}\\{THEME_NAME}", windows_folder()?));
    let mut name = [0u16; 260];
    unsafe { SHLoadIndirectString(&source, &mut name, None)? };
    let length = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    Ok(String::from_utf16(&name[..length])?)
}

/// Needs COM on this thread as a single-threaded apartment.
fn find_theme() -> Result<(IThemeManager2, i32)> {
    let expected = theme_name()?;
    unsafe {
        let manager: IThemeManager2 = CoCreateInstance(&THEME_MANAGER, None, CLSCTX_ALL)?;
        manager.init(0).ok()?;
        let mut count = 0;
        manager.get_theme_count(&mut count).ok()?;
        for index in 0..count {
            let mut theme = None;
            manager.get_theme(index, &mut theme).ok()?;
            let mut name = BSTR::new();
            theme
                .ok_or("Windows didn't return a theme")?
                .get_display_name(&mut name)
                .ok()?;
            if name == expected.as_str() {
                return Ok((manager, index));
            }
        }
    }
    Err("Windows has no Spotlight theme".into())
}

/// Runs `action` on its own thread, because the theme manager needs a single-threaded apartment.
fn with_theme<T: Send + 'static>(
    action: impl FnOnce(IThemeManager2, i32) -> Result<T> + Send + 'static,
) -> Result<T> {
    thread::spawn(move || -> std::result::Result<T, String> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok() }
            .map_err(|e| e.to_string())?;
        let result = find_theme()
            .and_then(|(manager, index)| action(manager, index))
            .map_err(|e| e.to_string());
        unsafe { CoUninitialize() };
        result
    })
    .join()
    .map_err(|_| "Turning on Spotlight stopped unexpectedly")?
    .map_err(Into::into)
}

/// Fails if Windows doesn't have Spotlight or a policy turns it off.
pub fn enable() -> Result<()> {
    with_theme(|manager, index| {
        let flags = ONLY_BACKGROUND | NO_HOURGLASS;
        unsafe { manager.set_current_theme(HWND::default(), index, 1, flags, 0) }.ok()?;
        Ok(())
    })?;
    for _ in 0..50 {
        if is_enabled() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("Windows did not turn on Spotlight".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the themes of Windows 11, which Windows Server lacks"]
    fn windows_lists_its_spotlight_theme() {
        assert!(with_theme(|_, index| Ok(index)).unwrap() >= 0);
    }
}
