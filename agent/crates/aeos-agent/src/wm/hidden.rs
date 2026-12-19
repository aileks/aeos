//! Windows Aeos hid. Each is saved beside the protected binaries before it's cloaked, so a crash,
//! kill, or lost session never leaves a window hidden: the next start, revert-all, recovery, and
//! uninstall show it again. A handle is trusted only while it belongs to the same process and
//! class, so a reused handle is never touched.

use super::{cloak, pins::Pins, platform};
use crate::{Result, identity, journal};
use aeos_agent_core::workspaces::{Identity, WindowId};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io::ErrorKind, path::PathBuf, thread};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};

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

pub struct Hidden {
    path: PathBuf,
    windows: BTreeMap<WindowId, Saved>,
}

impl Hidden {
    pub fn load() -> Result<Self> {
        let path =
            std::env::current_exe()?.with_file_name(format!("hidden-{}.json", identity::sid()?));
        Self::load_from(path)
    }

    fn load_from(path: PathBuf) -> Result<Self> {
        let windows = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self { path, windows })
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

    /// Saves a window before it is hidden.
    pub fn add(&mut self, id: WindowId, saved: Saved) -> Result<()> {
        self.windows.insert(id, saved);
        self.save()
    }

    fn remove(&mut self, id: WindowId) -> Result<()> {
        if let Some(saved) = self.windows.remove(&id)
            && let Err(error) = self.save()
        {
            self.windows.insert(id, saved);
            return Err(error);
        }
        Ok(())
    }

    /// Returns false for a closed or reused handle. Failed queries and uncloaks leave the entry in
    /// the journal for retry.
    pub fn show(&mut self, id: WindowId, cloaker: &mut Option<cloak::Cloaker>) -> Result<bool> {
        self.restore(id, Saved::read, |id| {
            cloak::set(cloaker, platform::hwnd(id), false)
        })
    }

    fn restore(
        &mut self,
        id: WindowId,
        read: impl FnOnce(WindowId) -> Result<Option<Saved>>,
        show: impl FnOnce(WindowId) -> Result<()>,
    ) -> Result<bool> {
        let Some(saved) = self.windows.get(&id) else {
            return Ok(false);
        };
        let matches = saved.matches(read(id)?)?;
        if matches {
            show(id)?;
        }
        self.remove(id)?;
        Ok(matches)
    }

    /// Put restored windows behind visible ones unless they have their own always-on-top setting.
    pub fn show_all(&mut self, cloaker: &mut Option<cloak::Cloaker>) -> Result<()> {
        self.restore_all(Saved::read, |id| {
            let window = platform::hwnd(id);
            platform::send_to_back(window);
            cloak::set(cloaker, window, false)
        })
    }

    fn restore_all(
        &mut self,
        mut read: impl FnMut(WindowId) -> Result<Option<Saved>>,
        mut show: impl FnMut(WindowId) -> Result<()>,
    ) -> Result<()> {
        let mut first_error = None;
        for id in self.ids() {
            if let Err(error) = self.restore(id, &mut read, &mut show) {
                first_error.get_or_insert(error);
            }
        }
        if let Some(error) = first_error {
            let count = self.windows.len();
            let noun = if count == 1 { "window" } else { "windows" };
            return Err(format!("Couldn't recover {count} {noun}. {error}").into());
        }
        Ok(())
    }

    /// Keeps the former journal entries to check saved assignments after recovery.
    pub fn restore_at_start(
        &mut self,
        cloaker: &mut Option<cloak::Cloaker>,
    ) -> Result<BTreeMap<WindowId, Saved>> {
        let previously_hidden = self.windows.clone();
        self.show_all(cloaker)?;
        Ok(previously_hidden)
    }
}

/// Releases pins and shows windows left hidden by a stopped or disabled manager. Runs on its own thread,
/// since the shell's COM objects need a single-threaded apartment.
pub fn recover() -> Result<()> {
    thread::spawn(|| -> std::result::Result<(), String> {
        let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let pins = Pins::load().and_then(|mut pins| pins.restore());
        let hidden = Hidden::load().and_then(|mut hidden| hidden.show_all(&mut None));
        let result = hidden.and(pins).map_err(|e| e.to_string());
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
    };
    (hidden, path)
}

#[cfg(test)]
mod tests {
    use super::*;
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
        for id in 1..=6 {
            hidden.add(id, saved.clone())?;
        }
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
                    Ok(())
                },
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
                Ok(())
            },
        )?;
        assert_eq!(shown, [6, 1, 4, 5]);
        assert!(Hidden::load_from(path.clone())?.ids().is_empty());
        fs::remove_file(path)?;
        Ok(())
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
        hidden.add(
            id,
            Saved {
                identity,
                class: "Button".into(),
            },
        )?;
        let recovered = hidden.restore_at_start(&mut None)?;
        assert!(!hidden.contains(id));
        assert_eq!(recovered[&id].identity, identity);
        assert_ne!(Saved::read(id)?.as_ref(), Some(&recovered[&id]));
        unsafe { DestroyWindow(window)? };
        fs::remove_file(path)?;
        Ok(())
    }
}
