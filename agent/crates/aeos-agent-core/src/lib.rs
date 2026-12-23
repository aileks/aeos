#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod bsp;
pub mod debloat;
pub mod drag;
pub mod geometry;
pub mod keys;
pub mod layout;
pub mod theme;
pub mod tiling;
pub mod workspaces;

use debloat::{Hive, package_family, registry_values};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Change {
    SnapFlyout,
    SnapBar,
    SnapAssist,
    Animations,
    Wallpaper,
    /// Retired with the keyboard hook. Kept so older journals still parse and revert.
    Shortcuts,
    FocusFollowsMouse,
    /// Focus follows mouse brings the focused window to the front.
    FocusRaise,
    /// Pointer rest time in milliseconds, set separately from the focus switch.
    FocusDelay,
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
    NotificationPopups,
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
    WindowsMode,
    AccentColor,
    Transparency,
    FocusBorder,
    SquareCorners,
    ThemedTitleBars,
    SkipLockScreen,
    /// Retired. Kept so installations that recorded it can revert it.
    SignInBackground,
    AutomaticSignIn,
    /// Older journals use `Wallpaper` for a single desktop.
    AllDesktopsWallpaper,
    LockScreen,
}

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
    ThemeSync,
    SignIn,
}

/// The journal alone determines which hook changes are enabled.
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

/// Which hook changes are on, one bit per `HOOK_CHANGES` entry.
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

/// Wallpaper needs an explicit choice, so it stays out of the switch list.
pub const CATALOG: &[Change] = &[
    Change::SnapFlyout,
    Change::SnapBar,
    Change::SnapAssist,
    Change::Animations,
    Change::CapsEscape,
    Change::CapsCtrl,
    Change::CopilotKey,
    Change::FocusFollowsMouse,
    Change::FocusRaise,
    Change::FocusDelay,
    Change::MouseAcceleration,
    Change::StickyKeysPrompt,
    Change::FilterKeysPrompt,
    Change::AeroShake,
    Change::EdgeArrange,
    Change::AltTabTabs,
    Change::SuperDrag,
    Change::QuickSettingsKey,
    Change::NotificationsKey,
    Change::NotificationPopups,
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
    Change::WindowsMode,
    Change::AccentColor,
    Change::Transparency,
    Change::FocusBorder,
    Change::SquareCorners,
    Change::ThemedTitleBars,
    Change::SkipLockScreen,
    Change::AutomaticSignIn,
];

/// Hotkey flag in STICKYKEYS and FILTERKEYS (`SKF_HOTKEYACTIVE`, `FKF_HOTKEYACTIVE`).
const HOTKEY_ACTIVE: u32 = 0x4;

impl Change {
    /// Optional group, or None for a change every installation makes.
    pub fn group(self) -> Option<Group> {
        match self {
            Change::CapsEscape | Change::CapsCtrl | Change::CopilotKey => Some(Group::Remaps),
            Change::FocusFollowsMouse
            | Change::FocusRaise
            | Change::FocusDelay
            | Change::MouseAcceleration
            | Change::StickyKeysPrompt
            | Change::FilterKeysPrompt => Some(Group::Pointer),
            Change::AeroShake | Change::EdgeArrange | Change::AltTabTabs | Change::SuperDrag => {
                Some(Group::WindowBehavior)
            }
            Change::QuickSettingsKey
            | Change::NotificationsKey
            | Change::NotificationPopups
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
            Change::WindowsMode
            | Change::AccentColor
            | Change::Transparency
            | Change::FocusBorder
            | Change::SquareCorners
            | Change::ThemedTitleBars => Some(Group::ThemeSync),
            Change::SkipLockScreen | Change::AutomaticSignIn => Some(Group::SignIn),
            Change::SnapFlyout
            | Change::SnapBar
            | Change::SnapAssist
            | Change::Animations
            | Change::Wallpaper
            | Change::AllDesktopsWallpaper
            | Change::LockScreen
            | Change::SignInBackground
            | Change::Shortcuts => None,
        }
    }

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
            Change::SnapFlyout
            | Change::SnapBar
            | Change::SnapAssist
            | Change::Animations
            | Change::EdgeArrange => Value::Number(0),
            Change::AltTabTabs => Value::Number(3),
            Change::MouseAcceleration => Value::Numbers(vec![0, 0, 0]),
            Change::StickyKeysPrompt | Change::FilterKeysPrompt => match current {
                Value::Number(flags) => Value::Number(flags & !HOTKEY_ACTIVE),
                other => other.clone(),
            },
            Change::FocusFollowsMouse
            | Change::FocusRaise
            | Change::AeroShake
            | Change::NotificationPopups
            | Change::CapsEscape
            | Change::CapsCtrl
            | Change::CopilotKey
            | Change::SuperDrag
            | Change::QuickSettingsKey
            | Change::NotificationsKey
            | Change::PowerUserKey
            | Change::ClassicMenu
            | Change::SwitcherKey
            | Change::OverviewKey
            | Change::SquareCorners => Value::Number(1),
            Change::OneDriveStartup => debloat::startup_disabled(current),
            _ => current.clone(),
        }
    }

    /// Changes whose target comes from the theme the shell sends (`theme::target`).
    pub fn themed(self) -> bool {
        matches!(
            self,
            Change::WindowsMode
                | Change::AccentColor
                | Change::FocusBorder
                | Change::ThemedTitleBars
        )
    }

    pub fn affects_all_accounts(self) -> bool {
        self == Change::AutomaticSignIn
            || registry_values(self)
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

    pub fn needs_restart(self) -> bool {
        self == Change::Recall
    }

    pub fn excludes(self) -> Option<Change> {
        match self {
            Change::CapsEscape => Some(Change::CapsCtrl),
            Change::CapsCtrl => Some(Change::CapsEscape),
            _ => None,
        }
    }

    /// Whether turning on the whole group turns on this change. Of two exclusive choices, the group
    /// picks the first. Focus follows mouse doesn't raise unless asked.
    pub fn in_group_default(self) -> bool {
        !matches!(
            self,
            Change::CapsCtrl | Change::AutomaticSignIn | Change::FocusRaise | Change::FocusDelay
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignIn {
    pub enabled: Option<String>,
    pub username: Option<String>,
    pub domain: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Banner {
    Original(Option<u32>),
    ChangedOutsideAeos,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Banners {
        banners: BTreeMap<String, Banner>,
    },
    Number(u32),
    Text(String),
    Numbers(Vec<u32>),
    SignIn {
        sign_in: SignIn,
    },
    Wallpaper {
        desktop: [u8; 16],
        path: String,
    },
    AllDesktops {
        all_desktops: String,
    },
    /// Lock screen picture, empty when not a local file, and Spotlight's value.
    LockScreen {
        lock_image: String,
        spotlight: Option<u32>,
    },
    /// Accent palette and the DWORDs in `theme::ACCENT_VALUES`. An empty palette is a missing
    /// value. Listed before `Dwords`, which would otherwise match it and drop the palette.
    Accent {
        palette: Vec<u8>,
        dwords: Vec<Option<u32>>,
    },
    /// Several DWORDs, in `debloat::registry_values` order. None is a missing value.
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
    /// Last applied value, kept for recovery until the pending write succeeds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<Value>,
}

pub type Journal = BTreeMap<Change, Entry>;

/// Something that affects all accounts, so an administrator has to approve it first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Approval {
    SystemProtection,
    #[serde(untagged)]
    Change(Change),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Request {
    /// Every Windows setting in the catalog and its current state.
    Config,
    SquareCorners,
    Notifications,
    NotificationListener {
        available: bool,
    },
    Keys,
    /// Read keys and tiling settings again.
    Reload,
    RestartKeys,
    DiagnoseKeys,
    StopKeyDiagnostics,
    /// Wait for the next shortcut and check it for an action, without running anything.
    RecordKey(String),
    CheckModifier(keys::Modifier),
    /// Monitors, workspaces, and their windows.
    Windows,
    /// Show workspace 1 to 9 on the monitor with this handle.
    Workspace {
        monitor: i64,
        number: u8,
    },
    SendWindow {
        window: i64,
        number: u8,
        monitor: Option<i64>,
    },
    /// Show the workspace that holds a window.
    ShowWindow(i64),
    CycleLayout(i64),
    RestoreWindows,
    ConfigureSignIn,
    /// Turn on System Protection for the Windows drive, once the user agreed.
    EnableSystemProtection,
    /// Allow changes for all accounts. Only an elevated program can ask for this.
    Approve(Vec<Approval>),
    PrepareWallpaper {
        path: String,
        lock_screen: bool,
    },
    ConfirmWallpaper,
    /// Milliseconds, up to `FOCUS_DELAY_MAX_MS`.
    FocusDelay(u32),
    Apply(Change),
    Theme(theme::Theme),
    ConfirmedApply(Change),
    Revert(Change),
    ApplyGroup(Group),
    /// Apply a group with the removals the user confirmed. Other removals are skipped.
    ConfirmedApplyGroup {
        group: Group,
        removals: Vec<Change>,
    },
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

/// Theme changes wait for the next theme request to supply a target.
pub fn apply(change: Change, current: Value, recorded: Option<&Entry>) -> Step {
    if change.themed() {
        let original = match recorded {
            Some(entry)
                if current == entry.applied || entry.previous.as_ref() == Some(&current) =>
            {
                return Step::Done;
            }
            Some(entry) if partly_written(&current, entry) => entry.original.clone(),
            // Changed in Windows since, so start over as if the setting had been turned off.
            _ => current.clone(),
        };
        return Step::Apply(Entry {
            original,
            applied: current.clone(),
            previous: Some(current),
        });
    }
    if let Some(entry) = recorded {
        if current == entry.applied {
            return Step::Done;
        }
        if partly_written(&current, entry) {
            // Finish the interrupted write. The journal checks the partial value before writing.
            return Step::Apply(Entry {
                original: entry.original.clone(),
                applied: entry.applied.clone(),
                previous: Some(current),
            });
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

pub const FOCUS_DELAY_MAX_MS: u32 = 5000;

/// Choosing the original value reverts the change. Otherwise the journal checks
/// `previous` before writing the new value.
pub fn set_value(current: Value, target: Value, recorded: Option<&Entry>) -> Step {
    if recorded.is_some_and(|entry| current != entry.applied && current != entry.original) {
        return Step::Conflict;
    }
    let original = recorded.map_or_else(|| current.clone(), |entry| entry.original.clone());
    if target == original {
        return revert(current, recorded);
    }
    if current == target {
        return Step::Done;
    }
    Step::Apply(Entry {
        previous: (current != original).then_some(current),
        original,
        applied: target,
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

/// Preserve theme values changed outside Aeos, but restore partial writes and the wallpaper.
pub fn revert_change(change: Change, current: Value, recorded: Option<&Entry>) -> Step {
    match revert(current, recorded) {
        Step::Conflict if change.themed() => Step::Forget,
        // Apply needs one picture on every desktop, so the original is right for all of them.
        Step::Conflict if change == Change::AllDesktopsWallpaper => {
            recorded.map_or(Step::Done, |entry| Step::Restore(entry.original.clone()))
        }
        step => step,
    }
}

pub fn revert(current: Value, recorded: Option<&Entry>) -> Step {
    match recorded {
        None => Step::Done,
        Some(entry) if current == entry.original => Step::Forget,
        Some(entry)
            if current == entry.applied
                || entry.previous.as_ref() == Some(&current)
                || partly_written(&current, entry) =>
        {
            Step::Restore(entry.original.clone())
        }
        Some(_) => Step::Conflict,
    }
}

/// Each value must match its original, applied, or previous entry.
fn partly_written(current: &Value, entry: &Entry) -> bool {
    let values = [
        Some(&entry.original),
        Some(&entry.applied),
        entry.previous.as_ref(),
    ];
    let dwords = match current {
        Value::Dwords { dwords } => dwords,
        Value::Accent { palette, dwords }
            if values
                .into_iter()
                .flatten()
                .any(|v| matches!(v, Value::Accent { palette: known, .. } if known == palette)) =>
        {
            dwords
        }
        _ => return false,
    };
    let known: Vec<&Vec<Option<u32>>> = values
        .into_iter()
        .flatten()
        .filter_map(|value| match value {
            Value::Dwords { dwords } | Value::Accent { dwords, .. } => Some(dwords),
            _ => None,
        })
        .collect();
    known.len() >= 2
        && known.iter().all(|values| values.len() == dwords.len())
        && dwords
            .iter()
            .enumerate()
            .all(|(index, dword)| known.iter().any(|values| values[index] == *dword))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_value_changes_again_and_reverts_to_the_original() {
        let n = Value::Number;
        let Step::Apply(first) = set_value(n(0), n(300), None) else {
            panic!()
        };
        assert_eq!((&first.original, first.previous.as_ref()), (&n(0), None));
        let Step::Apply(second) = set_value(n(300), n(500), Some(&first)) else {
            panic!()
        };
        assert_eq!(second.original, n(0));
        assert_eq!(second.previous, Some(n(300)));
        assert_eq!(set_value(n(500), n(500), Some(&second)), Step::Done);
        assert_eq!(set_value(n(500), n(0), Some(&second)), Step::Restore(n(0)));
        assert_eq!(set_value(n(900), n(200), Some(&second)), Step::Conflict);
        assert_eq!(set_value(n(0), n(0), None), Step::Done);
    }

    #[test]
    fn partial_accent_restores_only_known_colors() {
        let accent = |byte, value| Value::Accent {
            palette: vec![byte; 32],
            dwords: vec![Some(value), None],
        };
        let record = Entry {
            original: accent(1, 1),
            applied: accent(2, 2),
            previous: Some(accent(3, 3)),
        };
        let undo = |current| revert_change(Change::AccentColor, current, Some(&record));
        assert_eq!(undo(accent(2, 3)), Step::Restore(accent(1, 1)));
        assert_eq!(undo(accent(4, 3)), Step::Forget);
        assert_eq!(undo(accent(2, 4)), Step::Forget);
    }

    #[test]
    fn interrupted_writes_of_two_values_finish_or_revert() {
        let absent = Value::Dwords {
            dwords: vec![None, None],
        };
        let half = Value::Dwords {
            dwords: vec![Some(0), None],
        };
        let Step::Apply(entry) = apply(Change::WebSearch, absent.clone(), None) else {
            panic!()
        };
        assert_eq!(
            apply(Change::WebSearch, half.clone(), Some(&entry)),
            Step::Apply(Entry {
                previous: Some(half.clone()),
                ..entry.clone()
            })
        );
        assert_eq!(
            revert(half.clone(), Some(&entry)),
            Step::Restore(absent.clone())
        );
        let other = Value::Dwords {
            dwords: vec![Some(5), None],
        };
        assert_eq!(revert(other, Some(&entry)), Step::Conflict);

        let mode = Entry {
            original: absent.clone(),
            applied: Value::Dwords {
                dwords: vec![Some(0), Some(0)],
            },
            previous: None,
        };
        assert_eq!(
            revert_change(Change::WindowsMode, half, Some(&mode)),
            Step::Restore(absent)
        );
    }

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
    fn automatic_sign_in_is_never_a_group_default() {
        assert!(!Change::AutomaticSignIn.in_group_default());
        assert!(Change::AutomaticSignIn.affects_all_accounts());
        assert!(Change::SkipLockScreen.affects_all_accounts());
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
    fn revert_a_retired_sign_in_background_entry() {
        let journal: Journal =
            serde_json::from_str(r#"{"sign-in-background":{"original":1,"applied":0}}"#).unwrap();
        let entry = &journal[&Change::SignInBackground];
        assert!(!CATALOG.contains(&Change::SignInBackground));
        assert!(!Change::SignInBackground.affects_all_accounts());
        assert_eq!(
            revert(entry.applied.clone(), Some(entry)),
            Step::Restore(Value::Number(1))
        );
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
            serde_json::from_str::<Request>(
                r#"{"confirmed-apply-group":{"group":"web-and-cloud","removals":["onedrive-startup"]}}"#
            )
            .is_ok()
        );
        assert!(
            CATALOG
                .iter()
                .all(|change| change.group().is_some() || !change.needs_confirmation())
        );
    }

    #[test]
    fn choosing_a_theme_change_again_takes_over_after_windows_changed_it() {
        let mode = |apps, windows| Value::Dwords {
            dwords: vec![Some(apps), Some(windows)],
        };
        let recorded = Entry {
            original: mode(1, 1),
            applied: mode(0, 0),
            previous: None,
        };
        let theme = theme::Theme {
            light: false,
            accent: 0,
            border: 0,
            bar: 0,
            text: 0,
        };
        // An interrupted write keeps the original. Anything else is the user's new starting point.
        for (current, original) in [(mode(0, 1), mode(1, 1)), (mode(7, 7), mode(7, 7))] {
            let change = Change::WindowsMode;
            let sync = |entry| theme::sync(change, &theme, current.clone(), Some(entry));
            assert_eq!(sync(&recorded), Step::Conflict);
            let Step::Apply(entry) = apply(change, current.clone(), Some(&recorded)) else {
                panic!()
            };
            let Step::Apply(synced) = sync(&entry) else {
                panic!()
            };
            assert_eq!((synced.original, synced.applied), (original, mode(0, 0)));
        }
    }

    #[test]
    fn theme_changes_start_unchanged_and_forget_outside_changes() {
        let current = Value::Dwords {
            dwords: vec![Some(0), Some(0)],
        };
        let Step::Apply(entry) = apply(Change::WindowsMode, current.clone(), None) else {
            panic!()
        };
        assert_eq!(entry.applied, current);
        assert_eq!(
            apply(Change::WindowsMode, current, Some(&entry)),
            Step::Done
        );
        let outside = Value::Dwords {
            dwords: vec![Some(1), Some(0)],
        };
        assert_eq!(
            revert_change(Change::WindowsMode, outside.clone(), Some(&entry)),
            Step::Forget
        );
        assert_eq!(
            revert_change(Change::Transparency, outside, Some(&entry)),
            Step::Conflict
        );
        assert_eq!(Change::FocusBorder.group(), Some(Group::ThemeSync));
        assert!(
            serde_json::from_str::<Request>(
                r#"{"theme":{"light":true,"accent":1,"border":2,"bar":3,"text":4}}"#
            )
            .is_ok()
        );
    }

    #[test]
    fn restoring_the_wallpaper_replaces_one_set_outside_aeos() {
        let desktops = |path: &str| Value::AllDesktops {
            all_desktops: path.into(),
        };
        let entry = Entry {
            original: desktops("original"),
            applied: desktops("theme"),
            previous: None,
        };
        let change = Change::AllDesktopsWallpaper;
        for (shown, step) in [
            ("theme", Step::Restore(entry.original.clone())),
            ("mine", Step::Restore(entry.original.clone())),
            ("original", Step::Forget),
        ] {
            assert_eq!(revert_change(change, desktops(shown), Some(&entry)), step);
        }
        // Applying another one still leaves it alone.
        assert_eq!(
            prepare_wallpaper(desktops("mine"), desktops("theme"), Some(&entry)),
            Step::Conflict
        );
    }

    #[test]
    fn accent_values_keep_their_palette_through_the_journal() {
        let entry = Entry {
            original: Value::Accent {
                palette: vec![1; 32],
                dwords: vec![Some(2), None],
            },
            applied: Value::Dwords {
                dwords: vec![Some(2), None],
            },
            previous: None,
        };
        let text = serde_json::to_string(&entry).unwrap();
        assert_eq!(serde_json::from_str::<Entry>(&text).unwrap(), entry);
    }

    #[test]
    fn wallpaper_values_keep_their_shape_through_the_journal() {
        for value in [
            Value::Wallpaper {
                desktop: [1; 16],
                path: "a.png".into(),
            },
            Value::AllDesktops {
                all_desktops: "a.png".into(),
            },
            Value::LockScreen {
                lock_image: String::new(),
                spotlight: Some(1),
            },
        ] {
            let text = serde_json::to_string(&value).unwrap();
            assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), value);
        }
        assert!(
            serde_json::from_str::<Request>(
                r#"{"prepare-wallpaper":{"path":"C:/a.png","lock_screen":true}}"#
            )
            .is_ok()
        );
    }

    #[test]
    fn rejects_unknown_commands_and_changes() {
        assert!(serde_json::from_str::<Request>(r#"{"apply":"unknown"}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"open":"app"}"#).is_err());
    }
}
