#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod keys;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Change {
    SnapFlyout,
    SnapBar,
    SnapAssist,
    Animations,
    /// Retired with the keyboard hook. It stays so older journals still parse and revert.
    Shortcuts,
}

/// The changes the agent applies. Retired changes can only be reverted.
pub const CATALOG: [Change; 4] = [
    Change::SnapFlyout,
    Change::SnapBar,
    Change::SnapAssist,
    Change::Animations,
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Number(u32),
    Text(String),
    Absent,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub original: Value,
    pub applied: Value,
}

pub type Journal = BTreeMap<Change, Entry>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Request {
    Status,
    Notifications,
    /// The key bindings and whether the hook handles them.
    Keys,
    /// Read the keys modifier from the settings again.
    ReloadKeys,
    Apply(Change),
    Revert(Change),
    RevertAll,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Apply(Entry),
    Restore(Value),
    Forget,
    Conflict,
    Done,
}

/// Every change in the catalog turns a Windows setting off, which is the value 0.
pub fn apply(current: Value, recorded: Option<&Entry>) -> Step {
    if let Some(entry) = recorded {
        if current == entry.applied {
            return Step::Done;
        }
        if current != entry.original {
            return Step::Conflict;
        }
    }
    let applied = Value::Number(0);
    if current == applied {
        return Step::Done;
    }
    Step::Apply(Entry {
        original: current,
        applied,
    })
}

pub fn revert(current: Value, recorded: Option<&Entry>) -> Step {
    match recorded {
        None => Step::Done,
        Some(entry) if current == entry.original => Step::Forget,
        Some(entry) if current == entry.applied => Step::Restore(entry.original.clone()),
        Some(_) => Step::Conflict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restore_missing_value_even_after_interrupted_write() {
        let Step::Apply(entry) = apply(Value::Absent, None) else {
            panic!()
        };
        assert_eq!(revert(Value::Absent, Some(&entry)), Step::Forget);
        assert_eq!(apply(Value::Number(0), Some(&entry)), Step::Done);
        assert_eq!(
            revert(Value::Number(0), Some(&entry)),
            Step::Restore(Value::Absent)
        );
        assert_eq!(revert(Value::Number(2), Some(&entry)), Step::Conflict);
        assert_eq!(apply(Value::Number(2), Some(&entry)), Step::Conflict);
    }

    #[test]
    fn revert_a_retired_shortcuts_entry() {
        let entry = Entry {
            original: Value::Text("X".into()),
            applied: Value::Text("XDQ".into()),
        };
        let journal: Journal =
            serde_json::from_str(r#"{"shortcuts":{"original":"X","applied":"XDQ"}}"#).unwrap();
        assert_eq!(journal[&Change::Shortcuts], entry);
        assert!(!CATALOG.contains(&Change::Shortcuts));
        assert_eq!(
            revert(entry.applied.clone(), Some(&entry)),
            Step::Restore(entry.original.clone())
        );
    }

    #[test]
    fn rejects_unknown_commands_and_changes() {
        assert!(serde_json::from_str::<Request>(r#"{"apply":"unknown"}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"open":"app"}"#).is_err());
    }
}
