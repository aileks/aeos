# Phase 5: Debloat and Privacy

Status: finished. Some changes still need testing on Windows. See [development](DEVELOPMENT.md).

## Goal

Turn off Windows' AI features, ads, web and cloud features, and tracking. Every change is optional and starts unchecked on a new install.

## Scope

Four groups. Each change is its own checkbox in the installer, under its group's checkbox, and its own control in Settings > Windows. Checking a group checks all its changes. A change that affects all accounts on the PC says so in both places.

Settings shows Not installed beside missing apps and features. Setup hides Edge changes when Edge is missing.

### AI

| Change | How | Affects |
| --- | --- | --- |
| Remove the Copilot app | `PackageManager` removes it for the current user. | Your account |
| Recall | `AllowRecallEnablement` = 0. Recall is turned off, its snapshots are deleted, and its files are removed after a restart. | All accounts |
| Click to Do | `DisableClickToDo` = 1, user scope. | Your account |
| AI in Paint | `DisableCocreator`, `DisableGenerativeFill` and `DisableImageCreator` = 1. | All accounts |
| AI in Notepad | Notepad's `DisableAIFeatures` policy. | All accounts |
| Copilot in Edge | `Microsoft365CopilotChatIconEnabled` = 0 hides Copilot in the toolbar, and `HubsSidebarEnabled` = 0 hides the sidebar. | All accounts |
| AI in Photos and Snipping Tool | No policy exists. Settings shows buttons that open each app's settings. | - |

The Copilot key keeps its [Phase 4 remap](phase-4.md#keyboard-remaps).

### Ads and Suggestions

Start recommendations, suggested content in Settings, the "finish setting up" reminders, Windows tips, and tips on the lock screen. Microsoft's policies for these work only on Enterprise and Education, so every edition uses the per-user values the Windows Settings toggles write. These are undocumented, so each is listed below with the build it was verified on. The lock-screen change turns off "fun facts, tips, tricks, and more" and leaves the Spotlight pictures alone. Ordinary notifications stay on.

| Change | Values under `HKCU\Software\Microsoft\Windows\CurrentVersion` |
| --- | --- |
| Start recommendations | `Explorer\Advanced\Start_IrisRecommendations` = 0 |
| Suggestions in Settings | `ContentDeliveryManager\SubscribedContent-338393Enabled`, `-353694Enabled` and `-353696Enabled` = 0 |
| "Finish setting up" reminders | `UserProfileEngagement\ScoobeSystemSettingEnabled` = 0 and `ContentDeliveryManager\SubscribedContent-310093Enabled` = 0 |
| Windows tips | `ContentDeliveryManager\SubscribedContent-338389Enabled` and `SoftLandingEnabled` = 0 |
| Tips on the lock screen | `ContentDeliveryManager\RotatingLockScreenOverlayEnabled` and `SubscribedContent-338387Enabled` = 0 |

Verified on: not yet.

### Web and Cloud

| Change | How | Affects |
| --- | --- | --- |
| Web results in Windows Search | `ConnectedSearchUseWeb` = 0 and the Explorer policy `DisableSearchBoxSuggestions` = 1. | All accounts |
| Widgets and the news feed | `AllowNewsAndInterests` = 0. If Win+W still opens Widgets, Aeos's key hook takes Win+W. | All accounts |
| Remove Widgets | `PackageManager` removes the Windows Web Experience Pack for the current user. | Your account |
| OneDrive | Two choices: stop it starting, through its entry in the `StartupApproved\Run` list that Settings > Apps > Startup changes, or uninstall it. Uninstall covers per-user installs only. | Your account |
| Edge prompts and background running | `DefaultBrowserSettingsCampaignEnabled`, `ShowRecommendationsEnabled`, `StartupBoostEnabled` and `BackgroundModeEnabled` = 0. | All accounts |

### Privacy

| Change | How | Affects |
| --- | --- | --- |
| Diagnostic data | `AllowTelemetry` = 0. This disables diagnostic data on Enterprise and Education. Other editions still send required data, so the setting reads Required diagnostic data only. | All accounts |
| Tailored experiences, advertising ID, feedback prompts | The per-user values the Windows Settings toggles write: `Privacy\TailoredExperiencesWithDiagnosticDataEnabled` = 0, `AdvertisingInfo\Enabled` = 0, and `HKCU\Software\Microsoft\Siuf\Rules\NumberOfSIUFInPeriod` = 0. | Your account |
| Activity history | `EnableActivityFeed`, `PublishUserActivities` and `UploadUserActivities` = 0. | All accounts |

Settings > Windows also keeps "revert all" and the buttons that open Windows Settings for startup apps, Windows Update, power, and default apps. Windows blocks setting default apps from code, so that one can only be a button.

## APIs Used

- Policy and per-user values through `windows-registry`. Policy sources:
  - [Policy CSP: WindowsAI](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) for Recall, Click to Do and Paint.
  - [Manage Notepad](https://learn.microsoft.com/en-us/windows/client-management/manage-notepad) for Notepad.
  - [Microsoft Edge policies](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-policies) for Edge, read from `HKLM\SOFTWARE\Policies\Microsoft\Edge`.
  - [Policy CSP: Search](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-search) and [Policy CSP: NewsAndInterests](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-newsandinterests).
  - [Policy CSP: System](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system#allowtelemetry) and [Policy CSP: Privacy](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy).
- Store apps are removed with the WinRT [`PackageManager`](https://learn.microsoft.com/en-us/uwp/api/windows.management.deployment.packagemanager) (`RemovePackageAsync`) and registered again with `RegisterPackageByFamilyNameAsync`. This is not winget.
- A System Restore point through [SRSetRestorePointW](https://learn.microsoft.com/en-us/windows/win32/api/srrestoreptapi/nf-srrestoreptapi-srsetrestorepointw) before the first change that affects all accounts.

## Design Notes

- **Editions.** Microsoft documents most of these policies for Pro, Enterprise, and Education. Aeos writes them on Home too. [Windows checks](DEVELOPMENT.md#needs-testing) still need to confirm which policies take effect on Home and Pro.
- **Confirmation before removals.** Removing Copilot, Recall or Widgets first shows one confirmation in Settings and in the installer, and `aeosctl apply` refuses them without `--confirm-removal`. The installer's confirmation also covers uninstalling OneDrive. It names what will be removed, and Cancel is the default. It warns that Recall's snapshots are deleted, that app settings may be lost, and that OneDrive sync and online-only files may stop working. Silent installs skip removals.
- **Upgrades.** [Clean installation](phase-9.md#installer-upgrades) asks only about newly selected removals. Leaving an existing removal checked skips it. Unchecking it requests restoration where possible. Setup reports failed restores in `%LOCALAPPDATA%\aeos\setup.log` and continues with the other choices. OneDrive uninstall has no recorded original.
- **Reverting a removal.** For Copilot and Widgets, the agent registers the package again if Windows still holds it. Otherwise Settings offers the app's Microsoft Store page. For Recall, revert deletes the policy. If Recall doesn't come back by itself, it can be turned on again in Windows Features. Aeos never downloads or runs installers itself. Earlier app settings and data don't come back.
- **OneDrive uninstall never runs elevated.** OneDrive's uninstaller lives in your own app data, which any program you run can replace, so the elevated agent must not run it. The installer's user setup, which runs without elevation, starts the uninstall entry Windows registers for this account's OneDrive. Settings sends you to Installed apps, Microsoft's own way to uninstall it. Aeos keeps no record, because only [Microsoft's download page](https://www.microsoft.com/microsoft-365/onedrive/download) can bring it back.
- **Photos and Snipping Tool** have no policy, so Settings has buttons that open each app.
- **External changes.** A Store update can bring a removed app back, and Windows can change a setting. Status then shows the change as not applied, and its record stays.
- **Restart.** Recall shows `(requires reboot)`. All accounts appears separately from the label in Settings.
- **Shared record for changes that affect all accounts.** These are recorded once, in `%ProgramFiles%\aeos\changes-machine.json`, so two accounts can't hold different originals. Changes for your account stay in `changes-<SID>.json`.
- **Restore point.** The agent makes one before the first change that affects all accounts, and pauses those changes if System Protection is off ([Rules for Every Change](os-changes.md#rules-for-every-change)).
- **One change at a time.** The agent's pipe handles each request on its own thread. Changes wait for one lock, so they run one after another. Status requests don't wait, so hotkey checks stay quick while a package is removed. A group reports each change as done, unavailable or failed. A partial failure keeps the records, so revert still works.

## Done When

- Check individual and group changes in setup, Settings, and `aeosctl`. Verify reversible changes after a reboot. Test OneDrive uninstall separately on a restorable system.
- Removals ask first. Cancel changes nothing.
- Reverting restores the recorded values, and registers or links to removed apps as described above.
- Unavailable changes say why.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled: every change is its own installer checkbox and Settings control. Removals are for the current user only. OneDrive is one setting with two choices. Recall uses its policy, not DISM. Ads use the values Windows Settings writes. Policies are written on Home too. Edge changes need Edge installed.
- Settled while building: Recall's presence comes from the `Win32_OptionalFeature` WMI class, Edge's from its program folder, and OneDrive's from its program folder. The Store pages are `9NHT9RB2F4HD` for Copilot and `9MSSGKG348SP` for the Windows Web Experience Pack.
- Still to settle: whether each per-user value works, whether the policies work on Home, whether Win+W still opens Widgets, and whether Edge shows "managed by your organization", all checked on the current Windows 11 build.
