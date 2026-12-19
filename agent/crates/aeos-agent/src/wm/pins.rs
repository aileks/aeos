//! Only windows Aeos promoted from the normal z-order belong in this journal.

use super::{hidden::Saved, platform};
use crate::{Result, identity, journal};
use aeos_agent_core::workspaces::{Identity, WindowId};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::ErrorKind,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
use windows::Win32::Foundation::HWND;

pub(super) struct Pins {
    path: PathBuf,
    saved: BTreeMap<WindowId, Saved>,
    releasing: BTreeSet<WindowId>,
}

impl Pins {
    pub fn load() -> Result<Self> {
        Self::load_from(
            std::env::current_exe()?.with_file_name(format!("pins-{}.json", identity::sid()?)),
        )
    }

    pub fn load_from(path: PathBuf) -> Result<Self> {
        let saved = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            path,
            saved,
            releasing: BTreeSet::new(),
        })
    }

    pub fn pin(&mut self, id: WindowId, identity: Identity) -> Result<()> {
        let window = platform::hwnd(id);
        // A pending unpin can still run after this check. Queue the new pin behind it.
        let topmost = platform::is_topmost(window);
        if topmost && !self.releasing.contains(&id) {
            return Ok(());
        }
        let Some(current) = Saved::read(id)? else {
            return Ok(());
        };
        if current.identity != identity {
            return Ok(());
        }
        let new_pin = self.saved.get(&id) != Some(&current);
        if new_pin {
            // The handle can be reused while a previous release is waiting for confirmation.
            if topmost {
                return Ok(());
            }
            let mut saved = self.saved.clone();
            saved.insert(id, current);
            journal::write(&self.path, &saved)?;
            self.saved = saved;
        }
        if let Err(error) = platform::pin(window) {
            if new_pin {
                self.saved.remove(&id);
                self.releasing.remove(&id);
                journal::write(&self.path, &self.saved)?;
            }
            return Err(error.into());
        }
        self.releasing.remove(&id);
        Ok(())
    }

    /// Queue each release even if the original asynchronous pin hasn't taken effect yet.
    /// A failed identity query or SetWindowPos leaves the entry for the next attempt.
    pub fn release_except(&mut self, wanted: &BTreeSet<WindowId>, fullscreen: Option<HWND>) {
        for (&id, saved) in &self.saved {
            if wanted.contains(&id) || self.releasing.contains(&id) {
                continue;
            }
            match Saved::read(id).and_then(|current| saved.matches(current)) {
                Ok(false) => {}
                Ok(true) if platform::unpin(platform::hwnd(id), fullscreen).is_ok() => {}
                _ => continue,
            }
            self.releasing.insert(id);
        }
    }

    pub fn has_pending_releases(&self) -> bool {
        !self.releasing.is_empty()
    }

    /// Leave unconfirmed pins in the journal so the next window event can retry them.
    pub fn confirm_releases(&mut self) -> Result<()> {
        let result = self.remove_released();
        self.releasing.clear();
        result
    }

    /// SetWindowPos can return before the target thread has changed the flag.
    fn remove_released(&mut self) -> Result<()> {
        let mut saved = self.saved.clone();
        for &id in &self.releasing {
            let Ok(same_window) = Saved::read(id).and_then(|current| saved[&id].matches(current))
            else {
                continue;
            };
            if !same_window || !platform::is_topmost(platform::hwnd(id)) {
                saved.remove(&id);
            }
        }
        if saved.len() != self.saved.len() {
            journal::write(&self.path, &saved)?;
            self.saved = saved;
            self.releasing.retain(|id| self.saved.contains_key(id));
        }
        Ok(())
    }

    /// Recovery has no future window events to finish the work. Bound the wait across all apps.
    pub fn restore(&mut self) -> Result<()> {
        self.releasing.clear();
        self.release_except(&BTreeSet::new(), None);
        let deadline = Instant::now() + Duration::from_millis(250);
        while self.has_pending_releases() {
            self.remove_released()?;
            if !self.has_pending_releases() || Instant::now() >= deadline {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        if !self.saved.is_empty() {
            return Err(format!(
                "Couldn't release {} always-on-top windows",
                self.saved.len()
            )
            .into());
        }
        Ok(())
    }
}
