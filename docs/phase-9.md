# Phase 9: Hardening

Status: in progress. [Development](DEVELOPMENT.md) tracks results, bugs, and outstanding Windows checks.

## Goal

Verify recovery and everyday use, simplify upgrades, and make the shell easier to use. The [versioned beta](DEVELOPMENT.md#releases) follows this phase.

## Scope

- Start installed testing with [recovery](DEVELOPMENT.md#needs-testing). Coordinate tests that interrupt the desktop, undo settings, remove apps, or require a restart. Use a restorable system for installer tests.
- Carry forward the remaining phase 8 checks and earlier Windows checks. Record the Windows build, architecture, expected result, and observation. Document bugs for a separate round of fixes.
- Keep current settings on upgrades by default. Offer a clean installation.
- Give standalone buttons a visible outline. Keep the bar, navigation, and list rows compact. Check light and dark themes, keyboard focus, and disabled states.
- Keep 150 ms motion. Avoid repeating the same reveal, sliding nested pages together, and scaling text on each press. Turning Motion off finishes a reveal immediately.
- Research notification delivery. Leave Windows banners on.
- Build both DEV installers in CI. No tags or releases.

## APIs Used

- Inno Setup reads the current choices through [ExecAndCaptureOutput](https://jrsoftware.org/inno-setup/documentation/topic_isxfunc_execandcaptureoutput.htm) and selects individual tasks with [WizardSelectTasks](https://jrsoftware.org/inno-setup/documentation/topic_isxfunc_wizardselecttasks.htm).
- GitHub Actions runs [the build workflow](../.github/workflows/build.yml) on Windows 2025 for pull requests, pushes to main, and manual runs. It uses Python 3.13, PySide6-Essentials 6.12.1, stable Rust MSVC, and Inno Setup 6.7.3. The existing installer script fetches waku, the font, and wallpapers and checks their hashes.

## Design Notes

### Installer Upgrades

Choosing Keep my settings skips the modifier, font, and Windows options. Silent upgrades always take that path. The installer still migrates the obsolete `keys.unavailable` field.

Clean installation reads the installed agent's `status --json` before stopping it. Only changes with both `recorded` and `applied` count as on. Read the modifier, font, and two sync switches from the user's settings. If the choices cannot be read, offer a retry or a normal upgrade. Revisiting the options page preserves edits.

Replace the preference overrides with the chosen modifier, font, and sync options. Keep tasks, notes, timer data, and the recovery records. Pass only newly selected Windows changes to setup. Confirm new removals. OneDrive uninstall has no reversible record.

For an option the user unchecks, ask the agent to restore the recorded original. Restore wallpaper while the old shell can still reach every desktop. Report failed restores and continue with the other choices. Changes outside the installer, including automatic sign-in, stay alone.

### Notifications

The [waku 0.13.4 listener](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/notifications/win32/notifications_system.cpp) reads the current toast list after a 100 ms delay. The [notification feed](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/notifications/design.md) shares that listener. Its `toastAdded` signal excludes old notifications at startup. It cannot recover a toast removed before the list was read.

[Microsoft's listener documentation](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/notification-listener) warns that revoking permission can silently return an empty list. A count alone cannot prove delivery. The agent reports `bannersDisabled: false`. Aeos keeps its timer and agent alerts separate.

Compare numbered test notifications with the Windows history, the feed, and the Aeos popup. Try single messages, bursts, quick withdrawals, activation, dismissal, clearing, Do Not Disturb, permission loss and recovery, and shell restart. Check for missing, duplicate, and replayed messages. Repeat with banners suppressed only on a restorable test system. Delivery without banners remains unverified.

## Done When

- Available Windows checks have results. Record unavailable hardware and deferred tests explicitly.
- [Known issues](DEVELOPMENT.md#known-issues) include reproduction steps and evidence. Review fixes separately.
- Verify normal and clean upgrades, button states, and repeated transitions with motion on and off.
- `tools/dev.sh check` passes. CI builds both installers and keeps them as workflow artifacts.

## Decisions at Phase Start

- Test recovery first. Keep unrelated fixes separate from the review.
- Ship both architectures when releases start. Missing ARM64 hardware does not block this phase.
- Keep Windows banners until delivery is verified. Keep publication outside phase 9.
