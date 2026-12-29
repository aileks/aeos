//! Cloaking hides windows without losing their bounds or taskbar entries.
//! The undocumented `IApplicationViewCollection` works on Windows 11 build 26300.
//! If it fails, show all windows and pause workspaces until it works again.

use super::platform;
use crate::{Result, log};
use std::fmt;
use windows::Win32::{
    Foundation::HWND,
    System::Com::{CLSCTX_ALL, CoCreateInstance, IServiceProvider},
};
use windows_core::{GUID, HRESULT, IUnknown, Interface, interface};

const CLSID_IMMERSIVE_SHELL: GUID = GUID::from_u128(0xC2F03A33_21F5_47FA_B4BB_156362A2F239);
/// `APPLICATION_VIEW_CLOAK_TYPE_DEFAULT`.
const CLOAK_TYPE: u32 = 1;
/// Flag that cloaks. Zero uncloaks.
const CLOAKED: i32 = 2;

// Only the methods Aeos calls matter. The others hold their table slots.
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
            let (lookup, lookup_ms) = log::timed(|| self.0.get_view_for_hwnd(window, &mut view));
            let action = if hidden { "Hide" } else { "Show" };
            if lookup.is_err() || view.is_none() {
                log::detailed(|| {
                    format!(
                        "{action} window {}: GetViewForHwnd failed after {lookup_ms} ms",
                        platform::id(window)
                    )
                });
            }
            lookup.ok()?;
            let view = view.ok_or("The window has no application view")?;
            let (result, cloak_ms) =
                log::timed(|| view.set_cloak(CLOAK_TYPE, if hidden { CLOAKED } else { 0 }));
            log::detailed(|| {
                format!(
                    "{action} window {}: GetViewForHwnd {lookup_ms} ms, SetCloak {cloak_ms} ms, success {}",
                    platform::id(window),
                    result.is_ok()
                )
            });
            result.ok()?;
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum Failure {
    /// Explorer isn't answering, so no window can be hidden or shown.
    Shell(String),
    /// Explorer refused this window. Others can still work.
    Window(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Shell(reason) | Self::Window(reason)) = self;
        f.write_str(reason)
    }
}

impl std::error::Error for Failure {}

/// Explorer restarts drop the shell's objects, so a failed call is retried once with new ones.
pub fn set(
    cloaker: &mut Option<Cloaker>,
    window: HWND,
    hidden: bool,
) -> std::result::Result<(), Failure> {
    #[cfg(test)]
    if let Some(answer) = fake::answer(window) {
        return answer;
    }
    if let Some(current) = cloaker.as_ref()
        && current.set(window, hidden).is_ok()
    {
        return Ok(());
    }
    let fresh = Cloaker::new().map_err(|e| Failure::Shell(e.to_string()))?;
    let result = fresh.set(window, hidden);
    *cloaker = Some(fresh);
    result.map_err(|e| Failure::Window(e.to_string()))
}

/// Stands in for Explorer on the current thread.
#[cfg(test)]
pub mod fake {
    use super::{Failure, HWND};
    use std::cell::RefCell;

    pub enum Explorer {
        Down,
        Refuses(Vec<HWND>),
    }

    thread_local! {
        pub static EXPLORER: RefCell<Option<Explorer>> = const { RefCell::new(None) };
    }

    pub fn answer(window: HWND) -> Option<Result<(), Failure>> {
        EXPLORER.with_borrow(|explorer| {
            Some(match explorer.as_ref()? {
                Explorer::Down => Err(Failure::Shell("Explorer is down".into())),
                Explorer::Refuses(windows) if windows.contains(&window) => {
                    Err(Failure::Window("Refused".into()))
                }
                Explorer::Refuses(_) => Ok(()),
            })
        })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::wm::{
        hidden::{Outcome, Saved, test_journal},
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

    pub fn pump(duration: Duration) {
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

    /// Has no title bar, so an installed agent leaves it alone.
    pub unsafe fn test_window() -> HWND {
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
                WS_POPUP,
                100,
                100,
                200,
                120,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap();
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            pump(Duration::from_millis(500));
            window
        }
    }

    #[test]
    #[ignore = "shows a window on the desktop"]
    fn a_window_its_app_hid_while_cloaked_is_visible_when_the_app_shows_it_again() {
        unsafe {
            let window = test_window();
            let mut cloaker = None;
            let (mut hidden, path) = test_journal("cloak-tray");
            let id = platform::id(window);
            let saved = Saved::read(id).unwrap().unwrap();
            for wait in [0, 200] {
                hidden.add([(id, saved.clone())]).unwrap();
                set(&mut cloaker, window, true).unwrap();
                pump(Duration::from_millis(200));
                let _ = ShowWindow(window, SW_HIDE);
                pump(Duration::from_millis(wait));
                assert_eq!(hidden.show(id, &mut cloaker).unwrap(), Outcome::HiddenByApp);
                hidden.show_all(&mut cloaker).unwrap();
                assert!(hidden.contains(id));
                let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
                // Windows takes a moment to record a window its app shows.
                pump(Duration::from_millis(50));
                assert_eq!(hidden.show(id, &mut cloaker).unwrap(), Outcome::Shown);
                pump(Duration::from_millis(200));
                assert!(!platform::is_cloaked(window));
                assert!(!hidden.contains(id));
            }
            DestroyWindow(window).unwrap();
            std::fs::remove_file(path).unwrap();
        }
    }

    /// Uninstall stops the agent and deletes its records after this, so nothing can uncloak the window later.
    #[test]
    #[ignore = "shows a window on the desktop"]
    fn a_window_its_app_hid_is_not_cloaked_after_the_last_recovery() {
        let (sender, windows) = std::sync::mpsc::channel();
        std::thread::spawn(move || unsafe {
            sender.send(platform::id(test_window())).unwrap();
            pump(Duration::from_secs(10));
        });
        let id = windows.recv().unwrap();
        let window = platform::hwnd(id);
        let settle = || std::thread::sleep(Duration::from_millis(200));
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap() };
        let mut cloaker = None;
        let (mut hidden, path) = test_journal("cloak-uninstall");
        hidden
            .add([(id, Saved::read(id).unwrap().unwrap())])
            .unwrap();
        set(&mut cloaker, window, true).unwrap();
        settle();
        unsafe {
            let _ = ShowWindowAsync(window, SW_HIDE);
        }
        settle();
        assert_eq!(hidden.release_all(&mut cloaker).unwrap(), 0);
        settle();
        assert!(!platform::is_visible(window));
        unsafe {
            let _ = ShowWindowAsync(window, SW_SHOWNOACTIVATE);
        }
        settle();
        assert!(platform::is_visible(window));
        assert!(!platform::is_cloaked(window));
        assert!(hidden.ids().is_empty());
        std::fs::remove_file(path).unwrap();
    }

    /// Requires Explorer and a desktop session. Run with `cargo test -p aeos-agent -- --ignored cloak`.
    #[test]
    #[ignore = "shows a window on the desktop"]
    fn cloak_and_show_a_test_window() {
        unsafe {
            let window = test_window();
            let mut cloaker = None;
            let (mut hidden, path) = test_journal("cloak-test");
            let id = platform::id(window);
            let saved = Saved {
                identity: platform::identity(window).unwrap(),
                class: platform::class(window),
            };
            for _ in 0..2 {
                hidden.add([(id, saved.clone())]).unwrap();
                set(&mut cloaker, window, true).unwrap();
                pump(Duration::from_millis(200));
                assert!(platform::is_cloaked(window));
                let (recovered, result) = hidden.restore_at_start(&mut cloaker);
                result.unwrap();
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
