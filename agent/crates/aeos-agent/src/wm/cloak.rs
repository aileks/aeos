//! Hides and shows windows the way Windows hides the windows of other virtual desktops: the shell
//! cloaks them, so they keep their place, size and taskbar entry but aren't drawn. This uses the
//! undocumented `IApplicationViewCollection`, checked on Windows 11 build 26300. If Windows
//! changes it, creating the collection or cloaking fails, and the agent stops switching
//! workspaces and shows every window again.
//!
//! The COM objects belong to the thread that created them, which must be a single-threaded
//! apartment.

use crate::Result;
use windows::Win32::{
    Foundation::HWND,
    System::Com::{CLSCTX_ALL, CoCreateInstance, IServiceProvider},
};
use windows_core::{GUID, HRESULT, IUnknown, Interface, interface};

const CLSID_IMMERSIVE_SHELL: GUID = GUID::from_u128(0xC2F03A33_21F5_47FA_B4BB_156362A2F239);
/// `APPLICATION_VIEW_CLOAK_TYPE_DEFAULT`.
const CLOAK_TYPE: u32 = 1;
/// The flag that cloaks; zero uncloaks.
const CLOAKED: i32 = 2;

// Only the methods Aeos calls matter. The others hold their places in the table.
#[interface("1841c6d7-4f9d-42c0-af41-8747538f10e5")]
unsafe trait IApplicationViewCollection: IUnknown {
    fn get_views(&self) -> HRESULT;
    fn get_views_by_z_order(&self) -> HRESULT;
    fn get_views_by_app_user_model_id(&self) -> HRESULT;
    fn get_view_for_hwnd(&self, window: HWND, view: *mut Option<IApplicationView>) -> HRESULT;
}

// IApplicationView derives from IInspectable, whose three methods come first.
#[interface("372e1d3b-38d3-42e4-a15b-8ab2b178f513")]
unsafe trait IApplicationView: IUnknown {
    fn get_iids(&self) -> HRESULT;
    fn get_runtime_class_name(&self) -> HRESULT;
    fn get_trust_level(&self) -> HRESULT;
    fn set_focus(&self) -> HRESULT;
    fn switch_to(&self) -> HRESULT;
    fn try_invoke_back(&self) -> HRESULT;
    fn get_thumbnail_window(&self) -> HRESULT;
    fn get_monitor(&self) -> HRESULT;
    fn get_visibility(&self) -> HRESULT;
    fn set_cloak(&self, cloak_type: u32, flags: i32) -> HRESULT;
}

pub struct Cloaker(IApplicationViewCollection);

impl Cloaker {
    /// Needs COM on this thread as a single-threaded apartment, and Explorer running.
    pub fn new() -> Result<Self> {
        unsafe {
            let shell: IServiceProvider =
                CoCreateInstance(&CLSID_IMMERSIVE_SHELL, None, CLSCTX_ALL)?;
            let views: IApplicationViewCollection =
                shell.QueryService(&IApplicationViewCollection::IID)?;
            Ok(Self(views))
        }
    }

    pub fn set(&self, window: HWND, hidden: bool) -> Result<()> {
        unsafe {
            let mut view = None;
            self.0.get_view_for_hwnd(window, &mut view).ok()?;
            let view = view.ok_or("The window has no application view")?;
            view.set_cloak(CLOAK_TYPE, if hidden { CLOAKED } else { 0 })
                .ok()?;
        }
        Ok(())
    }
}

/// Explorer restarts drop the shell's objects, so a failed call is tried once more with new ones.
pub fn set(cloaker: &mut Option<Cloaker>, window: HWND, hidden: bool) -> Result<()> {
    if let Some(current) = cloaker.as_ref()
        && current.set(window, hidden).is_ok()
    {
        return Ok(());
    }
    let fresh = Cloaker::new()?;
    let result = fresh.set(window, hidden);
    *cloaker = Some(fresh);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wm::{
        hidden::{Saved, test_journal},
        platform,
    };
    use std::time::{Duration, Instant};
    use windows::{
        Win32::{
            Foundation::{LPARAM, LRESULT, WPARAM},
            System::{
                Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
                LibraryLoader::GetModuleHandleW,
            },
            UI::WindowsAndMessaging::*,
        },
        core::w,
    };

    unsafe extern "system" fn procedure(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe { DefWindowProcW(window, message, wparam, lparam) }
    }

    fn pump(duration: Duration) {
        let until = Instant::now() + duration;
        let mut message = MSG::default();
        while Instant::now() < until {
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Cloaks and shows a window of this test. Needs a desktop session with Explorer running,
    /// so it only runs when asked: `cargo test -p aeos-agent -- --ignored cloak`.
    #[test]
    #[ignore = "shows a window on the desktop"]
    fn cloak_and_show_a_test_window() {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap();
            let instance = GetModuleHandleW(None).unwrap();
            let class = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance.into(),
                lpszClassName: w!("AeosCloakTest"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let window = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("AeosCloakTest"),
                w!("Aeos cloak test"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                100,
                100,
                400,
                300,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap();
            pump(Duration::from_millis(500));
            let mut cloaker = None;
            let (mut hidden, path) = test_journal("cloak-test");
            let id = platform::id(window);
            let saved = Saved {
                identity: platform::identity(window).unwrap(),
                class: platform::class(window),
            };
            for _ in 0..2 {
                hidden.add(id, saved.clone()).unwrap();
                set(&mut cloaker, window, true).unwrap();
                pump(Duration::from_millis(200));
                assert!(platform::is_cloaked(window));
                let recovered = hidden.restore_at_start(&mut cloaker).unwrap();
                pump(Duration::from_millis(200));
                assert!(!platform::is_cloaked(window));
                assert!(!hidden.contains(id));
                assert_eq!(Saved::read(id).unwrap().as_ref(), Some(&recovered[&id]));
            }
            DestroyWindow(window).unwrap();
            std::fs::remove_file(path).unwrap();
        }
    }
}
