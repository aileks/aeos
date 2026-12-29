//! Persist each window before cloaking it so recovery can show it after a crash.
//! Check both process and class before trusting a saved handle.

use super::{cloak, pins::Pins, platform};
use crate::{Result, journal};
use aeos_agent_core::workspaces::{Identity, WindowId};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};

/// How long a window its app hid gets to show itself, so Aeos can uncloak it.
const REVEAL_WAIT: Duration = Duration::from_millis(500);
/// How long Explorer gets to show windows after it accepts the requests.
const SHOW_WAIT: Duration = Duration::from_secs(4);
/// On build 26300, a new Explorer accepted a request for Calculator but kept it hidden.
const NEW_EXPLORER_WAIT: Duration = Duration::from_secs(1);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Saved {
    pub identity: Identity,
    pub class: String,
}

impl Saved {
    /// Only a closed window is absent. A failed query may be temporary.
    pub fn read(id: WindowId) -> Result<Option<Self>> {
        let window = platform::hwnd(id);
        if !platform::exists(window) {
            return Ok(None);
        }
        let identity = platform::identity(window).ok_or("Couldn't verify the window's process")?;
        let class = platform::class(window);
        if class.is_empty() {
            return Err("Couldn't verify the window's class".into());
        }
        Ok(Some(Self { identity, class }))
    }

    pub(super) fn matches(&self, current: Option<Self>) -> Result<bool> {
        let Some(current) = current else {
            return Ok(false);
        };
        if self.identity == current.identity && self.class.is_empty() {
            return Err("The saved window class is missing".into());
        }
        Ok(*self == current)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Shown,
    /// The handle was closed or reused, so its entry is gone.
    Closed,
    /// The entry stays until the app shows the window again.
    HiddenByApp,
}

/// Windows can't uncloak a window after its app hides it. It would still be cloaked when the app
/// shows it again.
fn uncloak(id: WindowId, cloaker: &mut Option<cloak::Cloaker>) -> Result<Outcome> {
    let window = platform::hwnd(id);
    let result = cloak::set(cloaker, window, false);
    if platform::is_visible(window) {
        result?;
    } else if platform::is_cloaked(window) {
        return Ok(Outcome::HiddenByApp);
    }
    Ok(Outcome::Shown)
}

/// Shows a window its app hid just long enough to uncloak it, then hides it again.
fn uncloak_hidden(id: WindowId, cloaker: &mut Option<cloak::Cloaker>) -> Result<Outcome> {
    let window = platform::hwnd(id);
    let deadline = Instant::now() + REVEAL_WAIT;
    platform::set_visible(window, true);
    while platform::is_cloaked(window) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
        if platform::is_visible(window) {
            let _ = cloak::set(cloaker, window, false);
        }
    }
    platform::set_visible(window, false);
    Ok(if platform::is_cloaked(window) {
        Outcome::HiddenByApp
    } else {
        Outcome::Shown
    })
}

/// A window on another virtual desktop stays cloaked, and that's fine.
fn is_still_hidden(id: WindowId) -> bool {
    let window = platform::hwnd(id);
    platform::is_visible(window)
        && platform::is_cloaked(window)
        && platform::is_on_current_desktop(window)
}

/// Repeats requests until no window has been hidden for as long as `steady`. Returns the windows that are
/// still hidden after `limit`.
fn wait_until_shown(
    windows: &BTreeMap<WindowId, Saved>,
    steady: Duration,
    limit: Duration,
    read: impl Fn(WindowId) -> Result<Option<Saved>>,
    is_hidden: impl Fn(WindowId) -> bool,
    mut show: impl FnMut(WindowId),
) -> Vec<WindowId> {
    let started = Instant::now();
    let mut shown_since = None;
    loop {
        // A window can close at any time, and Windows can give its handle to another one.
        let hidden: Vec<_> = windows
            .iter()
            .filter(|&(&id, _)| is_hidden(id))
            .map(|(&id, saved)| (id, read(id).and_then(|current| saved.matches(current))))
            .filter(|(_, is_same)| !matches!(is_same, Ok(false)))
            .collect();
        if hidden.is_empty() {
            if shown_since.get_or_insert_with(Instant::now).elapsed() >= steady {
                return Vec::new();
            }
        } else {
            if started.elapsed() >= limit {
                return hidden.into_iter().map(|(id, _)| id).collect();
            }
            shown_since = None;
            for (id, is_same) in hidden {
                if is_same.is_ok() {
                    show(id);
                }
            }
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn confirm_shown(
    windows: &BTreeMap<WindowId, Saved>,
    cloaker: &mut Option<cloak::Cloaker>,
) -> Vec<WindowId> {
    if windows.is_empty() {
        return Vec::new();
    }
    let steady = if crate::desktop::is_explorer_new() {
        NEW_EXPLORER_WAIT
    } else {
        Duration::ZERO
    };
    wait_until_shown(
        windows,
        steady,
        SHOW_WAIT,
        Saved::read,
        is_still_hidden,
        |id| {
            let _ = cloak::set(cloaker, platform::hwnd(id), false);
        },
    )
}

/// Fails if apps that aren't responding kept windows cloaked.
pub fn check_released(cloaked: usize) -> Result<()> {
    if cloaked == 0 {
        return Ok(());
    }
    let noun = if cloaked == 1 { "window" } else { "windows" };
    Err(
        format!("Couldn't recover {cloaked} {noun}. An app that hid its window isn't responding")
            .into(),
    )
}

/// `hiddenByApps` lets an upgrade continue, because the next agent keeps watching those windows.
/// Uninstall can't.
pub fn released_reply(cloaked: usize) -> Value {
    match check_released(cloaked) {
        Ok(()) => json!({"ok":true}),
        Err(error) => json!({"ok":false,"error":error.to_string(),"hiddenByApps":cloaked}),
    }
}

pub struct Hidden {
    path: PathBuf,
    windows: BTreeMap<WindowId, Saved>,
    /// Shown and closed windows that are still in the file.
    shown: BTreeMap<WindowId, Saved>,
}

impl Hidden {
    pub fn load() -> Result<Self> {
        Self::load_from(journal::user_path("hidden", "json")?)
    }

    fn load_from(path: PathBuf) -> Result<Self> {
        let windows = journal::read(&path)?;
        Ok(Self {
            path,
            windows,
            shown: BTreeMap::new(),
        })
    }

    fn save(&self) -> Result<()> {
        journal::write(&self.path, &self.windows)
    }

    pub fn contains(&self, id: WindowId) -> bool {
        self.windows.contains_key(&id)
    }

    pub fn matches(&self, id: WindowId) -> Result<bool> {
        match self.windows.get(&id) {
            Some(saved) => saved.matches(Saved::read(id)?),
            None => Ok(false),
        }
    }

    /// Explorer lost the cloak. Rechecks the saved handle before hiding it again.
    pub fn recloak(&mut self, id: WindowId, cloaker: &mut Option<cloak::Cloaker>) -> Result<bool> {
        if !self.matches(id)? {
            self.remove(id)?;
            return Ok(false);
        }
        cloak::set(cloaker, platform::hwnd(id), true)?;
        Ok(true)
    }

    pub fn ids(&self) -> Vec<WindowId> {
        self.windows.keys().copied().collect()
    }

    pub fn add(&mut self, windows: impl IntoIterator<Item = (WindowId, Saved)>) -> Result<()> {
        self.windows.extend(windows);
        self.save()
    }

    pub fn remove(&mut self, id: WindowId) -> Result<()> {
        if let Some(saved) = self.windows.remove(&id)
            && let Err(error) = self.save()
        {
            self.windows.insert(id, saved);
            return Err(error);
        }
        Ok(())
    }

    /// Failed queries and uncloaks leave the entry in the journal for retry.
    pub fn show(&mut self, id: WindowId, cloaker: &mut Option<cloak::Cloaker>) -> Result<Outcome> {
        let outcome = self.show_unsaved(id, cloaker)?;
        self.save_shown()?;
        Ok(outcome)
    }

    /// Leaves the file alone, so showing many windows can end with one `save_shown`. If Aeos stops
    /// before that, the next start only shows them again.
    pub fn show_unsaved(
        &mut self,
        id: WindowId,
        cloaker: &mut Option<cloak::Cloaker>,
    ) -> Result<Outcome> {
        self.restore(id, Saved::read, |id| uncloak(id, cloaker))
    }

    /// A failed write keeps the entries for the next attempt.
    pub fn save_shown(&mut self) -> Result<()> {
        if self.shown.is_empty() {
            return Ok(());
        }
        let shown = std::mem::take(&mut self.shown);
        self.save().inspect_err(|_| self.windows.extend(shown))
    }

    fn restore(
        &mut self,
        id: WindowId,
        read: impl FnOnce(WindowId) -> Result<Option<Saved>>,
        show: impl FnOnce(WindowId) -> Result<Outcome>,
    ) -> Result<Outcome> {
        let Some(saved) = self.windows.get(&id) else {
            return Ok(Outcome::Closed);
        };
        let outcome = if saved.matches(read(id)?)? {
            show(id)?
        } else {
            Outcome::Closed
        };
        if outcome != Outcome::HiddenByApp
            && let Some(saved) = self.windows.remove(&id)
        {
            self.shown.insert(id, saved);
        }
        Ok(outcome)
    }

    /// Put restored windows behind visible ones unless they have their own always-on-top setting.
    pub fn show_all(&mut self, cloaker: &mut Option<cloak::Cloaker>) -> Result<()> {
        let cloaker = RefCell::new(cloaker);
        self.restore_all(
            Saved::read,
            |id| {
                platform::send_to_back(platform::hwnd(id));
                uncloak(id, &mut cloaker.borrow_mut())
            },
            |windows| confirm_shown(windows, &mut cloaker.borrow_mut()),
        )
    }

    /// Uncloaks even the windows their apps hid, for when nothing watches the windows afterward.
    /// Returns how many stay cloaked because their app isn't responding.
    pub fn release_all(&mut self, cloaker: &mut Option<cloak::Cloaker>) -> Result<usize> {
        let mut cloaked = 0;
        let cloaker = RefCell::new(cloaker);
        self.restore_all(
            Saved::read,
            |id| {
                let cloaker = &mut cloaker.borrow_mut();
                platform::send_to_back(platform::hwnd(id));
                let mut outcome = uncloak(id, cloaker)?;
                if outcome == Outcome::HiddenByApp {
                    outcome = uncloak_hidden(id, cloaker)?;
                }
                cloaked += usize::from(outcome == Outcome::HiddenByApp);
                Ok(outcome)
            },
            |windows| confirm_shown(windows, &mut cloaker.borrow_mut()),
        )?;
        Ok(cloaked)
    }

    /// `confirm` gets the shown and closed windows and returns those that are still hidden. They keep their
    /// entries.
    fn restore_all(
        &mut self,
        mut read: impl FnMut(WindowId) -> Result<Option<Saved>>,
        mut show: impl FnMut(WindowId) -> Result<Outcome>,
        confirm: impl FnOnce(&BTreeMap<WindowId, Saved>) -> Vec<WindowId>,
    ) -> Result<()> {
        let mut first_error = None;
        for id in self.ids() {
            if let Err(error) = self.restore(id, &mut read, &mut show) {
                first_error.get_or_insert(error);
            }
        }
        for id in confirm(&self.shown) {
            if let Some(saved) = self.shown.remove(&id) {
                self.windows.insert(id, saved);
                first_error.get_or_insert_with(|| "Explorer didn't show every window".into());
            }
        }
        if let Err(error) = self.save_shown() {
            first_error.get_or_insert(error);
        }
        if let Some(error) = first_error {
            let count = self.windows.len();
            let noun = if count == 1 { "window" } else { "windows" };
            return Err(format!("Couldn't recover {count} {noun}. {error}").into());
        }
        Ok(())
    }

    /// Keeps the former journal entries to check saved assignments after recovery, even a failed one.
    pub fn restore_at_start(
        &mut self,
        cloaker: &mut Option<cloak::Cloaker>,
    ) -> (BTreeMap<WindowId, Saved>, Result<()>) {
        let previously_hidden = self.windows.clone();
        (previously_hidden, self.show_all(cloaker))
    }
}

/// Recovery runs on a separate thread because shell COM objects need a single-threaded apartment.
/// Returns the same count as `release_all`.
pub fn recover() -> Result<usize> {
    thread::spawn(|| -> std::result::Result<usize, String> {
        let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let pins = Pins::load().and_then(|mut pins| pins.restore());
        let hidden = Hidden::load().and_then(|mut hidden| hidden.release_all(&mut None));
        let result = hidden
            .and_then(|cloaked| pins.map(|()| cloaked))
            .map_err(|e| e.to_string());
        if initialized {
            unsafe { CoUninitialize() };
        }
        result
    })
    .join()
    .map_err(|_| "Window recovery stopped unexpectedly")?
    .map_err(Into::into)
}

#[cfg(test)]
pub(super) fn test_journal(name: &str) -> (Hidden, PathBuf) {
    let path = std::env::temp_dir().join(format!("aeos-{name}-{}.json", std::process::id()));
    let hidden = Hidden {
        path: path.clone(),
        windows: BTreeMap::new(),
        shown: BTreeMap::new(),
    };
    (hidden, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use windows::{
        Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WINDOW_STYLE,
        },
        core::w,
    };

    #[test]
    fn failed_queries_keep_only_unresolved_windows_for_retry() -> Result<()> {
        let (mut hidden, path) = test_journal("partial-recovery");
        let saved = Saved {
            identity: Identity {
                pid: 10,
                started: 42,
            },
            class: "Button".into(),
        };
        hidden.add((1..=6).map(|id| (id, saved.clone())))?;
        let mut shown = Vec::new();
        let error = hidden
            .restore_all(
                |id| match id {
                    1 => Err("Process query failed".into()),
                    2 => Ok(None),
                    3 => Ok(Some(Saved {
                        identity: Identity {
                            started: 43,
                            ..saved.identity
                        },
                        ..saved.clone()
                    })),
                    4 => Err("Class query failed".into()),
                    _ => Ok(Some(saved.clone())),
                },
                |id| {
                    if id == 5 {
                        return Err("Uncloak failed".into());
                    }
                    shown.push(id);
                    Ok(Outcome::Shown)
                },
                |_| vec![],
            )
            .unwrap_err();
        assert!(error.to_string().contains("Process query failed"));
        assert_eq!(shown, [6]);
        let mut retry = Hidden::load_from(path.clone())?;
        assert_eq!(retry.ids(), [1, 4, 5]);
        retry.restore_all(
            |_| Ok(Some(saved.clone())),
            |id| {
                shown.push(id);
                Ok(Outcome::Shown)
            },
            |_| vec![],
        )?;
        assert_eq!(shown, [6, 1, 4, 5]);
        assert!(Hidden::load_from(path.clone())?.ids().is_empty());
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn showing_many_windows_saves_them_once_and_keeps_them_if_that_fails() -> Result<()> {
        let (mut hidden, path) = test_journal("shown-once");
        let saved = Saved {
            identity: Identity {
                pid: 10,
                started: 42,
            },
            class: "Button".into(),
        };
        hidden.add((1..=3).map(|id| (id, saved.clone())))?;
        hidden.restore_all(
            |_| Ok(Some(saved.clone())),
            |_| {
                assert_eq!(Hidden::load_from(path.clone())?.ids(), [1, 2, 3]);
                Ok(Outcome::Shown)
            },
            |_| vec![],
        )?;
        assert!(Hidden::load_from(path.clone())?.ids().is_empty());
        fs::remove_file(path)?;

        hidden.add((1..=3).map(|id| (id, saved.clone())))?;
        let path = std::mem::replace(&mut hidden.path, "missing-folder/hidden.json".into());
        let result = hidden.restore_all(
            |_| Ok(Some(saved.clone())),
            |_| Ok(Outcome::Shown),
            |_| vec![],
        );
        assert!(result.is_err());
        assert_eq!(hidden.ids(), [1, 2, 3]);
        hidden.path = path.clone();
        hidden.restore_all(
            |_| Ok(Some(saved.clone())),
            |_| Ok(Outcome::Shown),
            |_| vec![],
        )?;
        assert!(Hidden::load_from(path.clone())?.ids().is_empty());
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn a_window_its_app_hid_stays_recorded_without_failing_recovery() -> Result<()> {
        let (mut hidden, path) = test_journal("hidden-by-app");
        let saved = Saved {
            identity: Identity {
                pid: 10,
                started: 42,
            },
            class: "Button".into(),
        };
        hidden.add([(1, saved.clone()), (2, saved.clone())])?;
        hidden.restore_all(
            |_| Ok(Some(saved.clone())),
            |id| {
                Ok(if id == 1 {
                    Outcome::HiddenByApp
                } else {
                    Outcome::Shown
                })
            },
            |_| vec![],
        )?;
        assert_eq!(Hidden::load_from(path.clone())?.ids(), [1]);
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn a_window_explorer_keeps_hidden_stays_recorded_for_a_retry() -> Result<()> {
        let (mut hidden, path) = test_journal("kept-hidden");
        let saved = Saved {
            identity: Identity {
                pid: 10,
                started: 42,
            },
            class: "Button".into(),
        };
        hidden.add((1..=3).map(|id| (id, saved.clone())))?;
        let show = |_| Ok(Outcome::Shown);
        let read = |_| Ok(Some(saved.clone()));
        let error = hidden
            .restore_all(read, show, |shown| {
                assert!(shown.keys().eq(&[1, 2, 3]));
                vec![2]
            })
            .unwrap_err();
        assert!(error.to_string().contains("1 window"));
        assert_eq!(Hidden::load_from(path.clone())?.ids(), [2]);
        hidden.restore_all(read, show, |_| vec![])?;
        assert!(Hidden::load_from(path.clone())?.ids().is_empty());
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn a_window_explorer_hides_again_is_shown_again() {
        let ms = Duration::from_millis;
        let saved = Saved {
            identity: Identity {
                pid: 10,
                started: 42,
            },
            class: "Button".into(),
        };
        let windows = BTreeMap::from([(1, saved.clone()), (2, saved.clone())]);
        let read = |_| Ok(Some(saved.clone()));
        let started = Instant::now();
        let hidden = std::cell::Cell::new(true);
        let requests = std::cell::Cell::new(0);
        // Explorer takes the first request and hides the window again soon after.
        let is_hidden = |id| {
            if id == 2 && requests.get() == 1 && started.elapsed() > ms(100) {
                hidden.set(true);
            }
            id == 2 && hidden.get()
        };
        let show = |id| {
            assert_eq!(id, 2);
            requests.set(requests.get() + 1);
            hidden.set(false);
        };
        let still = wait_until_shown(&windows, ms(200), ms(2000), read, is_hidden, show);
        assert!(still.is_empty());
        assert_eq!(requests.get(), 2);
        assert!(started.elapsed() >= ms(300));

        let still = wait_until_shown(&windows, ms(0), ms(100), read, |id| id == 1, |_| {});
        assert_eq!(still, [1]);
    }

    #[test]
    fn repeats_leave_closed_and_replaced_windows_alone() {
        let ms = Duration::from_millis;
        let saved = Saved {
            identity: Identity {
                pid: 10,
                started: 42,
            },
            class: "Button".into(),
        };
        let other = Saved {
            identity: Identity {
                pid: 11,
                started: 43,
            },
            ..saved.clone()
        };
        let windows: BTreeMap<_, _> = (1..=4).map(|id| (id, saved.clone())).collect();
        let requests = RefCell::new(Vec::new());
        // The app closes window 3 after the first request, and another window gets its handle.
        let read = |id| match id {
            1 => Ok(None),
            2 => Ok(Some(other.clone())),
            3 if requests.borrow().contains(&3) => Ok(Some(other.clone())),
            4 => Err("Process query failed".into()),
            _ => Ok(Some(saved.clone())),
        };
        let show = |id| requests.borrow_mut().push(id);
        let still = wait_until_shown(&windows, ms(0), ms(150), read, |_| true, show);
        // Nobody knows whether window 4 is the right one, so it keeps its record.
        assert_eq!(still, [4]);
        assert_eq!(*requests.borrow(), [3]);
    }

    #[test]
    fn only_windows_hidden_by_their_apps_let_an_upgrade_continue() {
        assert_eq!(released_reply(0), json!({"ok":true}));
        let reply = released_reply(2);
        assert_eq!(reply["ok"], false);
        assert_eq!(reply["hiddenByApps"], 2);
        assert!(reply["error"].as_str().unwrap().contains("2 windows"));
    }

    #[test]
    fn startup_rejects_a_reused_handle_with_the_same_process_and_a_different_class() -> Result<()> {
        let window = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!(""),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )?
        };
        let (mut hidden, path) = test_journal("reused-handle");
        let id = platform::id(window);
        let identity = platform::identity(window).unwrap();
        hidden.add([(
            id,
            Saved {
                identity,
                class: "Button".into(),
            },
        )])?;
        let (recovered, result) = hidden.restore_at_start(&mut None);
        result?;
        assert!(!hidden.contains(id));
        assert_eq!(recovered[&id].identity, identity);
        assert_ne!(Saved::read(id)?.as_ref(), Some(&recovered[&id]));
        unsafe { DestroyWindow(window)? };
        fs::remove_file(path)?;
        Ok(())
    }
}
