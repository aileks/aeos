use crate::{
    Result, catalog, identity, restore,
    wallpaper::{NotRestorable, WINDOWS_DEFAULT, is_same_path},
};
use aeos_agent_core::{Change, Journal, Step, Value, revert_change, theme};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use windows::{
    Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW},
    core::HSTRING,
};

/// Machine-wide changes share one journal so accounts cannot save different originals.
pub struct State {
    user_path: Option<PathBuf>,
    machine_path: Option<PathBuf>,
    pub entries: Journal,
}

pub(crate) fn user_path(name: &str, extension: &str) -> Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name(format!("{name}-{}.{extension}", identity::sid()?)))
}

pub(crate) fn read<T: serde::de::DeserializeOwned + Default>(path: &Path) -> Result<T> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.into()),
    }
}

/// Replaces a file in one step, so a crash leaves the old or new contents.
pub(crate) fn write(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let tmp = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&serde_json::to_vec_pretty(value)?)?;
    file.sync_all()?;
    drop(file);
    unsafe {
        MoveFileExW(
            &HSTRING::from(tmp.as_os_str()),
            &HSTRING::from(path.as_os_str()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )?;
    }
    Ok(())
}

impl State {
    fn paths() -> Result<(PathBuf, PathBuf)> {
        let user = user_path("changes", "json")?;
        let machine = user.with_file_name("changes-machine.json");
        Ok((user, machine))
    }

    pub fn load() -> Result<Self> {
        let (user, machine) = Self::paths()?;
        Self::load_from(user, machine)
    }

    pub(crate) fn load_from(user_path: PathBuf, machine_path: PathBuf) -> Result<Self> {
        let mut user = Self::user_from(user_path)?;
        let machine = Self::machine_from(machine_path)?;
        user.machine_path = machine.machine_path;
        user.entries.extend(machine.entries);
        Ok(user)
    }

    fn user_from(path: PathBuf) -> Result<Self> {
        let mut entries: Journal =
            read(&path).map_err(|e| format!("Current account Windows changes journal: {e}"))?;
        entries.retain(|change, _| !change.affects_all_accounts());
        Ok(Self {
            user_path: Some(path),
            machine_path: None,
            entries,
        })
    }

    /// Migrate older records only when we have actually read the current accent.
    pub fn recorded(&mut self, change: Change, current: &Value) -> Option<&aeos_agent_core::Entry> {
        let entry = self.entries.get_mut(&change)?;
        if let Value::Accent { dwords, .. } = current
            && let Some(automatic) = dwords.get(theme::AUTOMATIC)
        {
            theme::add_automatic_accent(entry, *automatic);
        }
        Some(entry)
    }

    fn machine_from(path: PathBuf) -> Result<Self> {
        let mut entries: Journal =
            read(&path).map_err(|e| format!("All accounts Windows changes journal: {e}"))?;
        entries.retain(|change, _| change.affects_all_accounts());
        Ok(Self {
            user_path: None,
            machine_path: Some(path),
            entries,
        })
    }

    pub fn user() -> Result<Self> {
        Self::user_from(Self::paths()?.0)
    }
    pub fn machine() -> Result<Self> {
        Self::machine_from(Self::paths()?.1)
    }
    pub fn for_change(change: Change) -> Result<Self> {
        if change.affects_all_accounts() {
            Self::machine()
        } else {
            Self::user()
        }
    }

    pub(crate) fn save(&self) -> Result<()> {
        let (machine, mut user): (Journal, Journal) = self
            .entries
            .iter()
            .map(|(c, e)| (*c, e.clone()))
            .partition(|(c, _)| c.affects_all_accounts());
        if let Some(path) = &self.user_path {
            // The watchdog may have restored banners during a slow Windows change.
            let _lock = crate::notifications::session();
            user.remove(&Change::NotificationPopups);
            if let Some(entry) = read::<Journal>(path)?.remove(&Change::NotificationPopups) {
                user.insert(Change::NotificationPopups, entry);
            }
            write(path, &user)?;
        }
        if let Some(path) = &self.machine_path
            && (!machine.is_empty() || path.exists())
        {
            write(path, &machine)?;
        }
        Ok(())
    }

    /// Called with the notification session locked. Never replace other changes with a stale copy.
    pub(crate) fn save_banners(&self) -> Result<()> {
        let path = self
            .user_path
            .as_ref()
            .ok_or("Missing notification journal")?;
        let mut entries: Journal = read(path)?;
        if let Some(entry) = self.entries.get(&Change::NotificationPopups) {
            entries.insert(Change::NotificationPopups, entry.clone());
        } else {
            entries.remove(&Change::NotificationPopups);
        }
        write(path, &entries)
    }

    /// Save the originals before waku changes the wallpaper and optional lock screen.
    /// Returns the wallpaper Windows shows now, and why the lock screen can't follow if it was asked to.
    pub fn prepare_wallpaper(
        &mut self,
        path: &str,
        lock_screen: bool,
    ) -> Result<(String, Option<String>)> {
        if self.entries.contains_key(&Change::Wallpaper) {
            return Err("Restore the original wallpaper in Settings > Wallpaper first".into());
        }
        let target = crate::wallpaper::local_image(path)?;
        let change = Change::AllDesktopsWallpaper;
        let recorded = self.entries.get(&change);
        let current = match (crate::wallpaper::shown(), recorded) {
            // With an original saved, it doesn't matter what shows now.
            (Err(_), Some(entry)) => entry.applied.clone(),
            (Err(error), None) if error.is::<NotRestorable>() => Value::AllDesktops {
                all_desktops: WINDOWS_DEFAULT.into(),
            },
            (shown, _) => shown?,
        };
        let entry = aeos_agent_core::prepare_wallpaper(
            current.clone(),
            Value::AllDesktops {
                all_desktops: target.clone(),
            },
            recorded,
        );
        self.entries.insert(change, entry);
        let lock_screen_error = if lock_screen && !self.entries.contains_key(&Change::LockScreen) {
            self.record_lock_screen(crate::lock_screen::current(), target.clone())
        } else {
            None
        };
        self.save()?;
        let Value::AllDesktops { all_desktops } = current else {
            unreachable!()
        };
        // Changing only this desktop would leave several with different images if waku then refuses to
        // set them all, and restoring them needs waku too.
        if !all_desktops.is_empty() && !crate::wallpaper::is_only_desktop()? {
            return Ok((all_desktops, lock_screen_error));
        }
        // waku can't set a desktop Windows hasn't listed, as on a new account, and its call for all of
        // them keeps a solid color. Show the image here first.
        match crate::wallpaper::set_user_wallpaper(&target) {
            Ok(()) => Ok((target, lock_screen_error)),
            Err(error) if all_desktops.is_empty() => Err(error),
            // The shell may still be able to set it.
            Err(_) => Ok((all_desktops, lock_screen_error)),
        }
    }

    /// Without a record of the original, the lock screen stays as it is and only the wallpaper
    /// changes. Returns why.
    fn record_lock_screen(&mut self, original: Result<Value>, target: String) -> Option<String> {
        let original = match original {
            Ok(original) => original,
            Err(error) => return Some(error.to_string()),
        };
        self.entries.insert(
            Change::LockScreen,
            aeos_agent_core::Entry {
                // Marks the record pending until the wallpaper is confirmed.
                previous: Some(original.clone()),
                original,
                applied: Value::LockScreen {
                    lock_image: target,
                    spotlight: None,
                },
            },
        );
        None
    }

    pub fn confirm_wallpaper(&mut self) -> Result<()> {
        let change = [Change::AllDesktopsWallpaper, Change::Wallpaper]
            .into_iter()
            .find(|change| {
                self.entries
                    .get(change)
                    .is_some_and(|entry| entry.previous.is_some())
            })
            .ok_or("No wallpaper change pending")?;
        if change == Change::Wallpaper {
            return self.record_wallpaper(change, catalog::read(change)?);
        }
        self.confirm_desktops(crate::wallpaper::shown())
    }

    fn confirm_desktops(&mut self, shown: Result<Value>) -> Result<()> {
        let change = Change::AllDesktopsWallpaper;
        let entry = self
            .entries
            .get(&change)
            .ok_or("No wallpaper change pending")?;
        let shown = match shown {
            Err(error)
                if error.is::<NotRestorable>()
                    && matches!(&entry.original, Value::AllDesktops { all_desktops } if all_desktops == WINDOWS_DEFAULT)
                    && entry.previous.as_ref() == Some(&entry.original) =>
            {
                // Windows still shows a background Aeos couldn't save, so nothing changed.
                let pending = self.entries.remove(&change).unwrap();
                if let Err(error) = self.save() {
                    self.entries.insert(change, pending);
                    return Err(error);
                }
                return Err(error);
            }
            result => result?,
        };
        let applied = &entry.applied;
        let shown = match (shown, applied) {
            (Value::AllDesktops { all_desktops }, Value::AllDesktops { all_desktops: path })
                if is_same_path(&all_desktops, path) =>
            {
                applied.clone()
            }
            (shown, _) => shown,
        };
        self.record_wallpaper(change, shown)?;
        crate::wallpaper::current_synced()
            .map_err(|_| "Windows did not change the wallpaper on every desktop")?;
        Ok(())
    }

    /// Settles the pending records now that Windows shows `current`.
    fn record_wallpaper(&mut self, change: Change, current: Value) -> Result<()> {
        let entry = self
            .entries
            .get_mut(&change)
            .ok_or("No wallpaper change pending")?;
        let applied = current == entry.applied;
        let outcome = if current == entry.original {
            self.entries.remove(&change);
            Ok(())
        } else if applied || entry.previous.as_ref() == Some(&current) {
            entry.applied = current;
            entry.previous = None;
            Ok(())
        } else {
            Err("Wallpaper changed outside Aeos, left untouched")
        };
        // Without the wallpaper, waku may or may not have set the lock screen. Keep its original.
        if applied && let Some(lock_screen) = self.entries.get_mut(&Change::LockScreen) {
            lock_screen.previous = None;
        }
        self.save()?;
        outcome?;
        if !applied {
            return Err("Windows did not apply the wallpaper".into());
        }
        Ok(())
    }

    pub fn enable_sign_in(&mut self, setup: crate::sign_in::Setup) -> Result<()> {
        let change = Change::AutomaticSignIn;
        if self.entries.contains_key(&change) {
            return Err("Disable automatic sign-in first".into());
        }
        restore::before_change(change)?;
        let entry = setup.prepare()?;
        self.entries.insert(change, entry);
        self.save()?;
        if let Err(error) = setup.enable(&self.entries[&change]) {
            self.undo(change)?;
            return Err(error);
        }
        Ok(())
    }

    /// Returns false if Aeos hasn't recorded the change, so there's nothing to restore.
    pub fn undo(&mut self, change: Change) -> Result<bool> {
        let is_recorded = self.entries.contains_key(&change);
        if is_recorded {
            self.restore(change)?;
        }
        Ok(is_recorded)
    }

    fn restore(&mut self, change: Change) -> Result<()> {
        if change == Change::NotificationPopups {
            return crate::notifications::disable(self);
        }
        if change == Change::AutomaticSignIn {
            crate::sign_in::restore(&self.entries[&change])?;
            return self.change(change, Step::Forget);
        }
        if change == Change::LockScreen {
            // Windows can't report the picture in a comparable form, so restore without comparing.
            let original = self.entries[&change].original.clone();
            return self.change(change, Step::Restore(original));
        }
        let current = match catalog::read(change) {
            // Desktops with different pictures can't be read as one value.
            Err(_) if change == Change::AllDesktopsWallpaper => {
                let original = self.entries[&change].original.clone();
                return self.change(change, Step::Restore(original));
            }
            current => current?,
        };
        if let Value::Wallpaper { desktop, .. } = &current
            && let Value::Wallpaper {
                desktop: original, ..
            } = &self.entries[&change].original
            && desktop != original
        {
            return Err("Return to the virtual desktop where you applied the wallpaper".into());
        }
        let recorded = self.recorded(change, &current);
        let step = revert_change(change, current, recorded);
        self.change(change, step)
    }
    pub fn change(&mut self, change: Change, step: Step) -> Result<()> {
        match step {
            Step::Apply(entry) => {
                restore::before_change(change)?;
                // Recorded before the write, so a crash during it still leaves a record.
                let replaced = self.entries.insert(change, entry);
                self.save()?;
                let entry = &self.entries[&change];
                // A theme switch starts from the previous theme's values, not the original.
                let expected = entry.previous.as_ref().unwrap_or(&entry.original);
                if catalog::read(change)? != *expected {
                    match replaced {
                        Some(old) => self.entries.insert(change, old),
                        None => self.entries.remove(&change),
                    };
                    self.save()?;
                    return Err("Setting changed during apply".into());
                }
                catalog::write(change, &entry.applied)?;
                if change.themed() || change == Change::FocusDelay {
                    // The previous value is only valid while a write is pending.
                    if let Some(entry) = self.entries.get_mut(&change) {
                        entry.previous = None;
                    }
                    self.save()?;
                }
                return Ok(());
            }
            Step::Restore(value) => catalog::write(change, &value)?,
            Step::Forget => (),
            Step::Conflict => return Err("Setting changed outside Aeos, left untouched".into()),
            Step::Done => return Ok(()),
        }
        self.entries.remove(&change);
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrying_accent_recovery_preserves_the_original_automatic_setting() {
        let change = Change::AccentColor;
        let accent = |dwords: Vec<Option<u32>>| Value::Accent {
            palette: vec![],
            dwords,
        };
        for count in [5, 6] {
            let entry = aeos_agent_core::Entry {
                original: accent(vec![Some(1); count]),
                applied: accent(vec![Some(0); count]),
                previous: None,
            };
            let mut state = State {
                user_path: None,
                machine_path: None,
                entries: Journal::from([(change, entry)]),
            };
            state.recorded(change, &Value::Absent);
            let current = accent(vec![Some(0); 6]);
            let recorded = state.recorded(change, &current);
            let mut expected = vec![Some(1); 6];
            if count == 5 {
                expected[theme::AUTOMATIC] = Some(0);
            }
            assert_eq!(
                revert_change(change, current, recorded),
                Step::Restore(accent(expected))
            );
        }
    }

    #[test]
    fn failed_first_wallpaper_confirmation_reports_the_background_error() {
        let change = Change::AllDesktopsWallpaper;
        let entry = aeos_agent_core::prepare_wallpaper(
            Value::AllDesktops {
                all_desktops: WINDOWS_DEFAULT.into(),
            },
            Value::AllDesktops {
                all_desktops: "new.png".into(),
            },
            None,
        );
        let mut state = State {
            user_path: None,
            machine_path: None,
            entries: Journal::from([(change, entry)]),
        };
        state.user_path = Some(
            std::env::temp_dir().join(format!("aeos-missing-{}/user.json", std::process::id())),
        );
        let failed = state.confirm_desktops(Err(NotRestorable("Slideshow").into()));
        assert!(!failed.unwrap_err().is::<NotRestorable>());
        assert!(state.entries.contains_key(&change));
        state.user_path = None;
        let result = state.confirm_desktops(Err(NotRestorable("Slideshow").into()));
        assert_eq!(result.unwrap_err().to_string(), "Slideshow");
        assert!(!state.entries.contains_key(&change));
        let image = |name: &str| Value::AllDesktops {
            all_desktops: name.into(),
        };
        let retry = aeos_agent_core::prepare_wallpaper(image("mine.png"), image("new.png"), None);
        state.entries.insert(change, retry);
        assert!(
            state
                .confirm_desktops(Err(NotRestorable("Slideshow").into()))
                .is_err()
        );
        assert_eq!(state.entries[&change].original, image("mine.png"));
        state.record_wallpaper(change, image("new.png")).unwrap();
        assert!(state.entries[&change].previous.is_none());
    }

    #[test]
    fn an_unconfirmed_wallpaper_keeps_the_original_lock_screen() -> Result<()> {
        let desktops = |path: &str| Value::AllDesktops {
            all_desktops: path.into(),
        };
        let lock_screen = |path: &str| Value::LockScreen {
            lock_image: path.into(),
            spotlight: None,
        };
        let pending = |original: Value, applied: Value| aeos_agent_core::Entry {
            previous: Some(original.clone()),
            original,
            applied,
        };
        for (shown, confirmed) in [("new", true), ("old", false), ("other", false)] {
            let mut state = State {
                user_path: None,
                machine_path: None,
                entries: Journal::from([
                    (
                        Change::AllDesktopsWallpaper,
                        pending(desktops("old"), desktops("new")),
                    ),
                    (
                        Change::LockScreen,
                        pending(lock_screen("mine"), lock_screen("new")),
                    ),
                ]),
            };
            let outcome = state.record_wallpaper(Change::AllDesktopsWallpaper, desktops(shown));
            assert_eq!(outcome.is_ok(), confirmed, "{shown}");
            let entry = &state.entries[&Change::LockScreen];
            assert_eq!(entry.original, lock_screen("mine"));
            assert_eq!(entry.previous.is_none(), confirmed, "{shown}");
        }
        Ok(())
    }

    #[test]
    fn an_unreadable_lock_screen_is_left_alone() {
        let mut state = State {
            user_path: None,
            machine_path: None,
            entries: Journal::new(),
        };
        let error = state.record_lock_screen(Err("not found".into()), "new".into());
        assert_eq!(error.as_deref(), Some("not found"));
        assert!(state.entries.is_empty());
        let original = Value::LockScreen {
            lock_image: "mine".into(),
            spotlight: None,
        };
        let error = state.record_lock_screen(Ok(original.clone()), "new".into());
        assert_eq!(error, None);
        assert_eq!(state.entries[&Change::LockScreen].original, original);
    }

    #[test]
    fn unreadable_journals_report_which_scope_failed() -> Result<()> {
        let folder = std::env::temp_dir().join(format!("aeos-journal-{}", std::process::id()));
        fs::create_dir(&folder)?;
        let user = folder.join("user.json");
        let machine = folder.join("machine.json");
        for (corrupt, scope) in [(&user, "Current account"), (&machine, "All accounts")] {
            fs::write(corrupt, b"{")?;
            let result = State::load_from(user.clone(), machine.clone());
            if corrupt == &user {
                State::machine_from(machine.clone())?.save()?;
            } else {
                State::user_from(user.clone())?.save()?;
                fs::remove_file(&user)?;
            }
            let contents = fs::read(corrupt)?;
            fs::remove_file(corrupt)?;
            assert_eq!(contents, b"{");
            assert!(result.is_err_and(|e| e.to_string().starts_with(scope)));
        }
        fs::remove_dir(folder)?;
        Ok(())
    }
}
