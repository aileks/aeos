# Phase 9: Hardening

Status: finished. [Local checks](DEVELOPMENT.md#phase-9-local-checks) pass with both LF and CRLF line endings. The [hosted build](DEVELOPMENT.md#hosted-build), [installed checks](DEVELOPMENT.md#needs-testing), and [known issues](KNOWN_ISSUES.md) moved to the [beta week](DEVELOPMENT.md#releases).

## Goal

Verify recovery and everyday use, simplify upgrades, and make the shell easier to use. The [versioned beta](DEVELOPMENT.md#releases) follows this phase.

## Scope

- Start installed testing with [recovery](DEVELOPMENT.md#needs-testing). Coordinate tests that interrupt the desktop, undo settings, remove apps, or require a restart. Use a restorable system for installer tests.
- Carry forward the remaining phase 8 checks and earlier Windows checks. Record the Windows build, architecture, expected result, and observation. Document bugs for a separate round of fixes.
- Keep current settings on upgrades by default. Offer a clean installation.
- Give standalone buttons a visible outline. Keep the bar, navigation, and list rows compact. Check light and dark themes, keyboard focus, and disabled states.
- Shorten settings and installer labels. Add an explicit Run as admin action for launcher apps.
- Keep 150 ms motion. Avoid repeating the same reveal, sliding nested pages together, and scaling text on each press. Turning Motion off finishes a reveal immediately.
- Research notification delivery. Leave Windows banners on by default.
- Build both DEV installers in CI. No tags or releases.

## APIs Used

- Inno Setup reads the current choices through [ExecAndCaptureOutput](https://jrsoftware.org/inno-setup/documentation/topic_isxfunc_execandcaptureoutput.htm) and selects individual tasks with [WizardSelectTasks](https://jrsoftware.org/inno-setup/documentation/topic_isxfunc_wizardselecttasks.htm).
- GitHub Actions runs [the build workflow](../.github/workflows/build.yml) on Windows 2025 for pull requests, pushes to main, and manual runs. It uses Python 3.13, PySide6-Essentials 6.12.1, stable Rust MSVC, and Inno Setup 6.7.3. The existing installer script fetches waku, the font, and wallpapers and checks their hashes.

## Design Notes

### Installer Upgrades

Keep my settings is the default. It skips the modifier, font, and Windows options. Silent upgrades always take that path. Setup preserves the settings file unless it needs to remove the obsolete `keys.unavailable` field.

Setup retries failed Task Scheduler queries while it waits for the per-user task. It reads the exit code after a new run finishes and allows four minutes for the task and its status queries.

For Clean installation, [options.ps1](../installer/options.ps1) reads the installed agent's `status --json` before setup stops it. Only Windows changes marked both `recorded` and `applied` start checked. The modifier, font, and two sync switches come from the user's settings. If setup cannot read the choices, retry or choose Keep my settings.

The options page says “Your current options are checked. Uncheck an option to undo it where possible.” Going back and returning preserves edits. Hidden options do not count as unchecked.

[Per-user setup](../installer/user.ps1) replaces preference overrides with the selected modifier, font, and sync settings. This resets themes, shortcuts, tiling rules, and other preferences. Tasks, notes, timer data, and recovery records stay. Setup applies only newly selected Windows changes and asks before new removals. OneDrive uninstall has no reversible record.

For each option the user unchecks, setup asks the agent to restore the original before closing the shell. This lets waku reach every desktop for wallpaper restoration. Failed restores produce a warning and an entry in `%LOCALAPPDATA%\aeos\setup.log`. Other choices still run. Changes outside setup, including automatic sign-in, stay as they are.

### Buttons and Motion

Settings > Windows uses the available row width for the feature name. Longer names wrap. All accounts, the current state, and the action appear separately. Enable and Disable describe the effect on the named feature. Use Remove and Restore for removable apps. Keep `(requires relog)` on the classic menu and `(requires reboot)` on Recall.

[Segment](../modules/Aeos/Ui/Segment.qml) gives standalone actions a fill and border. Flat controls on the bar, in navigation, and in lists show interaction through color, selection, and focus. CPU and memory show tooltips without a click action.

[Reveal](../modules/Aeos/Ui/Reveal.qml) ignores repeat requests during a transition. Hiding the surface or disabling Motion finishes the reveal. Only the changing page moves. [AnimatedList](../modules/Aeos/Ui/AnimatedList.qml) returns displaced rows to full opacity even when a move interrupts their fade. The duration stays at 150 ms.

### Launcher

Run as admin and [Ctrl+Shift+Enter](KEYS.md#launcher) use `AppsService.launchAsAdmin` when waku offers the app's admin action. For additional Start Menu shortcuts, the shell passes the shortcut path to an elevated waku process. Windows handles consent. The Aeos agent never starts the app. Steam links, commands, calculations, and shell actions have no admin action.

### Notifications

The [waku 0.13.4 listener](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/notifications/win32/notifications_system.cpp) reads the current toast list after a 100 ms delay. The [notification feed](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/notifications/design.md) shares that listener. Its `toastAdded` signal excludes old notifications at startup. It cannot recover a toast removed before the list was read.

[Microsoft's listener documentation](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/notification-listener) warns that revoking permission can silently return an empty list. A count alone cannot prove delivery. In Beta 2 the agent checks listener access before suppressing banners for each eligible app. Aeos keeps its timer and agent alerts separate.

Compare numbered test notifications with the Windows history, the feed, and the Aeos popup. Try single messages, bursts, quick withdrawals, activation, dismissal, clearing, Do Not Disturb, permission loss and recovery, and shell restart. Check for missing, duplicate, and replayed messages. Repeat with banners suppressed only on a restorable test system. Delivery without banners remains unverified.

### Build Workflow

A successful run of [Windows build](../.github/workflows/build.yml) checks the shell and agent, compiles the x64 and ARM64 DEV installers, and uploads `aeos-x64.exe` and `aeos-arm64.exe` together as `aeos-dev`. Cross-compiling the ARM64 installer leaves hardware checks open. The workflow creates no tags or releases. After this phase, the workflow runs only for version tags and manual runs, and tags create draft releases ([Releases](DECISIONS.md#releases)).

## Done When

- Available Windows checks have results. Record unavailable hardware and deferred tests explicitly.
- [Known issues](KNOWN_ISSUES.md) include reproduction steps and evidence. Review fixes separately.
- Verify normal and clean upgrades, button states, and repeated transitions with motion on and off.
- `tools/dev.sh check` passes locally and in CI. Download the `aeos-dev` artifact and verify that it contains both installers.

## Decisions at Phase Start

- Test recovery first. Keep unrelated fixes separate from the review.
- Ship both architectures when releases start. Missing ARM64 hardware does not block this phase.
- Windows banners were the only option in phase 9. Verify optional replacement before publishing Beta 2.
