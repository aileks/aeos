# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Release Blockers

### Failed Rollback Reports Success and Deletes the Backup

In the Windows PowerShell upgrade test, start a clean upgrade. After `Set-UpgradeState` writes `complete` to `state.tmp`, hold that file open with `FileShare.ReadWrite` until the rename fails.

In `installer/upgrade.ps1`, `Move-Item -Force` deleted the old `state.txt` containing `started` before the rename failed. With no marker, `Undo-Upgrade` returned success and deleted the package backup and pending choices. The new shell and agent were still running. The wizard tells the user it restored the previous version.

The user backup also stayed marked ready. After changing the modifier to Ctrl+Alt and upgrading again with "Keep my settings", `Update-Shell` restored the old Alt setting.

### Clean Upgrades Can Change Windows Before Startup Checks Pass

Start with wallpaper sync off. Choose a clean upgrade, a different theme, wallpaper sync, and lock screen sync. Stop the upgrade during the startup check.

`Update-Shell` in `installer/user.ps1` wrote both sync options and started the shell before `Wait-Healthy` finished. With those settings, `ThemeSync.qml` immediately sent `theme` and `prepare-wallpaper` with `--lock-screen`. Setup still marked the upgrade as `started`.

Rollback restores the files and settings, but it has no step to undo those picture changes. The old shell has sync off. The requests were reproduced with stand-ins. The resulting desktop and lock screen after rollback still need a VM check.

## Setup

### Rollback Loses Settings Saved During an Upgrade

Change a preference while setup copies the new shell, then make the new shell fail its startup check. In the upgrade test, the modifier was Ctrl+Alt immediately before rollback and Alt afterward. `Update-Shell` calls `Save-UserState` before `New-Shell` and `Stop-Shell`, while the previous shell can still save changes.

## Windows and Workspaces

### Restarting the Agent Can Leave a Restored Window Untiled

Minimize one of two tiles, stop the agent, restore the window, and restart the agent in the same session. `Manager::start` keeps the saved minimized flag. `track` skips windows it already knows. The Rust test reloaded the saved state and focused the second window. It was marked shown but had no rectangle. The first took the whole work area. The live restart still needs verification.

## Shell and Settings

### Aeos Can Keep Showing Pop-Ups After Windows Banners Return

Enable Aeos pop-ups for an app, then fail the agent's next sync. `notifications.rs` restores Windows banners on a sync error. `ToastWindow.qml` keeps the previous app list after an error or watch disconnect.

In the Qt test, Aeos displayed new messages from that app after each failure, even with the old queue empty. Check for duplicate banners on an installed desktop.

### A Successful Wallpaper Restore Hides a Lock Screen Failure

Enable both sync options and choose "Restore original". Fail the lock screen restore and let both wallpaper requests succeed. `WallpaperChoice.qml` excluded the lock screen error from `restoreFailed`. The page replaced the error with "Original wallpaper restored." Both options were off, so repeating the action would skip the lock screen.

## Performance

### Updating One Task Blocks the Shell on Long Lists

Populate the active list with tasks due on the same day. Toggle the last task nine times with `Agenda.active` bound. Median times in the Qt harness were 3.8 ms for 100 tasks, 34 ms for 1,000, and 241 ms for 5,000. `LocalStore.qml` reads, validates, and rewrites the entire list synchronously. The active list sorts again. These times exclude rendering.

### Large Shortcut Lists Delay Opening Apps and Commands

Add 50, 250, and 500 custom actions and switch to "Apps and Commands" in Keys. In two local Qt runs, switching categories took 21-25 ms, 111-120 ms, and 201-235 ms, respectively. The `Repeater` in `KeysSettings.qml` creates every matching row, including those outside the visible area.
