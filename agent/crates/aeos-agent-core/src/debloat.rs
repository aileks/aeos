use crate::{Change, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hive {
    CurrentUser,
    LocalMachine,
}

/// One DWORD a change writes. `target` turns the Windows feature off.
#[derive(Debug, PartialEq, Eq)]
pub struct RegistryValue {
    pub hive: Hive,
    pub key: &'static str,
    pub name: &'static str,
    pub target: u32,
}

pub(crate) const fn user(key: &'static str, name: &'static str, target: u32) -> RegistryValue {
    RegistryValue {
        hive: Hive::CurrentUser,
        key,
        name,
        target,
    }
}

const fn machine(key: &'static str, name: &'static str, target: u32) -> RegistryValue {
    RegistryValue {
        hive: Hive::LocalMachine,
        key,
        name,
        target,
    }
}

const WINDOWS_AI_USER: &str = r"Software\Policies\Microsoft\Windows\WindowsAI";
const WINDOWS_AI: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI";
const PAINT: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint";
const EDGE: &str = r"SOFTWARE\Policies\Microsoft\Edge";
const CONTENT: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const ACTIVITY: &str = r"SOFTWARE\Policies\Microsoft\Windows\System";

/// Per-user values follow undocumented Windows Settings toggles.
/// The Recall policy removes its files without a long DISM operation.
pub fn registry_values(change: Change) -> &'static [RegistryValue] {
    match change {
        Change::Recall => const { &[machine(WINDOWS_AI, "AllowRecallEnablement", 0)] },
        Change::ClickToDo => const { &[user(WINDOWS_AI_USER, "DisableClickToDo", 1)] },
        Change::PaintAi => {
            const {
                &[
                    machine(PAINT, "DisableCocreator", 1),
                    machine(PAINT, "DisableGenerativeFill", 1),
                    machine(PAINT, "DisableImageCreator", 1),
                ]
            }
        }
        Change::NotepadAi => {
            const {
                &[machine(
                    r"SOFTWARE\Policies\WindowsNotepad",
                    "DisableAIFeatures",
                    1,
                )]
            }
        }
        Change::EdgeCopilot => {
            const {
                &[
                    machine(EDGE, "Microsoft365CopilotChatIconEnabled", 0),
                    machine(EDGE, "HubsSidebarEnabled", 0),
                ]
            }
        }
        Change::StartRecommendations => const { &[user(ADVANCED, "Start_IrisRecommendations", 0)] },
        Change::SettingsSuggestions => {
            const {
                &[
                    user(CONTENT, "SubscribedContent-338393Enabled", 0),
                    user(CONTENT, "SubscribedContent-353694Enabled", 0),
                    user(CONTENT, "SubscribedContent-353696Enabled", 0),
                ]
            }
        }
        Change::SetupReminders => {
            const {
                &[
                    user(
                        r"Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement",
                        "ScoobeSystemSettingEnabled",
                        0,
                    ),
                    user(CONTENT, "SubscribedContent-310093Enabled", 0),
                ]
            }
        }
        Change::WindowsTips => {
            const {
                &[
                    user(CONTENT, "SubscribedContent-338389Enabled", 0),
                    user(CONTENT, "SoftLandingEnabled", 0),
                ]
            }
        }
        Change::LockScreenTips => {
            const {
                &[
                    user(CONTENT, "RotatingLockScreenOverlayEnabled", 0),
                    user(CONTENT, "SubscribedContent-338387Enabled", 0),
                ]
            }
        }
        Change::WebSearch => {
            const {
                &[
                    machine(
                        r"SOFTWARE\Policies\Microsoft\Windows\Windows Search",
                        "ConnectedSearchUseWeb",
                        0,
                    ),
                    machine(
                        r"SOFTWARE\Policies\Microsoft\Windows\Explorer",
                        "DisableSearchBoxSuggestions",
                        1,
                    ),
                ]
            }
        }
        Change::Widgets => {
            const {
                &[machine(
                    r"SOFTWARE\Policies\Microsoft\Dsh",
                    "AllowNewsAndInterests",
                    0,
                )]
            }
        }
        Change::EdgePrompts => {
            const {
                &[
                    machine(EDGE, "DefaultBrowserSettingsCampaignEnabled", 0),
                    machine(EDGE, "ShowRecommendationsEnabled", 0),
                    machine(EDGE, "StartupBoostEnabled", 0),
                    machine(EDGE, "BackgroundModeEnabled", 0),
                ]
            }
        }
        Change::DiagnosticData => {
            const {
                &[machine(
                    r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
                    "AllowTelemetry",
                    0,
                )]
            }
        }
        Change::TailoredExperiences => {
            const {
                &[user(
                    r"Software\Microsoft\Windows\CurrentVersion\Privacy",
                    "TailoredExperiencesWithDiagnosticDataEnabled",
                    0,
                )]
            }
        }
        Change::AdvertisingId => {
            const {
                &[user(
                    r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
                    "Enabled",
                    0,
                )]
            }
        }
        Change::FeedbackPrompts => {
            const {
                &[user(
                    r"Software\Microsoft\Siuf\Rules",
                    "NumberOfSIUFInPeriod",
                    0,
                )]
            }
        }
        Change::ActivityHistory => {
            const {
                &[
                    machine(ACTIVITY, "EnableActivityFeed", 0),
                    machine(ACTIVITY, "PublishUserActivities", 0),
                    machine(ACTIVITY, "UploadUserActivities", 0),
                ]
            }
        }
        Change::Transparency => {
            const { &[user(crate::theme::PERSONALIZE, "EnableTransparency", 0)] }
        }
        Change::SkipLockScreen => {
            const {
                &[machine(
                    r"SOFTWARE\Policies\Microsoft\Windows\Personalization",
                    "NoLockScreen",
                    1,
                )]
            }
        }
        _ => &[],
    }
}

pub fn package_family(change: Change) -> Option<&'static str> {
    match change {
        Change::CopilotApp => Some("Microsoft.Copilot_8wekyb3d8bbwe"),
        Change::WidgetsApp => Some("MicrosoftWindows.Client.WebExperience_cw5n1h2txyewy"),
        _ => None,
    }
}

/// OneDrive's entry under `StartupApproved\Run`, the list Settings > Apps > Startup changes.
pub const ONEDRIVE_STARTUP_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
pub const ONEDRIVE_STARTUP_NAME: &str = "OneDrive";
/// Entry's first byte: 2 starts the app, 3 doesn't. The rest is the change time.
const STARTUP_DISABLED: u8 = 3;

pub fn startup_disabled(current: &Value) -> Value {
    let mut bytes = match current {
        Value::Bytes { bytes } if !bytes.is_empty() => bytes.clone(),
        _ => vec![0; 12],
    };
    bytes[0] = STARTUP_DISABLED;
    Value::Bytes { bytes }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Found {
    pub edge: bool,
    /// None if Windows didn't say.
    pub recall: Option<bool>,
    pub onedrive: bool,
}

/// Why a change can't be turned on here, or None. A recorded change can always revert.
pub fn unavailable(
    change: Change,
    found: Found,
    current: &Value,
    recorded: bool,
) -> Option<&'static str> {
    if recorded {
        return None;
    }
    let missing = match change {
        Change::EdgeCopilot | Change::EdgePrompts => !found.edge,
        Change::Recall => match found.recall {
            Some(is_installed) => !is_installed,
            None => return Some("Could not check. Try again."),
        },
        Change::OneDriveStartup => !found.onedrive,
        Change::CopilotApp | Change::WidgetsApp => *current == Value::Absent,
        _ => false,
    };
    missing.then_some("Not installed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_apps_make_their_changes_unavailable_until_recorded() {
        let none = Found::default();
        assert_eq!(
            unavailable(Change::EdgePrompts, none, &Value::Absent, false),
            Some("Not installed")
        );
        assert!(unavailable(Change::EdgePrompts, none, &Value::Absent, true).is_none());
        for (recall, reason) in [
            (Some(true), None),
            (Some(false), Some("Not installed")),
            (None, Some("Could not check. Try again.")),
        ] {
            let found = Found { recall, ..none };
            assert_eq!(
                unavailable(Change::Recall, found, &Value::Absent, false),
                reason
            );
        }
        assert!(unavailable(Change::WidgetsApp, none, &Value::Number(1), false).is_none());
        assert!(unavailable(Change::CopilotApp, none, &Value::Absent, false).is_some());
        assert!(unavailable(Change::AdvertisingId, none, &Value::Absent, false).is_none());
    }

    #[test]
    fn onedrive_startup_keeps_the_change_time() {
        let enabled = Value::Bytes {
            bytes: vec![2, 0, 0, 0, 9, 9, 9, 9, 9, 9, 9, 9],
        };
        assert_eq!(
            startup_disabled(&enabled),
            Value::Bytes {
                bytes: vec![3, 0, 0, 0, 9, 9, 9, 9, 9, 9, 9, 9]
            }
        );
        assert_eq!(
            startup_disabled(&Value::Absent),
            Value::Bytes {
                bytes: vec![3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
            }
        );
    }
}
