# Known Issues

Entries describe what the code does, what local tests reproduced, or what users reported. Unless an entry gives a test result or a user report, it comes from code review and needs verification. See the [changelog](../CHANGELOG.md) for shipped fixes. An issue leaves this list once its fix is verified, which can be before the fix ships.

Local reproductions use test data. Check installation, recovery, and Windows changes on a restorable desktop.

## Security

- **Any program running as the user could make changes for all accounts.** The agent now refuses these until an administrator approves them, and `aeosctl` asks through a UAC prompt. Tests cover which changes need approval and how the agent recognizes an elevated client. The prompt still needs a check on an installed build, from Settings, a terminal, and setup.

- **The installer trusts a result file the user can change.** `Invoke-UserSetup` in `setup.ps1` reads `%LOCALAPPDATA%\aeos\setup-result.txt` after a zero task exit code. Each step needs a result with its own random ID, so a stale result fails. Another program running as the same user can still read the ID from the task and write a success, which could let uninstall delete recovery records.

## Installation and Recovery

- **Uninstall can get stuck after removing waku.** If Aeos installed waku, uninstall while keeping settings and a group of Windows changes. In a PowerShell test with stand-ins, `aeosctl config` failed in `Save-KeptChanges` after package removal, before setup could write `removed.txt`. On retry, `Remove-Shell` read the original startup flag and tried to run the missing `wakuc.exe` even though both startup tasks were gone.

- **Recovery can skip Windows choices from a clean upgrade.** Interrupt setup after it marks the upgrade complete but before `FinishUpgrade`. The recovery task starts `UndoUpgrade` without `-Clean`, `-Restore`, or `-Changes`. With stand-ins, recovery kept the new version and removed the backup without calling `Restore-Choices` or `Set-Changes`. Old choices can stay in effect and new ones can be missed.

- **A hard reset can lose part of an upgrade backup.** `Save-UserState` in `user.ps1` backs up the user's settings, receipt, and startup tasks without writing them to disk right away, because that needs elevation. If the PC loses power within about a minute, the copies could be incomplete. A reset while setup copied files restored Beta 7 in a VM.

- **An interrupted install can leave changes out of the receipt.** In a setup fixture, stop after installing waku, copying the font, or enabling startup, before the next `Save-Receipt`. `Install-Shell` records each of these after the change. Rollback uses the older receipt and can skip cleanup.

- **A silent uninstall still asks questions.** `aeos.iss` uses `MsgBox` for the prompts about keeping Windows changes and settings. Inno Setup shows those even with `/VERYSILENT /SUPPRESSMSGBOXES`. Uninstall silently in a VM.

## Updates

- **A damaged reminder file silently stops automatic update checks.** Put invalid JSON in `update/prompts.json` in a test installation and restart the shell. In offscreen Qt, `Updates.advance` returned before checking status because the file couldn't load. Only `LocalStore` reported the error. Settings reads `Updates.problem` and `Updates.unavailable`, which both stayed empty.

- **"Skip this version" can bring the same prompt back.** Make `update/prompts.json` read-only after the automatic install prompt opens. In offscreen Qt, skipping closed the prompt, but it returned on the next check. `Updates.remember` ignores the failed save.

- **Retrying an update can repeat the previous rollback warning.** After a rollback, choose "Try again" and confirm. In offscreen Qt, both starting setup and canceling the administrator prompt repeated the earlier "wasn't installed" message. `Updates.install` clears the notification record while the previous failure is still in memory.

- **"What's new" can show notes for the wrong build.** Leave the notes open while a check finds a newer version. In offscreen Qt, the heading changed from Beta 9 to Beta 10 while the text still described Beta 9. `WhatsNew.qml` loads the notes when the window opens. Reopening it refreshes them.

## Workspaces and Tiling

- **A reconnected monitor didn't get its windows back.** Rust tests now cover reconnecting a second monitor and switching directly from one display to another. Check both with Win+P and a monitor that disconnects when turned off. Include hidden and floating windows, saved splits, and an agent restart while the monitor is off.

- **Restarting the agent could move an unrelated window.** `Manager::start` now checks saved window identities before moving floating windows. Verify with a monitor that returns while the agent is stopped and a saved window handle that Windows has since reused.

- **Central Command can miss workspace errors.** In offscreen Qt, a snapshot with `stateError` and a failed query with `error` both left `WorkspaceState.error` empty. `WorkspaceState.read` skips the first field and clears the error for failed queries. Compare Settings > Tiling with `aeosctl windows` after a save failure.

- **The overview can lose the keyboard selection.** Open the overview and press an arrow key before the workspace query returns. `WorkspaceOverview.refresh` runs again when the monitor list arrives and resets the selection to the last focused window or active workspace. Check which window Enter selects.

- **A timed-out command can still change workspaces.** Delay the window manager for more than five seconds in a test. `wm::request` stops waiting for the reply, but the posted command stays queued. Retrying a layout change can cycle twice.

- **An unchanged percentage can alter a saved split.** With `tiling.ratio` set to `0.456`, Settings > Tiling shows 46. Finishing the edit without typing saved `0.46` in offscreen Qt. `TilingSettings.qml` compares the rounded percentage with the original fraction.

## Shortcuts

- **An unrelated window can take focus after an app shortcut.** With an app already focused, use its shortcut to reuse that window. Open another app within five seconds. Windows reports no focus change, so Aeos can focus the new window. Switching focus to an existing window clears the pending request.

- **An older shortcut list can replace a newer one.** Run a settings reload while changing an optional shortcut. `keys::set_feature` copies the bindings, releases the lock, and calls `use_bindings` later. A reload can finish between those steps. Compare `aeosctl keys` with the saved bindings.

## Settings and Notifications

- **The timer can announce the wrong next period.** Make the timer file read-only just before a focus period ends. In offscreen Qt, the notification said "Focus complete" and "Focus is ready". `FocusTimer.check` signals completion even when saving the next period fails, and `ToastWindow` reads the old label.

- **Restoring the wallpaper can leave sync enabled.** With a read-only settings fixture, offscreen Qt sent the restore request while `wallpaperSync` stayed on. `ThemeSync.stopWallpaperSync` ignores a failed save, and "Restore original" continues. The next shell start can replace the restored picture.

- **A failed settings reset can look like nothing happened.** Simulate a failed file deletion and a successful read. `Preferences.removeFile` reloads the old settings without reporting the deletion error. If PowerShell cannot start, there is no startup timeout either.

- **The calendar can keep yesterday highlighted.** Leave Central Command open on Calendar across midnight. `CalendarPage.qml` supplies `new Date()` once, and `MonthGrid.showDay` refreshes it when the page opens or the selection changes. Compare the highlight with the bar clock.

- **One unknown setting rejects the whole settings file.** Add an unknown key to `settings.json`, then restart the shell. `merge` in `settings.js` throws, so the shell uses the defaults and can't save until the file is fixed.

## Command Line

- **The removal example in help uses an invalid name.** Local `aeosctl apply --help` output shows `--confirm-removal=copilot,recall`. The parser uses the name `copilot-app` for `Change::CopilotApp`.

- **An unchanged setting can be reported as restored.** Request a revert for a setting with no journal entry in a test. `State::undo` returns success immediately. `cli_text::changes` prints "Restored" for a single change, and `results` counts every successful group member as done.

- **Applying a theme setting can hide a conflict.** Change a recorded color in Windows, then apply its group again with a theme loaded. In the agent's `lib.rs`, `sync` returns "Changed outside Aeos", but `apply` discards that result and reports completion.

## Performance

These are costs visible in the code. Measure their impact before changing behavior.

- **Day notes read and write the whole file on each edit.** Type in a large notes fixture. The text field in `CalendarPage.qml` calls `Agenda.saveNote` on each change. `LocalStore.update` reloads, validates, and rewrites all notes with blocking file access. Measure typing latency and writes per word.

- **Showing many windows writes the journal once per window.** Switch to a workspace with many hidden windows. `Hidden::restore` calls `remove` for each recovered window. Each save serializes the remaining entries and calls `sync_all`. Count writes separately for hiding and showing.

- **Layout calculations run twice during a normal update.** Trace `Manager::apply` with no windows to hide. `hide_others` builds a full plan through `others`, then `apply` builds another for placement. In BSP, `Tree::live` also rescans and removes entries for each excluded window. Compare layouts with many minimized tiles.

- **Shortcut queries can hold up keyboard input.** With many custom actions, time `aeosctl keys` and modifier checks while typing. `keys::status` builds the action list under the same lock the keyboard hook reads. `check_modifier` also resolves every binding under that lock.

- **Window lists repeatedly scan other lists.** Compare overview and switcher opening times as the window count grows. `overview.js` searches the taskbar list for each window, each overview tile searches the entries again, and `switcher.js` scans the taskbar list for each managed window.

- **The status command copies window details three times to count windows.** Profile `aeosctl status` with a large workspace snapshot. `status::count_windows` clones the monitors array, each workspace array, and each window array, including all nested values.

- **An idle shell keeps starting processes.** Count `aeosctl` launches with notification pop-ups enabled and disabled. In an installed shell, `ToastWindow.qml` normally checks shortcuts every 15 seconds and checks the listener every 5 or 15 seconds. Each successful check with pop-ups enabled also scans the sender registry tree in `notifications::sync`.

- **Agent requests have no shared worker limit.** Profile concurrent status queries during a slow Windows change. `pipe::serve` starts a thread per connection, and changing requests can wait on `CHANGING`. The read timeout does not cover the wait for the lock or writing a reply.

- **A slow Recall query can stall Windows settings.** Simulate a delayed WMI response. `found::query_recall` waits indefinitely, and other callers of `has_recall` wait for the same first result. An initial error is cached as absent until the agent restarts.

## Optional Agent Elevation

Consider starting the agent with normal user permissions and offering "Restart as administrator" and "Always run as administrator", as [PowerToys does](https://learn.microsoft.com/en-us/windows/powertoys/administrator). This would limit how long Aeos runs with administrator rights. Setup currently registers the agent at the highest run level, and `pipe::serve` exits without elevation.

- **Elevated apps.** Windows restricts [simulated input](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) and [window messages](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew) sent to higher-privilege apps. Remaps, Mod+drag resizing, and closing an elevated window can fail. Test tiling, pinning, workspace switching, and the recovery shortcut with an elevated app in focus.
- **Windows changes.** Installation would still need administrator rights. Machine-wide policies, restore points, and automatic sign-in would need an elevation prompt or an elevated agent. Keep the fixed catalog of allowed changes and the agent's Windows password prompt. Keep app launches in the normal shell.
- **Storage and recovery.** The agent records workspace assignments, hidden windows, pins, and Windows changes beside the executable in `%ProgramFiles%\aeos`. A normal agent needs writable storage for its own state. Keep privileged recovery records protected and separate.
- **Switching modes.** Require administrator approval to change the elevated sign-in task. Before restarting, restore hidden windows and release pins or verify the next agent can recover them. Test upgrades, uninstall, and offline recovery with changes recorded in both modes.
