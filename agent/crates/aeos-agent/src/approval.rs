//! Changes for all accounts need an administrator's approval, because any program the user runs can
//! reach the agent.

use aeos_agent_core::{Approval, Change};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

/// Setup approves before it installs the shell, so allow for a slow installation.
const LIFETIME: Duration = Duration::from_secs(30 * 60);

static GRANTED: Mutex<Vec<(Approval, Instant)>> = Mutex::new(vec![]);

pub fn grant(approvals: Vec<Approval>) {
    let now = Instant::now();
    let mut granted = GRANTED.lock().unwrap_or_else(|e| e.into_inner());
    granted.retain(|(approval, _)| !approvals.contains(approval));
    granted.extend(approvals.into_iter().map(|approval| (approval, now)));
}

/// Call after the change succeeds, so the next one needs a new approval.
pub fn use_up(approval: Approval) {
    let mut granted = GRANTED.lock().unwrap_or_else(|e| e.into_inner());
    granted.retain(|(other, _)| *other != approval);
}

/// The approvals a request still needs. `writes` tells whether a change would write anything.
pub fn missing(changes: Vec<Change>, writes: impl Fn(Change) -> bool) -> Vec<Approval> {
    changes
        .into_iter()
        // Automatic sign-in has its own Windows prompt.
        .filter(|change| change.affects_all_accounts() && *change != Change::AutomaticSignIn)
        .filter(|change| writes(*change))
        .map(Approval::Change)
        .filter(|approval| !is_granted(*approval))
        .collect()
}

pub fn is_granted(approval: Approval) -> bool {
    let granted = GRANTED.lock().unwrap_or_else(|e| e.into_inner());
    granted
        .iter()
        .any(|(other, since)| *other == approval && since.elapsed() < LIFETIME)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unapproved_writes_for_all_accounts_need_an_administrator() {
        let changes = || {
            vec![
                Change::PaintAi,
                Change::Recall,
                Change::ClickToDo,
                Change::Animations,
                Change::AutomaticSignIn,
            ]
        };
        let recall = Approval::Change(Change::Recall);
        let paint = Approval::Change(Change::PaintAi);
        assert_eq!(missing(changes(), |_| true), [paint, recall]);
        assert_eq!(missing(changes(), |c| c != Change::PaintAi), [recall]);
        grant(vec![recall]);
        assert_eq!(missing(changes(), |_| true), [paint]);
        assert!(!is_granted(Approval::SystemProtection));
        use_up(recall);
        assert_eq!(missing(changes(), |_| true), [paint, recall]);
    }
}
