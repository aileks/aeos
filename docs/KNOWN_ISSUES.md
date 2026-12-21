# Known Issues

Entries describe what the code does, what local tests reproduced, or what users reported. Reports marked "Needs installed testing" still need confirmation on Windows. See the [Beta 6 release notes](release-notes/1.0.0-beta.6.md) for shipped fixes.

Local reproductions use test data. Check installation, recovery, and Windows changes on a restorable desktop.

## Installation and Builds

- **A borderless fullscreen game can come to the front during uninstall or upgrade.** Leave the game on a hidden workspace and start removal or upgrade. With the agent running, `Ask::Restore` gathers windows and calls `Hidden::show` before `show_all` runs. Only `show_all` calls `send_to_back`. Alt+Tab reportedly still works. Needs installed testing.

- **Upgrades delete files added to the installed shell.** Add a picture under `%LOCALAPPDATA%\Programs\aeos\wallpapers` and upgrade with settings kept. In a simulated upgrade, `Update-Shell` requested recursive removal of the whole folder before copying its replacement. It also replaces `modules\Aeos` without checking for local edits. A failed copy can leave the shell incomplete.

- **A failed first install can block the next attempt.** In a simulated install, the shell copy failed after creating its first file. `Install-Shell` still had `shell: false` in the receipt, so rollback skipped the partial folder. `Prepare-Install` rejects that folder on retry.

- **Uninstall deletes unrelated files whose names start with `waku.log`.** In a temporary settings folder, `Remove-Shell` selected `waku.log.notes` for deletion even with settings kept. It removes every file matching `waku.log*` without checking which logs waku created.

- **Keeping the wallpaper on uninstall can delete its source image.** Select a bundled wallpaper and keep Windows changes on uninstall. In a simulated uninstall, `Remove-Shell` skipped restoration but still requested deletion of the image because it matched the package. Check the source path even if Windows still shows a cached copy.

- **An interrupted uninstall can get stuck on retry.** Interrupt removal after `Finish-Removal` deletes the receipt but before setup clears `removed.txt` and `owner.txt`. The retry calls `Finish-Removal` again after the agent task is gone. In a local simulation, `Get-Receipt` rejected the missing receipt on that second call.

- **An interrupted receipt write can block upgrade or uninstall.** `Save-Receipt` overwrites `installation.json` in place. A truncated copy fails `Get-Receipt` validation. Uninstall still attempts window, banner, and automatic sign-in recovery before checking the receipt.

- **Setup can time out while the agent is still working.** Simulate a slow restore point or app removal. `Invoke-UserSetup` stops the user task after four minutes for the entire step. `aeosctl` allows five minutes for a single reply. Stopping the task does not cancel a change already running in the agent. Check rollback after a late reply.

- **Theme names that differ only in case can block import or upgrade.** Save custom themes named `Ocean` and `ocean` and keep the settings. Qt accepted both names locally. Windows PowerShell rejected the same JSON as duplicate keys in the parser used by `Update-Settings`.

## System Tray

- **The tray stays open when it loses focus.** Open the tray, then click another window. The tray should close. Keep the existing behavior of tray icons' right-click menus unchanged.

  Needs installed testing. waku 0.13.4's `PopupWindowBase` already closes a popup that became active and then lost focus. Check whether it ever became active. Also try dismissing a native menu first. `BarTray` clears `wasActive` on right-click, and waku sets it again on activation.

## Tasks, Notes, and Settings

- **Erased note text can return.** Type a letter in an empty day note and erase it before the first save. `CalendarPage` compares the empty text with the last saved note and skips the second edit. Replaying the queued changes locally saved the letter.

- **Trial runs can change installed data.** A clone uses the installed settings, tasks, notes, and timer files. "Reset all" deletes the installed settings. Keep trial data only for the lifetime of the trial.

- **A bad file can leave editing enabled.** Load a valid notes file, then replace it with invalid JSON. `LocalStore.onLoaded` reports that saving is disabled but leaves `ready` true. The editor still accepts changes that the next failed read discards.

- **Consecutive saves can overwrite unrelated settings.** Change the theme and then the bar before the first reload finishes. A Qt replay of `Preferences.change` wrote only the bar change on the second call. Writes block, but waku 0.13.4 reloads the cached overrides asynchronously.

- **A failed settings save can discard a draft without warning.** Deny writes to a test settings folder and save a tiling rule or a custom command. `Preferences` only logs the write failure. `TilingSettings.saveRule` closes the editor, and `KeysSettings.addShellAction` clears the draft without checking the result.

- **The shell and agent can disagree after a settings error.** Start with custom shortcuts, break the JSON, and reload the agent. `Preferences.accept` keeps the last valid settings. The agent's `read_file` treats unreadable or malformed JSON like a missing file and uses defaults.

- **A settings file can show a widget twice.** Put `"clock"` twice in `bar.start`. Qt accepted both entries, and `Settings.widgets` passed both to the repeater. Moving a widget in the editor normally removes duplicates.

- **Windows settings search can show a blank list.** Select Alt as the modifier and search for `Win+A`. `WindowsSettings` hides Win shortcuts in the rows but checks all changes before showing "No matches". The hidden match suppresses the message.

## Workspaces and Tiling

- **The bar can highlight the previous workspace after an app shortcut switches workspaces.** Open an app, switch workspaces, and use its shortcut to focus the existing window. Compare the highlight with `aeosctl windows` before switching again. `Manager::foreground` does call `apply` on a switch. The notifier ignores delivery failures, and the bar uses the last snapshot. Needs installed testing to identify where the update is lost.

- **An unreadable workspace file can be overwritten.** Simulate a read or JSON error in `Manager::load`, then allow writes. The manager starts with defaults and schedules a save after applying the layout. That save can replace the previous assignments and layouts. `Manager::save` also ignores write failures. Hidden windows and pins have separate recovery files.

- **An upgrade can restore stale workspace assignments.** Move a window and start upgrade preparation before the one-second save timer fires. `prepare.ps1` copies the last file on disk before requesting window recovery. It writes those bytes back after stopping the agent, even if a newer save finished in between. Needs installed testing.

- **Malformed saved workspaces can stop the window manager at startup.** Load nine workspaces on the primary monitor and ten on a disconnected monitor. A local Rust test reproduced an out-of-bounds panic. `set_displays` moves the tenth workspace before `retain` repairs the saved counts.

- **BSP can leave a window unplaced.** Arrange 22 tiles in a 1920 x 1080 work area with an 8 pixel gap and a 50% split. The last tile had zero width in a local Rust test. `fitted` stops reducing the gap at zero, and `platform::place` skips empty rectangles.

- **Nonadjacent duplicates survive focus history repair.** A Rust test passed `[1, 2, 1]` to `Workspaces::retain` with two valid windows. All three entries remained because `dedup` only removes adjacent repeats. The agent reports this history, but Alt+Tab uses its own list. No duplicate switcher entries were demonstrated.

- **A manually saved split can differ from the applied split.** Set `tiling.ratio` to `0.01` in the settings file for Main + Stack. Qt accepted 1% and Rust applied 10%. The editor already restricts input to 10% through 90%.

## Shortcuts

- **An unrelated window can take focus after an app shortcut.** Use a shortcut for an app that reuses its existing window. Open another window within five seconds. `Manager::add` gives the first new managed window focus without checking which app started it.

- **Concurrent CLI shortcut recordings can cancel each other.** Start `aeosctl keys record close` in two terminals before pressing a key. `keys::record` replaces the first sender. The disconnected first request then clears the second sender. Both can report that no key was pressed.

- **Startup can hide why custom shortcuts were rejected.** Start with an invalid shell action ID and a readable agent journal. `keys::reload` records the parsing error, but `set_feature` rebuilds the shortcuts without that error as each optional change loads.

- **The shortcut prompt can stay open if the recorder fails to start.** After the Keys page loads, simulate a missing `aeosctl.exe` and start recording. The recorder uses `AgentProcess.NoTimeout`. Only `onExited` clears the prompt. In waku 0.13.4, `QsProcess` emits `runningChanged` without `exited` on `FailedToStart`.

## Themes and Wallpaper

- **A solid band appears behind some title bar controls.** On the installed beta on Windows 11 x64, enable themed title bars and the focus border with Dustveil. Screenshots of Notepad and Task Manager show a `#171717` band behind the tabs and search box. The rest of each window keeps its own colors (`#202020` to `#2c2c2c`). The `#d6c99a` focus border appears along the top and, in Task Manager, the left edge. `frames::frame` sets caption and border colors separately. Test each option alone to isolate the cause.

- **Changing themes can leave the previous wallpaper.** Enable wallpaper sync. Switch between two dark custom themes with different base wallpapers but identical accent, border, bar, and text colors. `ThemeSync` watches those four colors and light mode, so the switch alone does not trigger a request.

- **A delayed wallpaper change can lose the original lock screen record.** On the first sync, delay the desktop update until after the agent reads the old image. `confirm_wallpaper` drops the pending lock screen record. waku 0.13.4 can keep checking the desktop every 150 ms for 20 attempts and queue the lock screen change once it sees the target. Needs installed testing to verify this timing.

- **Wallpaper success does not confirm lock screen success.** Enable both sync options and simulate a failed lock screen update. waku queues that work separately and logs failures. `WallpaperChoice` reports "Wallpaper applied." and the agent considers the lock screen change complete based on the desktop alone. The user gets no warning about the failed step.

- **Lock screen sync can start without a restorable picture.** With Spotlight off, simulate Windows returning a non-file image URI. `lock_screen::current` records an empty path. Restoration later rejects that same record, which can block uninstall with restoration selected.

- **An unreadable desktop setting can hide a different wallpaper.** Give a second virtual desktop a different picture and simulate a registry read error for that desktop. `desktops_agree` skips the failed read. Sync can then replace both images with only one original recorded.

- **A failed Spotlight read can be mistaken for a missing setting.** Simulate an access error reading `RotatingLockScreenEnabled` before sync. `spotlight()` records `None` for every read error. If access returns, `restore` tries to delete the value. A second read error also looks like a successful restoration of an absent value.

- **A failed recovery request can turn off wallpaper sync.** Enable sync, stop the agent, and use "Revert all" while the CLI is still available. Both the Windows page and the power-user menu call `stopWallpaperSync` when the process exits, even if the agent never received the request.

## Performance

Timings are medians of nine local runs of the JavaScript functions in Qt with synthetic inputs. They exclude rendering, file access, and Windows calls.

- **Planning many tiles repeatedly scans the same list.** Put 400 tiles on one visible workspace. `Workspaces::plan` searches from the first slot for each tile, up to 80,200 comparisons. A lookup by window ID could avoid those scans.

- **Notification refreshes repeatedly search the full history.** With pop-ups enabled, the five-second check calls `notifications.update` even when nothing changed. With an empty queue and all IDs already seen, 1,000 notifications took 3.2 ms and 2,000 took 12.0 ms. Each match scans the previous IDs. A nonempty queue adds more searches.

- **Large Steam libraries cause repeated copies and sorts.** Start the launcher with many Steam shortcuts. Each file load copies the growing table in `SteamGames.store` and invalidates the sorted games list. Batch the initial updates and measure startup time.

- **The launcher compares each extra shortcut with every app.** Search with an empty query and no overlapping names. `Launcher.extras` uses `includes` for each Steam or missed shortcut. With 1,000 entries in each list it took 6.2 ms. With 2,000 in each it took 25.9 ms. A set of lowercase names would avoid the repeated scans.

- **Opening the launcher repeats two Start Menu scans.** Open, close, and reopen the launcher after each scan finishes. `MissedApps` searches both Start Menu trees at startup and again on every show, even if no shortcuts changed. Each pass starts two `cmd.exe` processes.

- **The calendar sorts every task before selecting a day.** With 2,000 tasks spread equally over four dates, the `CalendarPage` expression took 8.4 ms. Selecting the day's 500 tasks before calling `visibleTasks` took 1.7 ms. Separately, each `MonthGrid` cell without a note searches the task list for its date.

- **Optional shortcuts allocate memory in the keyboard hook.** Enable the Copilot key remap and type ordinary text. On unmatched keys, `optional_action` builds a new list. Its contents change only when the modifier or optional features change. An empty list does not need a heap allocation.

- **Startup builds the shortcut table ten times with a readable journal.** `keys::start` calls `reload`, then calls `set_feature` for all nine hook changes, including disabled ones. Each of those nine calls copies the overrides and shell action IDs and rebuilds the table. Loading the flags first would also avoid losing the initial settings error.

- **Switching workspaces rewrites the hidden window journal for each window.** Hide 20 windows on one workspace. `Hidden::add` writes 20 snapshots containing 210 entries in total if the journal starts empty. Each write flushes to disk. Any batching must still save the records before hiding windows and retain failed recoveries.

## Repeated and Unused Code

- **Two settings pages decide when to restore a mouse setting.** Compare the focus rows in `TilingSettings` and `WindowsSettings`. Both check whether Windows already had the value, whether the delay was recorded, and whether to apply or revert. They share the delay field and labels, but either page can change the button behavior independently.

- **The installer repeats the group list in four places.** Compare `-KeepGroups` in `aeos.iss`, the two validators in `setup.ps1` and `user.ps1`, and `$optionalGroups` in `user.ps1`. All four currently list the same ten groups. A missing entry can change what uninstall keeps or restores.

- **The shell duplicates the retired layout warning.** Load `grid` as the saved layout. The agent returns `layoutNotice`, but `WorkspaceState.read` ignores it. `settings.js` repeats the four retired names from `layout.rs`, and `TilingSettings` builds its own warning. The CLI still exposes the agent's message.

- **The CLI ignores the value of `--json`.** `cli.rs` parses the flag, reads only `Cli::parse().command`, and always prints JSON for command results. Keep accepting the flag for existing shell and installer calls.

- **No agent command reaches the `surface show` check.** `waku::send` checks that prefix before granting foreground activation. Both surface commands in `Action::wakuc_args` use `surface toggle`. Recovery sends `taskbar show`, which is a different command.

## Security and Privacy

- **Settings copies can survive a request to delete preferences.** Simulate a failed move in `Update-Settings` or a failed backup cleanup after install. The temporary file or `settings-<id>.bak` can retain custom commands, links, and location settings. `Remove-Shell` deletes only `settings.json` and `kept-changes.json` for that choice. Preserve any backup still needed for rollback.

- **Local builds can package unverified wallpapers.** `Get-VerifiedFile` in `build.ps1` checks the listed downloads. The recursive `build\wallpapers\*` rule in `aeos.iss` also includes leftover files in a reused build folder. Published installers were not inspected.

## Optional Agent Elevation

Consider starting the agent with normal user permissions and offering "Restart as administrator" and "Always run as administrator", as [PowerToys does](https://learn.microsoft.com/en-us/windows/powertoys/administrator). This would limit how long Aeos runs with administrator rights. Setup currently registers the agent at the highest run level, and `pipe::serve` exits without elevation.

- **Elevated apps.** Windows restricts [simulated input](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) and [window messages](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew) sent to higher-privilege apps. Remaps, Super+drag resizing, and closing an elevated window can fail. Test tiling, pinning, workspace switching, and the recovery shortcut with an elevated app in focus.
- **Windows changes.** Installation would still need administrator rights. Machine-wide policies, restore points, and automatic sign-in would need an elevation prompt or an elevated agent. Keep the fixed catalog of allowed changes and the agent's Windows password prompt. Keep app launches in the normal shell.
- **Storage and recovery.** The agent records workspace assignments, hidden windows, pins, and Windows changes beside the executable in `%ProgramFiles%\aeos`. A normal agent needs writable storage for its own state. Keep privileged recovery records protected and separate.
- **Switching modes.** Require administrator approval to change the elevated sign-in task. Before restarting, restore hidden windows and release pins or verify the next agent can recover them. Test upgrades, uninstall, and offline recovery with changes recorded in both modes.
