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

### An Empty Installer Passes Release Checks

In a test package set with matching build records, empty the ARM64 update installer and run `Get-UpdateManifest`. It produced a manifest with a zero-byte package. In `tools/release.ps1`, `$installers.Length` counts files, so the check never sees the empty file.

`aeos-update` validates every package in `manifest.rs`. One empty installer makes it reject the entire release on both architectures.

## Setup

### Rollback Loses Settings Saved During an Upgrade

Change a preference while setup copies the new shell, then make the new shell fail its startup check. In the upgrade test, the modifier was Ctrl+Alt immediately before rollback and Alt afterward. `Update-Shell` calls `Save-UserState` before `New-Shell` and `Stop-Shell`, while the previous shell can still save changes.

## Updates

### Missing Release Files Hide a Downloaded Update

Download a valid update. On the next check, return HTTP 404 for the release list, the advertised manifest, or its signature. Each case produced a successful check with no update. `status` also showed none, though `prepare` could still verify the local download.

`source.rs` treats a missing list as empty. `Updater::find` skips missing files, records a fresh check, and removes the saved offer. The next automatic check can be a month away.

### A Temporary File Lock Invalidates a Download

Open the downloaded `update.json.sig` with exclusive access and run `status`. In `updater.rs`, `verified` treats the read error as a failed verification. Cleanup deleted `update.json` before failing on the locked signature. After releasing the lock, the installer and signature remained, but the updater could no longer prepare the installation.

### A Changed Installer Leaves the Wrong Action Available

Change a test installer after Settings shows "Install", then confirm installation. The updater correctly refuses the file. Its `Altered` error omits `refreshDownload` in `aeos-update/src/main.rs`. The shell still offers "Install" and retries the same file. Refreshing status makes "Download" available again.

### Skipping a Nightly Can Also Skip a Stable Release

Choose "Skip this version" on a Nightly. Switch to Stable and offer a release with the same commit. The updater recognizes the promotion, but `Updates.qml` compares only the commit in `isSkipped`. In the Qt test, automatic installation never prompted for the stable version.

### Disabling Automatic Updates Leaves the Install Prompt Open

While an automatic install prompt is open, change "Automatic Updates" to "Disabled" on the same channel. Return the same downloaded build from the status refresh. `Updates.qml` kept the prompt open. Setup still requires confirmation.

### A Sign-In Reminder Can Reappear Immediately

Return `signedIn: null` from update status and choose "At next sign-in". In `updates.js`, `remind` wrote zero to both reminder fields. The next call to `advance` reopened the same prompt.

## Windows and Workspaces

### Resizing Can Leave a Column With No Width

Use Columns with four tiles, a work area 1,000 pixels wide, and an 8-pixel gap. Press Mod+Equals 19 times on each of the first three tiles in order. The Rust test produced widths of 9, 91, 900, and 0 pixels. `grow_column` shrinks the other columns proportionally. `platform::place` ignores the last rectangle, so the window can overlap other tiles.

### Restoring a Minimized Window Breaks Alternating BSP Splits

On a landscape display, tile two windows in BSP. Minimize the second, focus the first, open a third, and restore the second. The test produced three side-by-side tiles. The first and third should be stacked. `Tree::insert` chooses the split direction without the minimized sibling, then saves it in the full tree.

### Resizing in Monocle Changes Another Layout

Use two tiles and the default 50% split. Focus the first tile in Monocle, press Mod+Equals six times, and switch to Main + Stack. The main tile took 80% of the available width. `Workspaces::resize` changes the main split in both Monocle and Float, where no split is visible.

### Restarting the Agent Can Leave a Restored Window Untiled

Minimize one of two tiles, stop the agent, restore the window, and restart the agent in the same session. `Manager::start` keeps the saved minimized flag. `track` skips windows it already knows. The Rust test reloaded the saved state and focused the second window. It was marked shown but had no rectangle. The first took the whole work area. The live restart still needs verification.

### Settings Accepts Title Rules the Agent Skips

Save a window rule with the title pattern `\q` or `\d{1000}`. Both passed `titlePatternError` in Qt. Rust rejected the first escape and the second pattern exceeded the compiled size limit. `Tiling::read` skips the rule. The reverse also happens with `(?i)hello`, which Rust accepts and Settings rejects.

## Shell and Settings

### Aeos Can Keep Showing Pop-Ups After Windows Banners Return

Enable Aeos pop-ups for an app, then fail the agent's next sync. `notifications.rs` restores Windows banners on a sync error. `ToastWindow.qml` keeps the previous app list after an error or watch disconnect.

In the Qt test, Aeos displayed new messages from that app after each failure, even with the old queue empty. Check for duplicate banners on an installed desktop.

### A Successful Wallpaper Restore Hides a Lock Screen Failure

Enable both sync options and choose "Restore original". Fail the lock screen restore and let both wallpaper requests succeed. `WallpaperChoice.qml` excluded the lock screen error from `restoreFailed`. The page replaced the error with "Original wallpaper restored." Both options were off, so repeating the action would skip the lock screen.

### A Pending Shortcut Can Conflict With a New Modifier

Set the modifier to Alt. Record Win+D for "Close window". Before choosing "Replace", switch the modifier to Win. `KeysSettings.qml` kept the earlier confirmation and saved Win+D. The agent rejected it because Win+D now opens the launcher. It falls back to default shortcuts.

### Timer Settings Misread Thousands Separators

With a German locale, enter `1.000` in "Focus duration in minutes". The Qt validator accepted 1,000, but `IntegerSetting.qml` passed 1 to the save handler. In US English, `1,000` passed validation and produced `NaN`. The validator uses the locale and `Number(text)` does not.

## Calendar and Tasks

### The Calendar Can Jump Back a Month

Select today, browse to next month, and leave Calendar open across the month boundary without editing a note. In a simulated rollover, the selection advanced to December while the grid jumped back to November. `CalendarPage.qml` calls `showDay` when the selection changes. `MonthGrid.followDate` then subtracts the elapsed month again.

### Completing a Task Can Overwrite a Newer Edit

Change a task title in `tasks.json` and click "Complete" before the shell receives the file change. `LocalStore` reread the new title, but `TaskPage.qml` sent the entire old row to `Agenda.put`. The saved task was complete and had its old title again.

## Performance

### Updating One Task Blocks the Shell on Long Lists

Populate the active list with tasks due on the same day. Toggle the last task nine times with `Agenda.active` bound. Median times in the Qt harness were 3.8 ms for 100 tasks, 34 ms for 1,000, and 241 ms for 5,000. `LocalStore.qml` reads, validates, and rewrites the entire list synchronously. The active list sorts again. These times exclude rendering.

### Large Shortcut Lists Delay Opening Apps and Commands

Add 50, 250, and 500 custom actions and switch to "Apps and Commands" in Keys. In two local Qt runs, switching categories took 21-25 ms, 111-120 ms, and 201-235 ms, respectively. The `Repeater` in `KeysSettings.qml` creates every matching row, including those outside the visible area.

## Test Coverage

Tests missed 15 of 40 targeted mutations and caught one intermittently. All mutations ran in temporary copies. Some changes may leave behavior unchanged.

- **Upgrades and releases.** Remove `Stop-Shell` from `Update-Shell`. The upgrade suite still passes because its waku upgrade also stops the shell. Test an upgrade that keeps the same waku version. The release suite also passes without checking the update installer's name in `Get-VerifiedPackages`.
- **Window placement.** The core Rust tests passed after separately removing the lower bounds for the main split, column width, and a window's top position. They also passed without the `is_tiled` guard in `move_direction`.
- **Update checks.** The updater tests passed when HTTP 5xx responses stopped qualifying for retry and when the manifest check ignored GitHub's upload state. Qt tests passed with retries fixed at 15 minutes and with the check for future timestamps removed.
- **Validation and display.** Qt tests passed with duplicate task IDs allowed, a timer both running and paused, no 1,440-minute limit, an unknown update mode allowed, and wind speed rounded down.
- **Timer expiry.** Change `deadline <= now` to `deadline < now`. The service failure test caught this twice in four isolated runs. It sleeps for 100 ms, so it can miss the exact deadline.
