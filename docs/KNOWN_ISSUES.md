# Known Issues

Entries describe what the code does, what local tests reproduced, or what users reported. Unless an entry gives a test result or a user report, it comes from code review and needs verification. See the [changelog](../CHANGELOG.md) for shipped fixes. An issue leaves this list once its fix is verified, which can be before the fix ships.

Local reproductions use test data. Check installation, recovery, and Windows changes on a restorable desktop.

## Security

- **The elevated agent accepts changes from other programs running as the same user.** `pipe::handle` checks the client's account. For machine-wide settings, `execute_change` accepts the request without checking which program sent it. Removal confirmation is a field in the request. Review the authorization checks for these commands separately from automatic sign-in, which requires a Windows prompt.

- **The installer trusts a result file the user can change.** `Invoke-UserSetup` in `setup.ps1` reads `%LOCALAPPDATA%\aeos\setup-result.txt` after a zero task exit code. Each step now needs a result with its own random ID, so a stale result fails. Another program running as the same user can still read the ID from the task and write a success, which could let uninstall delete recovery records.

## Installation and Recovery

- **A hard reset can lose part of an upgrade backup.** `Save-UserState` in `user.ps1` backs up the user's settings, receipt, and startup tasks without writing them to disk right away, because that needs elevation. If the PC loses power within about a minute, the copies could be incomplete. This comes from reading the code. A reset while setup copied files restored Beta 7 in a VM.

- **An interrupted install can leave changes out of the receipt.** In a setup fixture, stop after installing waku, copying the font, or enabling startup, before the next `Save-Receipt`. `Install-Shell` records each of these after the change. Rollback uses the older receipt and can skip cleanup.

- **Recovery can report success with a window still hidden.** The Rust test `a_window_its_app_hid_stays_recorded_without_failing_recovery` passes with one entry left in the journal. `Hidden::restore_all` expects a later window event to finish recovery. Uninstall stops the agent and deletes the journal. Check an app that hides a window on an inactive workspace and shows it again after uninstall.

- **A slow startup can undo a good upgrade.** `Wait-Healthy` in `user.ps1` gives the agent and shell 15 seconds to pass their check, including a three-second recheck. An upgrade that takes longer is rolled back. Delay the shell's start in a VM.

- **A silent uninstall still asks questions.** `aeos.iss` uses `MsgBox` for the prompts about keeping Windows changes and settings. Inno Setup shows those even with `/VERYSILENT /SUPPRESSMSGBOXES`. Uninstall silently in a VM.

## Updates

- **The shell keeps restarting the updater while setup is open.** While setup runs, `aeos-update status` fails with a temporary error. `Updates.finish` then calls `advance`, which runs `status` again at once. An offscreen Qt test stopped after 50 runs in a row. It happened after an "Automatic install" update started, and when the shell started while setup was still open. A running `aeos-update.exe` could also stop setup from replacing that file, which hasn't been tested. Beta 8 has this bug.

- **The install prompt can reopen after the update starts.** With "Automatic install", choose to install within five seconds of the last status check. In offscreen Qt, the prompt opened again as soon as the updater reported that setup had started.

- **A failed update can be offered again without an explanation.** Run `aeos-update status` after setup starts but before it creates the `AeosSetup` mutex. `settle` in `updater.rs` removes the recorded attempt. If setup then rolls back, Aeos doesn't report the failure and can offer the same build again.

## Workspaces and Tiling

- **A reconnected monitor doesn't get its windows back.** Disconnect a monitor, such as one that disconnects when turned off, then reconnect it. `Workspaces::set_displays` moves its windows to the same workspace numbers on the primary monitor and adds the returning monitor with empty workspaces. Its layouts and splits are lost too. The Rust test `a_removed_display_hands_its_workspaces_to_the_primary` expects this, so decide whether to change it.

- **Central Command can miss workspace errors.** In offscreen Qt, a snapshot with `stateError` and a failed query with `error` both left `WorkspaceState.error` empty. `WorkspaceState.read` skips the first field and clears the error for failed queries. Compare Settings > Tiling with `aeosctl windows` after a save failure.

- **The overview can lose the keyboard selection.** Open the overview and press an arrow key before the workspace query returns. `WorkspaceOverview.refresh` runs again when the monitor list arrives and resets the selection to the last focused window or active workspace. Check which window Enter selects.

- **A timed-out command can still change workspaces.** Delay the window manager for more than five seconds in a test. `wm::request` stops waiting for the reply, but the posted command stays queued. Retrying a layout change can cycle twice.

- **An unchanged percentage can alter a saved split.** With `tiling.ratio` set to `0.456`, Settings > Tiling shows 46. Finishing the edit without typing saved `0.46` in offscreen Qt. `TilingSettings.qml` compares the rounded percentage with the original fraction.

## Shortcuts

- **An unrelated window can take focus after an app shortcut.** With an app already focused, use its shortcut to reuse that window. Open another app within five seconds. Windows reports no focus change, so Aeos can focus the new window. Switching focus to an existing window now clears the pending request.

- **An older shortcut list can replace a newer one.** Run a settings reload while changing an optional shortcut. `keys::set_feature` copies the bindings, releases the lock, and calls `use_bindings` later. A reload can finish between those steps. Compare `aeosctl keys` with the saved bindings.

- **A slow shell command can discard a later window shortcut.** Delay a shell reply until `waku::TIMEOUT`, then press a workspace shortcut during the wait. In `keys::run_actions`, the cutoff drops every queued action pressed before the timeout ended, including ones the agent handles locally.

- **A failed shell command can show "failed to write whole buffer".** After installing Beta 7 in a Windows 11 Home VM, Settings > Keys showed this under "Agent" while the agent was running. The text is Rust's error for a write that sent nothing. `waku::connect` sets the pipe to `PIPE_NOWAIT`, so `write_all` in `waku::exchange` can fail this way if waku isn't ready to read. The shortcut or command is lost, and the message doesn't say so. The current code is the same.

## Settings and Notifications

- **Restoring the wallpaper can leave sync enabled.** With a read-only settings fixture, offscreen Qt sent the restore request while `wallpaperSync` stayed on. `ThemeSync.stopWallpaperSync` ignores a failed save, and "Restore original" continues. The next shell start can replace the restored picture.

- **A failed settings reset can look like nothing happened.** Simulate a failed file deletion and a successful read. `Preferences.removeFile` reloads the old settings without reporting the deletion error. If PowerShell cannot start, there is no startup timeout either.

- **A missed notification check can clear pending pop-ups.** Queue two notifications, then simulate a listener timeout. `ToastWindow.qml` clears `managedApps`, and `notifications.js` drops the queue. The next successful check treats those IDs as history. Check the bell for messages that never appeared as pop-ups.

- **The calendar can keep yesterday highlighted.** Leave Central Command open on Calendar across midnight. `CalendarPage.qml` supplies `new Date()` once, and `MonthGrid.showDay` refreshes it when the page opens or the selection changes. Compare the highlight with the bar clock.

- **"Lock screen picture at sign-in" can show the wrong state or fail.** Windows shows the picture unless `HideLogonBackgroundImage` is 1. Aeos treats a missing value as different from 0, so where the setting is available, it shows "Disabled" while the picture is on. On Windows 11 build 26300, administrators can't write the value. Settings > Windows shows "Unavailable" there, but setup still offers the option. Consider removing it, and keep the revert for installations that recorded it.

- **One unknown setting rejects the whole settings file.** Add an unknown key to `settings.json`, then restart the shell. `merge` in `settings.js` throws, so the shell uses the defaults and can't save until the file is fixed.

- **The focus timer stops after a failed save.** Start the timer, then make `timer.json` read-only before the period ends. `FocusTimer.tick` stops while `problem` is set. The countdown freezes, and the period doesn't end until another save succeeds.

- **Weather isn't retried for 30 minutes after a failed request.** Start the shell without a network connection, then connect. `WeatherFeed.qml` requests the forecast when the location or units load, then every 30 minutes.

## Command Line

- **The removal example in help uses an invalid name.** Local `aeosctl apply --help` output shows `--confirm-removal=copilot,recall`. The parser uses the name `copilot-app` for `Change::CopilotApp`.

- **An unchanged setting can be reported as restored.** Request a revert for a setting with no journal entry in a test. `State::undo` returns success immediately. `cli_text::changes` prints "Restored" for a single change, and `results` counts every successful group member as done.

- **Applying a theme setting can hide a conflict.** Change a recorded color in Windows, then apply its group again with a theme loaded. In the agent's `lib.rs`, `sync` returns "Changed outside Aeos", but `apply` discards that result and reports completion.

## Performance

These are costs visible in the code. Measure their impact before changing behavior.

- **Day notes read and write the whole file on each edit.** Type in a large notes fixture. The text field in `CalendarPage.qml` calls `Agenda.saveNote` on each change. `LocalStore.update` reloads, validates, and rewrites all notes with blocking file access. Measure typing latency and writes per word.

- **Showing many windows still writes the journal once per window.** Switch to a workspace with many hidden windows. `Hidden::restore` calls `remove` for each recovered window. Each save serializes the remaining entries and calls `sync_all`. Count writes separately for hiding and showing.

- **Layout calculations run twice during a normal update.** Trace `Manager::apply` with no windows to hide. `hide_others` builds a full plan through `others`, then `apply` builds another for placement. In BSP, `Tree::live` also rescans and removes entries for each excluded window. Compare layouts with many minimized tiles.

- **Shortcut queries can hold up keyboard input.** With many custom actions, time `aeosctl keys` and modifier checks while typing. `keys::status` builds the action list under the same lock the keyboard hook reads. `check_modifier` also resolves every binding under that lock.

- **Window lists repeatedly scan other lists.** Compare overview and switcher opening times as the window count grows. `overview.js` searches the taskbar list for each window, each overview tile searches the entries again, and `switcher.js` scans the taskbar list for each managed window.

- **The status command copies window details three times to count windows.** Profile `aeosctl status` with a large workspace snapshot. `status::count_windows` clones the monitors array, each workspace array, and each window array, including all nested values.

- **An idle shell keeps starting processes.** Count `aeosctl` launches with notification pop-ups enabled and disabled. In an installed shell, `ToastWindow.qml` normally checks shortcuts every 15 seconds and checks the listener every 5 or 15 seconds. Each successful check with pop-ups enabled also scans the sender registry tree in `notifications::sync`.

- **Agent requests have no shared worker limit.** Profile concurrent status queries during a slow Windows change. `pipe::serve` starts a thread per connection, and changing requests can wait on `CHANGING`. The read timeout does not cover the wait for the lock or writing a reply.

- **A slow Recall query can stall Windows settings.** Simulate a delayed WMI response. `found::query_recall` waits indefinitely, and other callers of `has_recall` wait for the same first result. An initial error is cached as absent until the agent restarts.

## Tests

- **Qt tests can miss animation errors.** `InstalledShellTests.tearDown` in `tools/test.py` ignores every negative duration warning to allow for scrolling text. In offscreen Qt, an unrelated opacity animation with a duration of -100 ms produced a warning, and the test still passed.

- **The setup test fails in a UTF-8 console.** Run `installer/test-setup.ps1` with console code page 65001. Windows PowerShell adds a byte order mark to the JSON it sends to jq, and `Assert-Settings` fails with a parse error. The test passes with code page 437.

## Optional Agent Elevation

Consider starting the agent with normal user permissions and offering "Restart as administrator" and "Always run as administrator", as [PowerToys does](https://learn.microsoft.com/en-us/windows/powertoys/administrator). This would limit how long Aeos runs with administrator rights. Setup currently registers the agent at the highest run level, and `pipe::serve` exits without elevation.

- **Elevated apps.** Windows restricts [simulated input](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) and [window messages](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew) sent to higher-privilege apps. Remaps, Super+drag resizing, and closing an elevated window can fail. Test tiling, pinning, workspace switching, and the recovery shortcut with an elevated app in focus.
- **Windows changes.** Installation would still need administrator rights. Machine-wide policies, restore points, and automatic sign-in would need an elevation prompt or an elevated agent. Keep the fixed catalog of allowed changes and the agent's Windows password prompt. Keep app launches in the normal shell.
- **Storage and recovery.** The agent records workspace assignments, hidden windows, pins, and Windows changes beside the executable in `%ProgramFiles%\aeos`. A normal agent needs writable storage for its own state. Keep privileged recovery records protected and separate.
- **Switching modes.** Require administrator approval to change the elevated sign-in task. Before restarting, restore hidden windows and release pins or verify the next agent can recover them. Test upgrades, uninstall, and offline recovery with changes recorded in both modes.
