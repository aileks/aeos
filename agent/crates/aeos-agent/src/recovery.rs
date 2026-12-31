//! What a return to Windows still has to do. The normal-user side keeps this record, so it works without the
//! agent. The agent never trusts it for changes that need administrator rights.

use crate::{Result, journal, log};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Reason {
    /// The shortcut or `aeos-shell.exe recover`.
    Requested,
    /// Restarting a part of Aeos didn't help.
    RepeatedFailures,
    /// The agent had to return to Windows without the supervisor.
    SupervisorFailed,
    /// `aeos-shell.exe start` couldn't bring Aeos back.
    FailedStart,
}

/// In the order they run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Step {
    /// Explorer owns the desktop and has a taskbar. This comes first because waku takes several seconds to
    /// close without Explorer.
    Desktop,
    /// waku is gone, so it can't hide the taskbar again.
    Shell,
    /// Hidden windows are visible and pins are gone.
    Windows,
    /// The taskbar is visible, with the auto-hide setting and space it had before Aeos.
    Taskbar,
    Banners,
}

pub(crate) const STEPS: [Step; 5] = [
    Step::Desktop,
    Step::Shell,
    Step::Windows,
    Step::Taskbar,
    Step::Banners,
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    /// Sign-in time of the session that returned to Windows. Aeos stays off only for that session.
    session: i64,
    reason: Reason,
    remaining: BTreeSet<Step>,
    /// Whether the taskbar was on auto-hide before Aeos. Nothing if Aeos didn't change it.
    was_auto_hidden: Option<bool>,
}

pub(crate) struct Recovery {
    path: PathBuf,
    record: Option<Record>,
}

impl Recovery {
    fn path() -> Result<PathBuf> {
        Ok(PathBuf::from(std::env::var("LOCALAPPDATA")?).join(r"aeos\recovery.json"))
    }

    pub fn load() -> Result<Self> {
        Self::load_from(Self::path()?)
    }

    fn load_from(path: PathBuf) -> Result<Self> {
        let record = journal::read(&path)?;
        Ok(Self { path, record })
    }

    /// Call before anything stops.
    pub fn begin(session: i64, reason: Reason, was_auto_hidden: Option<bool>) -> Result<Self> {
        Ok(Self::begin_at(
            Self::path()?,
            session,
            reason,
            was_auto_hidden,
        ))
    }

    /// A damaged earlier record or a full disk can't block a return to Windows.
    fn begin_at(
        path: PathBuf,
        session: i64,
        reason: Reason,
        was_auto_hidden: Option<bool>,
    ) -> Self {
        let earlier = Self::load_from(path.clone())
            .ok()
            .and_then(|earlier| earlier.record)
            .filter(|earlier| earlier.remaining.contains(&Step::Taskbar))
            .and_then(|earlier| earlier.was_auto_hidden);
        let recovery = Self {
            path,
            record: Some(Record {
                session,
                reason,
                remaining: BTreeSet::from(STEPS),
                was_auto_hidden: was_auto_hidden.or(earlier),
            }),
        };
        recovery.save();
        recovery
    }

    fn save(&self) {
        let save = || -> Result<()> {
            if let Some(folder) = self.path.parent() {
                fs::create_dir_all(folder)?;
            }
            journal::write(&self.path, &self.record)
        };
        if let Err(error) = save() {
            log::basic(format!("Couldn't save the recovery record: {error}"));
        }
    }

    /// Whether Aeos stays off until the user starts it again or signs in again.
    pub fn is_active(&self, session: i64) -> bool {
        self.record
            .as_ref()
            .is_some_and(|record| record.session == session)
    }

    /// Steps left from this or an earlier session.
    pub fn remaining(&self) -> BTreeSet<Step> {
        self.record
            .as_ref()
            .map_or_else(BTreeSet::new, |record| record.remaining.clone())
    }

    pub fn reason(&self) -> Option<Reason> {
        self.record.as_ref().map(|record| record.reason)
    }

    pub fn was_auto_hidden(&self) -> Option<bool> {
        self.record
            .as_ref()
            .and_then(|record| record.was_auto_hidden)
    }

    /// Call only after checking the result in Windows.
    pub fn finish(&mut self, step: Step) {
        if let Some(record) = &mut self.record
            && record.remaining.remove(&step)
        {
            self.save();
        }
    }

    /// Aeos is running again.
    pub fn end(&mut self) {
        self.record = None;
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("aeos-{name}-{}", std::process::id()));
        folder.join("recovery.json")
    }

    #[test]
    fn unfinished_steps_survive_a_crash_and_the_next_sign_in() -> Result<()> {
        let path = temporary("recovery-steps");
        let mut recovery = Recovery::begin_at(path.clone(), 7, Reason::Requested, Some(false));
        recovery.finish(Step::Shell);
        recovery.finish(Step::Desktop);
        drop(recovery);

        let mut later = Recovery::load_from(path.clone())?;
        assert!(later.is_active(7));
        // Aeos starts again at the next sign-in, but the steps still have to finish.
        assert!(!later.is_active(8));
        assert_eq!(
            later.remaining(),
            BTreeSet::from([Step::Windows, Step::Taskbar, Step::Banners])
        );
        for step in STEPS {
            later.finish(step);
        }
        assert!(Recovery::load_from(path.clone())?.is_active(7));
        later.end();
        assert!(!Recovery::load_from(path.clone())?.is_active(7));
        fs::remove_dir_all(path.parent().unwrap())?;
        Ok(())
    }

    #[test]
    fn the_earlier_auto_hide_setting_is_kept_until_it_is_restored() -> Result<()> {
        let path = temporary("recovery-taskbar");
        let begin = |saved| Recovery::begin_at(path.clone(), 7, Reason::Requested, saved);
        begin(Some(false));
        // waku deletes its own record when it stops, even if Explorer didn't restore the taskbar.
        let mut again = begin(None);
        assert_eq!(again.was_auto_hidden(), Some(false));
        again.finish(Step::Taskbar);
        assert_eq!(begin(None).was_auto_hidden(), None);
        fs::remove_dir_all(path.parent().unwrap())?;
        Ok(())
    }

    #[test]
    fn a_damaged_record_does_not_block_a_new_recovery() -> Result<()> {
        let path = temporary("recovery-damaged");
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, "{\"session\":")?;
        assert!(Recovery::load_from(path.clone()).is_err());
        let recovery = Recovery::begin_at(path.clone(), 7, Reason::Requested, None);
        assert_eq!(recovery.remaining(), BTreeSet::from(STEPS));
        // A write that stopped halfway leaves the last complete record.
        fs::write(path.with_extension("tmp"), "{")?;
        assert_eq!(Recovery::load_from(path.clone())?.record, recovery.record);
        fs::remove_dir_all(path.parent().unwrap())?;
        Ok(())
    }
}
