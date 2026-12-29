# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Multiple Monitors

### Floating Windows Can Stay on the Primary Monitor

Choose Float, open windows on a second monitor, and disconnect it. Reconnect it without moving the windows yourself. The windows can stay on the primary monitor. Repeating the same steps with Main + Stack brought the tiles back.

In a simulation, both layouts assigned the windows to the returning monitor. When the first move was dropped, Main + Stack placed the tiles again after the displays settled. Float made no second attempt. Individual floating windows in tiled layouts use the same code. The cause on physical displays is still unconfirmed.

### The Top Bar Can Appear Twice

With a bar on each monitor, disconnect the second monitor. Two bars can briefly appear on the primary monitor.

Qt can move the departing monitor's windows to the primary. waku 0.13.4 waits 1.5 seconds after the last display change before rebuilding the panels. That delay could explain the overlap. It hasn't been reproduced locally on two displays.

## Setup and Uninstall

### Failed Setup Can Lose Saved Preferences

Start a fresh install with preferences saved from an earlier uninstall. If waku starts but the "Aeos shell" task fails to start, rollback can leave the new settings in place and lose the saved Windows choices.

An isolated test with temporary files and a simulated task reproduced both losses. `user.ps1` deletes the backup and saved choices before `setup.ps1` checks the supervisor.

### Setup Can Overwrite Existing Tasks

If an unrelated scheduled task is named "Aeos shell" or "Aeos desktop", setup can replace it. A test with simulated tasks confirmed that setup overwrote both and uninstall removed them. Neither operation checks who owns these tasks.

### Failed Setup Can Leave Tasks Behind

If registration fails partway through a fresh install, rollback can leave tasks behind. Setup writes `owner.txt` only after registering all three tasks. Without that file, rollback exits before removing them.

## Recovery

### Recovery Can Try to Show the Wrong Window

If an app closes while its window is hidden, Windows can reuse its handle for another window. In a simulation with a different process and a hidden replacement window, the first identity check skipped the replacement. The retry tried to show it twice and kept the stale record.

`wm/hidden.rs` puts closed windows and restored windows on the same list. The retry uses the handle without checking the window's identity again.

### Recovery Can Wait Indefinitely

If the supervisor accepts a recovery request and then freezes with the connection open, pressing Win+Ctrl+Alt+Backspace again has no effect. In `supervisor.rs`, the 15-second timeout covers acceptance only. The shortcut ignores new requests until the first one finishes.

### Recovery Can Report Success Before It Starts

If Aeos can't read the sign-in time or initialize the recovery record, it can say "You're back in Windows" without restoring anything. The error leaves the list of unfinished steps empty. For manual recovery, the dialog checks only that list and offers no "Retry" button.

### A Frozen Agent Can Block Recovery

In a VM, we froze the agent and ran `aeos-shell.exe recover`. After 41 seconds, Aeos warned that some windows might still be hidden and Windows notification banners might still be off. "Retry" succeeded after the test resumed the agent. Manual recovery stops automatic restarts before asking the agent to restore windows and banners.

### Recovery Repeats Work

During a full recovery, the supervisor sends `Suspend` once for windows and again for banners. Each request restores both. If the window manager has already stopped, `wm::stop` and `wm::release` can also read and restore the same windows twice per request.

### The Supervisor Can Miss an Agent Error

If the agent rejects `Supervise`, it replies with `ok: false`. The supervisor treats any readable reply as success. The agent can then miss a supervisor crash. The readiness check accepts a failed window query for the same reason.

## Notifications

### Aeos Can Miss a Settings Change

Change notification access while Aeos is checking a new message. If the setting changes after Aeos reads it but before it resumes watching the registry, Aeos can miss the change until another event. The registry test in `notifications.rs` confirms that a new watch misses changes made during the gap.

### Aeos Can Read Notification History Twice

When a message arrives, waku schedules a history refresh. Once notification access is set up, `ToastWindow.qml` also requests a refresh when the agent checks the message. The second read may still be needed if Explorer stops or notification access returns.

## Command Line

### Shortcut Diagnostics Omit `shellStarted`

Compare `aeosctl keys diagnose --json` and `aeosctl keys stop-diagnostics --json` on 1.0.0 and Nightly `a44e05c`. Both commands returned a Boolean `shellStarted` in 1.0.0. The Nightly removed it along with the old startup check, which can break scripts that read it.

## Release Checks

### A Release Can Pass Without a Merge

In a test repository, give a single-parent commit on `main` the expected release subject, version, changelog entry, and tag. `Assert-ReleaseTag` in `tools/release.ps1` checks all four and the first-parent history, but never checks that the commit is a merge.

## When Explorer Stops

### Aeos Pauses for About Seven Seconds

In a Windows 11 Home VM, build 26300, run `taskkill /f /im explorer.exe`. Workspaces pause, and the shell can freeze for about two seconds at a time. Aeos starts Explorer after three seconds, and workspaces resume a second later. Then the bar disappears for about two seconds.

Hiding and showing windows needs Explorer. waku 0.13.4 also looks for the Windows taskbar every second on its UI thread, and each check waits while Explorer is gone. It reserves the bar's space only when it starts, so Aeos restarts it once Explorer is back.
