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
    Wallpaper,
    /// Retired with the keyboard hook. It stays so older journals still parse and revert.
    Shortcuts,
}

/// Installer switches. A wallpaper needs an explicit choice from the shell.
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
    Wallpaper { desktop: [u8; 16], path: String },
    Absent,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub original: Value,
    pub applied: Value,
    /// Keep the prior wallpaper recoverable until waku finishes applying the replacement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<Value>,
}

pub type Journal = BTreeMap<Change, Entry>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Request {
    Status,
    Notifications,
    Keys,
    ReloadKeys,
    PrepareWallpaper(String),
    ConfirmWallpaper,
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

/// Installer switches turn a Windows setting off. Wallpaper is chosen separately.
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
        previous: None,
    })
}

pub fn prepare_wallpaper(current: Value, target: Value, recorded: Option<&Entry>) -> Step {
    if revert(current.clone(), recorded) == Step::Conflict {
        return Step::Conflict;
    }
    let original = recorded.map_or_else(|| current.clone(), |entry| entry.original.clone());
    Step::Apply(Entry {
        original,
        applied: target,
        previous: Some(current),
    })
}

pub fn revert(current: Value, recorded: Option<&Entry>) -> Step {
    match recorded {
        None => Step::Done,
        Some(entry) if current == entry.original => Step::Forget,
        Some(entry) if current == entry.applied || entry.previous.as_ref() == Some(&current) => {
            Step::Restore(entry.original.clone())
        }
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
            previous: None,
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
    fn wallpaper_recovery_survives_a_second_or_interrupted_change() {
        let image = |path: &str, desktop: u8| Value::Wallpaper {
            desktop: [desktop; 16],
            path: path.into(),
        };
        let original = image("first.jpg", 1);
        let second = image("second.jpg", 1);
        let third = image("third.jpg", 1);
        let other = image("outside.jpg", 1);
        let Step::Apply(first) = prepare_wallpaper(original.clone(), second.clone(), None) else {
            panic!()
        };
        let Step::Apply(next) = prepare_wallpaper(second.clone(), third.clone(), Some(&first))
        else {
            panic!()
        };
        assert_eq!(revert(image("third.jpg", 2), Some(&next)), Step::Conflict);
        assert_eq!(revert(second, Some(&next)), Step::Restore(original.clone()));
        assert_eq!(revert(third.clone(), Some(&next)), Step::Restore(original));
        assert_eq!(revert(other.clone(), Some(&next)), Step::Conflict);
        assert_eq!(prepare_wallpaper(other, third, Some(&next)), Step::Conflict);
    }

    #[test]
    fn rejects_unknown_commands_and_changes() {
        assert!(serde_json::from_str::<Request>(r#"{"apply":"unknown"}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"open":"app"}"#).is_err());
    }
}
