#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod debloat;
pub mod drag;
pub mod keys;

use debloat::{Hive, package_family, registry_values};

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
    FocusFollowsMouse,
    MouseAcceleration,
    StickyKeysPrompt,
    FilterKeysPrompt,
    AeroShake,
    EdgeArrange,
    AltTabTabs,
    CapsEscape,
    CapsCtrl,
    CopilotKey,
    SuperDrag,
    QuickSettingsKey,
    NotificationsKey,
    PowerUserKey,
    ClassicMenu,
    SwitcherKey,
    OverviewKey,
    CopilotApp,
    Recall,
    ClickToDo,
    PaintAi,
    NotepadAi,
    EdgeCopilot,
    StartRecommendations,
    SettingsSuggestions,
    SetupReminders,
    WindowsTips,
    LockScreenTips,
    WebSearch,
    Widgets,
    WidgetsApp,
    #[serde(rename = "onedrive-startup")]
    OneDriveStartup,
    EdgePrompts,
    DiagnosticData,
    TailoredExperiences,
    AdvertisingId,
    FeedbackPrompts,
    ActivityHistory,
}

/// The optional groups. In the installer each is a checkbox over one checkbox per change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    Remaps,
    Pointer,
    WindowBehavior,
    Panels,
    Ai,
    Ads,
    WebAndCloud,
    Privacy,
}

/// Changes to what the agent's hook does. They change no Windows setting: the journal entry
/// itself turns them on, so the agent reads nothing else to know them.
pub const HOOK_CHANGES: [Change; 9] = [
    Change::CapsEscape,
    Change::CapsCtrl,
    Change::CopilotKey,
    Change::SuperDrag,
    Change::QuickSettingsKey,
    Change::NotificationsKey,
    Change::PowerUserKey,
    Change::SwitcherKey,
    Change::OverviewKey,
];

/// Which hook changes are on, one bit per entry of `HOOK_CHANGES`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Features(pub u32);

impl Features {
    fn bit(change: Change) -> u32 {
        HOOK_CHANGES
            .iter()
            .position(|&c| c == change)
            .map_or(0, |index| 1 << index)
    }

    pub fn contains(self, change: Change) -> bool {
        let bit = Self::bit(change);
        bit != 0 && self.0 & bit != 0
    }

    pub fn with(self, change: Change, on: bool) -> Self {
        let bit = Self::bit(change);
        Self(if on { self.0 | bit } else { self.0 & !bit })
    }
}

/// Switches that can be turned on and off. A wallpaper needs an explicit choice from the shell.
pub const CATALOG: &[Change] = &[
    Change::SnapFlyout,
    Change::SnapBar,
    Change::SnapAssist,
    Change::Animations,
    Change::CapsEscape,
    Change::CapsCtrl,
    Change::CopilotKey,
    Change::FocusFollowsMouse,
    Change::MouseAcceleration,
    Change::StickyKeysPrompt,
    Change::FilterKeysPrompt,
    Change::AeroShake,
    Change::EdgeArrange,
    Change::AltTabTabs,
    Change::SuperDrag,
    Change::QuickSettingsKey,
    Change::NotificationsKey,
    Change::PowerUserKey,
    Change::ClassicMenu,
    Change::SwitcherKey,
    Change::OverviewKey,
    Change::CopilotApp,
    Change::Recall,
    Change::ClickToDo,
    Change::PaintAi,
    Change::NotepadAi,
    Change::EdgeCopilot,
    Change::StartRecommendations,
    Change::SettingsSuggestions,
    Change::SetupReminders,
    Change::WindowsTips,
    Change::LockScreenTips,
    Change::WebSearch,
    Change::Widgets,
    Change::WidgetsApp,
    Change::OneDriveStartup,
    Change::EdgePrompts,
    Change::DiagnosticData,
    Change::TailoredExperiences,
    Change::AdvertisingId,
    Change::FeedbackPrompts,
    Change::ActivityHistory,
];

/// The hotkey flag in STICKYKEYS and FILTERKEYS (`SKF_HOTKEYACTIVE`, `FKF_HOTKEYACTIVE`).
const HOTKEY_ACTIVE: u32 = 0x4;

impl Change {
    /// The optional group, or None for a change every installation makes.
    pub fn group(self) -> Option<Group> {
        match self {
            Change::CapsEscape | Change::CapsCtrl | Change::CopilotKey => Some(Group::Remaps),
            Change::FocusFollowsMouse
            | Change::MouseAcceleration
            | Change::StickyKeysPrompt
            | Change::FilterKeysPrompt => Some(Group::Pointer),
            Change::AeroShake | Change::EdgeArrange | Change::AltTabTabs | Change::SuperDrag => {
                Some(Group::WindowBehavior)
            }
            Change::QuickSettingsKey
            | Change::NotificationsKey
            | Change::PowerUserKey
            | Change::ClassicMenu
            | Change::SwitcherKey
            | Change::OverviewKey => Some(Group::Panels),
            Change::CopilotApp
            | Change::Recall
            | Change::ClickToDo
            | Change::PaintAi
            | Change::NotepadAi
            | Change::EdgeCopilot => Some(Group::Ai),
            Change::StartRecommendations
            | Change::SettingsSuggestions
            | Change::SetupReminders
            | Change::WindowsTips
            | Change::LockScreenTips => Some(Group::Ads),
            Change::WebSearch
            | Change::Widgets
            | Change::WidgetsApp
            | Change::OneDriveStartup
            | Change::EdgePrompts => Some(Group::WebAndCloud),
            Change::DiagnosticData
            | Change::TailoredExperiences
            | Change::AdvertisingId
            | Change::FeedbackPrompts
            | Change::ActivityHistory => Some(Group::Privacy),
            Change::SnapFlyout
            | Change::SnapBar
            | Change::SnapAssist
            | Change::Animations
            | Change::Wallpaper
            | Change::Shortcuts => None,
        }
    }

    /// The value a switch writes, given the current one.
    pub fn target(self, current: &Value) -> Value {
        let values = registry_values(self);
        if !values.is_empty() {
            return Value::Dwords {
                dwords: values.iter().map(|value| Some(value.target)).collect(),
            };
        }
        if package_family(self).is_some() {
            return Value::Absent;
        }
        match self {
            Change::SnapFlyout | Change::SnapBar | Change::SnapAssist | Change::Animations => {
                Value::Number(0)
            }
            Change::FocusFollowsMouse | Change::AeroShake => Value::Number(1),
            Change::EdgeArrange => Value::Number(0),
            Change::AltTabTabs => Value::Number(3),
            Change::MouseAcceleration => Value::Numbers(vec![0, 0, 0]),
            Change::StickyKeysPrompt | Change::FilterKeysPrompt => match current {
                Value::Number(flags) => Value::Number(flags & !HOTKEY_ACTIVE),
                other => other.clone(),
            },
            Change::CapsEscape
            | Change::CapsCtrl
            | Change::CopilotKey
            | Change::SuperDrag
            | Change::QuickSettingsKey
            | Change::NotificationsKey
            | Change::PowerUserKey
            | Change::ClassicMenu
            | Change::SwitcherKey
            | Change::OverviewKey => Value::Number(1),
            Change::OneDriveStartup => debloat::startup_disabled(current),
            _ => current.clone(),
        }
    }

    /// Whether the change reaches every account on the PC, not just the current one.
    pub fn affects_all_accounts(self) -> bool {
        registry_values(self)
            .first()
            .is_some_and(|value| value.hive == Hive::LocalMachine)
    }

    /// Changes that remove something. They run only after the user confirms.
    pub fn needs_confirmation(self) -> bool {
        matches!(
            self,
            Change::CopilotApp | Change::WidgetsApp | Change::Recall
        )
    }

    /// Changes Windows applies only after a restart.
    pub fn needs_restart(self) -> bool {
        self == Change::Recall
    }

    /// A change that must be off while this one is on.
    pub fn excludes(self) -> Option<Change> {
        match self {
            Change::CapsEscape => Some(Change::CapsCtrl),
            Change::CapsCtrl => Some(Change::CapsEscape),
            _ => None,
        }
    }

    /// Whether turning on the whole group turns on this change. Of two exclusive choices,
    /// the group picks the first.
    pub fn in_group_default(self) -> bool {
        self != Change::CapsCtrl
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Number(u32),
    Text(String),
    Numbers(Vec<u32>),
    Wallpaper {
        desktop: [u8; 16],
        path: String,
    },
    /// Several DWORDs, in the order `debloat::registry_values` lists them. None is a missing value.
    Dwords {
        dwords: Vec<Option<u32>>,
    },
    Bytes {
        bytes: Vec<u8>,
    },
    Absent,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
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
    RestartKeys,
    PrepareWallpaper(String),
    ConfirmWallpaper,
    Apply(Change),
    /// Apply a change that removes something, after the user confirmed it.
    ConfirmedApply(Change),
    Revert(Change),
    ApplyGroup(Group),
    /// Apply a group including its removals, after the user confirmed them.
    ConfirmedApplyGroup(Group),
    RevertGroup(Group),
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

/// Plans turning a switch on. Wallpaper is chosen separately.
pub fn apply(change: Change, current: Value, recorded: Option<&Entry>) -> Step {
    if let Some(entry) = recorded {
        if current == entry.applied {
            return Step::Done;
        }
        if current != entry.original {
            return Step::Conflict;
        }
    }
    let applied = change.target(&current);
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
        let Step::Apply(entry) = apply(Change::SnapBar, Value::Absent, None) else {
            panic!()
        };
        assert_eq!(revert(Value::Absent, Some(&entry)), Step::Forget);
        assert_eq!(
            apply(Change::SnapBar, Value::Number(0), Some(&entry)),
            Step::Done
        );
        assert_eq!(
            revert(Value::Number(0), Some(&entry)),
            Step::Restore(Value::Absent)
        );
        assert_eq!(revert(Value::Number(2), Some(&entry)), Step::Conflict);
        assert_eq!(
            apply(Change::SnapBar, Value::Number(2), Some(&entry)),
            Step::Conflict
        );
    }

    #[test]
    fn prompt_changes_clear_only_the_hotkey_flag() {
        let Step::Apply(entry) = apply(Change::StickyKeysPrompt, Value::Number(0x1FE), None) else {
            panic!()
        };
        assert_eq!(entry.applied, Value::Number(0x1FA));
        assert_eq!(
            apply(Change::FilterKeysPrompt, Value::Number(0x2), None),
            Step::Done
        );
    }

    #[test]
    fn mouse_values_round_trip_through_the_journal() {
        let Step::Apply(entry) = apply(
            Change::MouseAcceleration,
            Value::Numbers(vec![6, 10, 1]),
            None,
        ) else {
            panic!()
        };
        let journal: Journal = [(Change::MouseAcceleration, entry)].into();
        let text = serde_json::to_string(&journal).unwrap();
        assert_eq!(serde_json::from_str::<Journal>(&text).unwrap(), journal);
        assert_eq!(
            journal[&Change::MouseAcceleration].applied,
            Value::Numbers(vec![0, 0, 0])
        );
    }

    #[test]
    fn caps_lock_choices_exclude_each_other() {
        assert_eq!(Change::CapsCtrl.excludes(), Some(Change::CapsEscape));
        assert_eq!(Change::CapsEscape.excludes(), Some(Change::CapsCtrl));
        assert!(Change::CapsEscape.in_group_default());
        assert!(!Change::CapsCtrl.in_group_default());
        assert!(HOOK_CHANGES.iter().all(|c| CATALOG.contains(c)));
    }

    #[test]
    fn features_hold_only_hook_changes() {
        let features = Features::default()
            .with(Change::CopilotKey, true)
            .with(Change::SnapBar, true);
        assert!(features.contains(Change::CopilotKey));
        assert!(!features.contains(Change::SnapBar));
        assert!(
            !features
                .with(Change::CopilotKey, false)
                .contains(Change::CopilotKey)
        );
    }

    #[test]
    fn optional_changes_belong_to_a_group() {
        assert_eq!(Change::AltTabTabs.group(), Some(Group::WindowBehavior));
        assert_eq!(Change::Animations.group(), None);
        assert!(serde_json::from_str::<Request>(r#"{"apply-group":"window-behavior"}"#).is_ok());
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
    fn policy_values_round_trip_and_restore_missing_ones() {
        let current = Value::Dwords {
            dwords: vec![None, Some(1), None],
        };
        let Step::Apply(entry) = apply(Change::PaintAi, current.clone(), None) else {
            panic!()
        };
        assert_eq!(
            entry.applied,
            Value::Dwords {
                dwords: vec![Some(1); 3]
            }
        );
        let journal: Journal = [(Change::PaintAi, entry)].into();
        let text = serde_json::to_string(&journal).unwrap();
        let read: Journal = serde_json::from_str(&text).unwrap();
        assert_eq!(read, journal);
        assert_eq!(
            revert(
                read[&Change::PaintAi].applied.clone(),
                read.get(&Change::PaintAi)
            ),
            Step::Restore(current)
        );
    }

    #[test]
    fn removals_and_machine_changes_are_marked() {
        assert!(Change::Recall.needs_confirmation() && Change::Recall.affects_all_accounts());
        assert!(
            Change::WidgetsApp.needs_confirmation() && !Change::WidgetsApp.affects_all_accounts()
        );
        assert!(!Change::AdvertisingId.affects_all_accounts());
        assert_eq!(Change::WidgetsApp.target(&Value::Number(1)), Value::Absent);
        assert!(
            serde_json::from_str::<Request>(r#"{"confirmed-apply-group":"web-and-cloud"}"#).is_ok()
        );
        assert!(
            CATALOG
                .iter()
                .all(|change| change.group().is_some() || !change.needs_confirmation())
        );
    }

    #[test]
    fn rejects_unknown_commands_and_changes() {
        assert!(serde_json::from_str::<Request>(r#"{"apply":"unknown"}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"open":"app"}"#).is_err());
    }
}
