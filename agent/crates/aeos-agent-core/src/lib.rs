#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Change {
    SnapFlyout,
    SnapBar,
    SnapAssist,
    Animations,
    Shortcuts,
}

pub const CATALOG: [Change; 5] = [
    Change::SnapFlyout,
    Change::SnapBar,
    Change::SnapAssist,
    Change::Animations,
    Change::Shortcuts,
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

fn target(change: Change, current: &Value) -> Value {
    if change != Change::Shortcuts {
        return Value::Number(0);
    }
    let mut keys = match current {
        Value::Text(s) => s.clone(),
        _ => String::new(),
    };
    for key in "DQFHJKNER123456789".chars() {
        if !keys.to_ascii_uppercase().contains(key) {
            keys.push(key);
        }
    }
    Value::Text(keys)
}

pub fn apply(change: Change, current: Value, recorded: Option<&Entry>) -> Step {
    if let Some(entry) = recorded {
        if current == entry.applied {
            return Step::Done;
        }
        if current != entry.original {
            return Step::Conflict;
        }
    }
    let applied = target(change, &current);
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
        let Step::Apply(entry) = apply(Change::SnapAssist, Value::Absent, None) else {
            panic!()
        };
        assert_eq!(revert(Value::Absent, Some(&entry)), Step::Forget);
        assert_eq!(
            apply(Change::SnapAssist, Value::Number(0), Some(&entry)),
            Step::Done
        );
        assert_eq!(
            revert(Value::Number(0), Some(&entry)),
            Step::Restore(Value::Absent)
        );
        assert_eq!(revert(Value::Number(2), Some(&entry)), Step::Conflict);
        assert_eq!(
            apply(Change::SnapAssist, Value::Number(2), Some(&entry)),
            Step::Conflict
        );
    }

    #[test]
    fn preserve_existing_shortcuts_and_lock() {
        let original = Value::Text("Xd".into());
        let Step::Apply(entry) = apply(Change::Shortcuts, original.clone(), None) else {
            panic!()
        };
        let Value::Text(keys) = &entry.applied else {
            panic!()
        };
        assert!(keys.starts_with("Xd") && !keys.contains(['D', 'L']));
        assert_eq!(
            revert(entry.applied.clone(), Some(&entry)),
            Step::Restore(original)
        );
    }

    #[test]
    fn rejects_unknown_commands_and_changes() {
        assert!(serde_json::from_str::<Request>(r#"{"apply":"unknown"}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"open":"app"}"#).is_err());
    }
}
