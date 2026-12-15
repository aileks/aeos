//! The windows Aeos hid. Each is saved before it is cloaked, beside the protected binaries, so a
//! crash, a kill or a lost session never leaves a window hidden: the next start, revert-all,
//! recovery, and uninstall show it again. A handle is trusted only while it still belongs to the
//! same process and class, so a reused handle is never touched.

use super::{cloak, platform};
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
    pub fn matches(&self, id: WindowId) -> bool {
        platform::is_same(platform::hwnd(id), self.identity, &self.class)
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

    pub fn ids(&self) -> Vec<WindowId> {
        self.windows.keys().copied().collect()
    }

    /// Saves a window before it is hidden.
    pub fn add(&mut self, id: WindowId, saved: Saved) -> Result<()> {
        self.windows.insert(id, saved);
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

    /// Shows one saved window again, if it is still the same window. Returns an error and keeps
    /// the entry when Windows refuses, so a later try can show it.
    pub fn show(&mut self, id: WindowId, cloaker: &mut Option<cloak::Cloaker>) -> Result<()> {
        let Some(saved) = self.windows.get(&id) else {
            return Ok(());
        };
        if saved.matches(id) {
            cloak::set(cloaker, platform::hwnd(id), false)?;
        }
        self.remove(id)
    }

    /// Shows every saved window. Returns how many are still hidden.
    pub fn show_all(&mut self, cloaker: &mut Option<cloak::Cloaker>) -> usize {
        self.ids()
            .into_iter()
            .filter(|&id| self.show(id, cloaker).is_err())
            .count()
    }

    /// Keeps the former journal entries for checking saved assignments after recovery.
    pub fn restore_at_start(
        &mut self,
        cloaker: &mut Option<cloak::Cloaker>,
    ) -> Result<BTreeMap<WindowId, Saved>> {
        let previously_hidden = self.windows.clone();
        let remaining = self.show_all(cloaker);
        if remaining != 0 {
            return Err(format!("{remaining} hidden windows couldn't be recovered").into());
        }
        Ok(previously_hidden)
    }
}

/// Shows every window a stopped or disabled window manager left hidden. Runs on a thread of its
/// own, because the shell's COM objects need a single-threaded apartment.
pub fn recover() -> Result<()> {
    thread::spawn(|| -> std::result::Result<(), String> {
        let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let result = Hidden::load()
            .map_err(|e| e.to_string())
            .and_then(|mut hidden| {
                let mut cloaker = None;
                match hidden.show_all(&mut cloaker) {
                    0 => Ok(()),
                    left => Err(format!("{left} hidden windows couldn't be shown")),
                }
            });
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
        assert!(!recovered[&id].matches(id));
        unsafe { DestroyWindow(window)? };
        fs::remove_file(path)?;
        Ok(())
    }
}
