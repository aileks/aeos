# Phase 5: Debloat and Privacy

Status: planned. See [development](../DEVELOPMENT.md).

## Goal

Turn off Windows' AI features, ads, web and cloud features, and tracking. Every change is optional and starts unchecked.

## Scope

Four groups, toggled the same way as [Phase 4](phase-4.md#scope): one installer checkbox per group, and a toggle per change in Settings > Windows.

- **AI off:**
  - Remove the Copilot app and free the Copilot key.
  - Turn off and remove Recall and Click to Do.
  - Turn off the AI features in Notepad, Paint, Photos, and Snipping Tool.
  - Turn off Copilot in Edge.
- **Ads and suggestions off:** Start's recommendations, lock screen tips and Spotlight promotions, suggested content in Settings, the "finish setting up" prompts, and tips notifications.
- **Web and cloud off:**
  - Web results in Windows Search.
  - Widgets, the news feed, and Win+W.
  - OneDrive: one setting that either stops it starting or uninstalls it.
  - Edge's default-browser prompts, startup boost, and background running.
- **Privacy:**
  - The `AllowTelemetry` policy is set to 0 ([Policy CSP: System](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system)). Every edition accepts it. Home and Pro treat it as "Required". Enterprise and Education turn diagnostic data off.
  - Tailored experiences, the advertising ID, activity history, and feedback prompts off.
- **Misc:**
  - Fix the layout widget/indicator to be proper human-readable text.

Settings > Windows also keeps "revert all" and the buttons that open Windows Settings for startup apps, Windows Update, power, and default apps. Windows blocks setting default apps from code, so that one can only be a button.

## APIs Used

- Registry and policy values through `windows-registry`.
- Store apps such as Copilot are removed and reinstalled with the WinRT `PackageManager`.
- Optional features such as Recall use DISM. The `windows` crate doesn't cover it (see [Known Gaps](os-changes.md#the-agent)).

## Design Notes

- Apps are removed for the current user only. New accounts on the PC still get them.
- Reverting a removal reinstalls the app through the agent with `PackageManager` where possible. Its earlier settings and data don't come back.
- These are the first machine-wide changes. The agent makes a restore point before the first one in a session, and pauses if System Protection is off ([Rules for Every Change](os-changes.md#rules-for-every-change)).

## Done When

- Each group, and each change in it, turns on and off cleanly. A reboot doesn't undo it.
- Reverting restores the recorded values and reinstalls removed apps.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled: removals are for the current user only. Revert reinstalls through the agent. OneDrive is one setting with two choices. The toggle model matches Phase 4.
- Still to settle: the exact registry values, policies, and package names, checked on the current Windows 11 build.
