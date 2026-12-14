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

pub struct Hidden {
    path: PathBuf,
    windows: BTreeMap<WindowId, Saved>,
}

impl Hidden {
    pub fn load() -> Result<Self> {
        let path =
            std::env::current_exe()?.with_file_name(format!("hidden-{}.json", identity::sid()?));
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
        if self.windows.remove(&id).is_some() {
            self.save()?;
        }
        Ok(())
    }

    /// Shows one saved window again, if it is still the same window. Returns an error and keeps
    /// the entry when Windows refuses, so a later try can show it.
    pub fn show(&mut self, id: WindowId, cloaker: &mut Option<cloak::Cloaker>) -> Result<()> {
        let Some(saved) = self.windows.get(&id) else {
            return Ok(());
        };
        let window = platform::hwnd(id);
        if platform::is_same(window, saved.identity, &saved.class) {
            cloak::set(cloaker, window, false)?;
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
