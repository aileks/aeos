use crate::{Result, catalog, identity, restore};
use aeos_agent_core::{Change, Journal, Step, revert};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::PathBuf,
};
use windows::{
    Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW},
    core::HSTRING,
};

pub struct State {
    path: PathBuf,
    pub entries: Journal,
}

impl State {
    pub fn load() -> Result<Self> {
        // Keep privileged recovery data beside the protected binaries, per Windows account.
        let path =
            std::env::current_exe()?.with_file_name(format!("changes-{}.json", identity::sid()?));
        let entries = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == ErrorKind::NotFound => Journal::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self { path, entries })
    }

    fn save(&self) -> Result<()> {
        let tmp = self.path.with_extension("tmp");
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec_pretty(&self.entries)?)?;
        file.sync_all()?;
        drop(file);
        unsafe {
            MoveFileExW(
                &HSTRING::from(tmp.as_os_str()),
                &HSTRING::from(self.path.as_os_str()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )?;
        }
        Ok(())
    }

    pub fn undo(&mut self, change: Change) -> Result<()> {
        if !self.entries.contains_key(&change) {
            return Ok(());
        }
        self.change(
            change,
            revert(catalog::read(change)?, self.entries.get(&change)),
        )
    }
    pub fn change(&mut self, change: Change, step: Step) -> Result<()> {
        match step {
            Step::Apply(entry) => {
                restore::before_change(change)?;
                self.entries.insert(change, entry);
                self.save()?;
                let entry = &self.entries[&change];
                if catalog::read(change)? != entry.original {
                    return Err("Setting changed during apply".into());
                }
                catalog::write(change, &entry.applied)?;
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
