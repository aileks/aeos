# Known Issues

Entries describe what the code does, what local tests reproduced, or what users reported. Unless an entry gives a test result or a user report, it comes from code review and needs verification. See [unreleased changes](release-notes/unreleased.md) for fixes since Beta 7 and the [Beta 7 release notes](release-notes/1.0.0-beta.7.md) for shipped fixes.

Local reproductions use test data. Check installation, recovery, and Windows changes on a restorable desktop.

## Security

- **The elevated agent accepts changes from other programs running as the same user.** `pipe::handle` checks the client's account. For machine-wide settings, `execute_change` accepts the request without checking which program sent it. Removal confirmation is a field in the request. Review the authorization checks for these commands separately from automatic sign-in, which requires a Windows prompt.

- **The installer trusts a result file the user can change.** In `setup.ps1`, `Invoke-UserSetup` checks for a zero task exit code, then reads `%LOCALAPPDATA%\aeos\setup-result.txt`. Every step uses the same file, and setup ignores errors deleting the old one. A stale or replaced success result could let uninstall delete recovery records. Test a failed user step with a mock task that returns zero.

- **The CLI does not verify which program answered the agent pipe.** `pipe::ask` connects by name and accepts the reply. `pipe::server` reads a process ID for status only. Check how setup handles a reply from an unexpected process, especially when deciding whether recovery succeeded.

- **The pipe reader can accept a message larger than its limit.** `pipe::read` checks the size before reading up to 16 KiB. It returns immediately on a final newline. Test a final chunk that takes a request past 64 KiB or a reply past 8 MiB.

## Installation and Recovery

- **Setup can remove unrelated folders.** In a temporary profile, put marker files in `Programs\aeos.new` and `Programs\aeos.old`. `New-Shell`, `Restore-Shell`, and `Remove-Shell` in `user.ps1` treat those names as installer copies without checking ownership. They can delete entire folders or move an unrelated folder into place.

- **Deleting preferences can delete unrelated backups.** The filename pattern in `Remove-Shell` matched both `settings-personal.bak` and `settings-local.tmp` in a local PowerShell check. It accepts any text in place of the installation ID under `%LOCALAPPDATA%\aeos`.

- **An interrupted install can leave changes out of the receipt.** In a setup fixture, stop after installing waku, copying the font, or enabling startup, before the next `Save-Receipt`. `Install-Shell` records each of these after the change. Rollback uses the older receipt and can skip cleanup.

- **A later upgrade can overwrite an earlier backup.** Edit the same shipped file before two upgrades. `New-Shell` copies both versions to the same relative path under `shell-backup` with `-Force`. Only the last copy survives.

- **Uninstall can mistake another waku startup task for its own.** `Remove-Shell` checks whether the task arguments contain the Aeos folder name before disabling startup. In a local PowerShell check, the same pattern accepted a config path ending in `Programs\aeos-other`. Check which task would be disabled using a mock startup command.

- **A local installer can include extra executables.** Check the package file list after a build with a stale `aeos*.exe` in the target's release directory. The wildcard in `aeos.iss` includes every match alongside the agent and CLI.

- **Recovery can report success with a window still hidden.** The Rust test `a_window_its_app_hid_stays_recorded_without_failing_recovery` passes with one entry left in the journal. `Hidden::restore_all` expects a later window event to finish recovery. Uninstall stops the agent and deletes the journal. Check an app that hides a window on an inactive workspace and shows it again after uninstall.

## Bar Pop-Ups

- **A bar pop-up can appear to open twice.** Open and close the tray or another bar pop-up quickly. The previous image can flash before the opening animation. Waiting for `frameSwapped` before creating the backdrops prevented the flash in six slower tests, but the maintainer still sees it during rapid openings. Check whether a late frame from the previous opening sets `isDrawn` too early.

## Workspaces and Tiling

- **The bar can briefly highlight the previous workspace after a switch.** Switch workspaces, or use an app shortcut that switches to a window on another workspace. The maintainer reports that the highlight catches up after a short delay. The agent waits for `NOTIFY_WAIT` before telling the shell, and the shell then runs `aeosctl windows` to read the new state. Measure each step before changing it.

- **A fullscreen app can keep the focus after a workspace switch.** Switch away from a workspace with a fullscreen app. The maintainer reports that the app sometimes keeps the focus until another window is clicked. This may be related to the highlight delay, since both follow a switch. Check whether `Manager::focus` runs and whether Windows refuses `platform::activate`.

- **Central Command can miss workspace errors.** In offscreen Qt, a snapshot with `stateError` and a failed query with `error` both left `WorkspaceState.error` empty. `WorkspaceState.read` skips the first field and clears the error for failed queries. Compare Settings > Tiling with `aeosctl windows` after a save failure.

- **The overview can lose the keyboard selection.** Open the overview and press an arrow key before the workspace query returns. `WorkspaceOverview.refresh` runs again when the monitor list arrives and resets the selection to the last focused window or active workspace. Check which window Enter selects.

- **A timed-out command can still change workspaces.** Delay the window manager for more than five seconds in a test. `wm::request` stops waiting for the reply, but the posted command stays queued. Retrying a layout change can cycle twice.

- **Workspaces can stop if Windows returns no displays at startup.** Start with no saved workspaces and simulate an empty display list. `Manager::read_displays` leaves the list empty, but `current_monitor` falls back to index 0. Cycling the layout before the next display update can panic in `Workspaces::cycle_layout` and stop the window manager.

- **An unchanged percentage can alter a saved split.** With `tiling.ratio` set to `0.456`, Settings > Tiling shows 46. Finishing the edit without typing saved `0.46` in offscreen Qt. `TilingSettings.qml` compares the rounded percentage with the original fraction.

## Shortcuts

- **An unrelated window can take focus after an app shortcut.** With an app already focused, use its shortcut to reuse that window. Open another app within five seconds. Windows reports no focus change, so Aeos can focus the new window. Switching focus to an existing window now clears the pending request.

- **An older shortcut list can replace a newer one.** Run a settings reload while changing an optional shortcut. `keys::set_feature` copies the bindings, releases the lock, and calls `use_bindings` later. A reload can finish between those steps. Compare `aeosctl keys` with the saved bindings.

- **A slow shell command can discard a later window shortcut.** Delay a shell reply until `waku::TIMEOUT`, then press a workspace shortcut during the wait. In `keys::run_actions`, the cutoff drops every queued action pressed before the timeout ended, including ones the agent handles locally.

## Settings and Notifications

- **Restoring the wallpaper can leave sync enabled.** With a read-only settings fixture, offscreen Qt sent the restore request while `wallpaperSync` stayed on. `ThemeSync.stopWallpaperSync` ignores a failed save, and "Restore original" continues. The next shell start can replace the restored picture.

- **A failed settings reset can look like nothing happened.** Simulate a failed file deletion and a successful read. `Preferences.removeFile` reloads the old settings without reporting the deletion error. If PowerShell cannot start, there is no startup timeout either.

- **A missed notification check can clear pending pop-ups.** Queue two notifications, then simulate a listener timeout. `ToastWindow.qml` clears `managedApps`, and `notifications.js` drops the queue. The next successful check treats those IDs as history. Check the bell for messages that never appeared as pop-ups.

- **The calendar can keep yesterday highlighted.** Leave Central Command open on Calendar across midnight. `CalendarPage.qml` supplies `new Date()` once, and `MonthGrid.showDay` refreshes it when the page opens or the selection changes. Compare the highlight with the bar clock.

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

## Optional Agent Elevation

Consider starting the agent with normal user permissions and offering "Restart as administrator" and "Always run as administrator", as [PowerToys does](https://learn.microsoft.com/en-us/windows/powertoys/administrator). This would limit how long Aeos runs with administrator rights. Setup currently registers the agent at the highest run level, and `pipe::serve` exits without elevation.

- **Elevated apps.** Windows restricts [simulated input](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) and [window messages](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew) sent to higher-privilege apps. Remaps, Super+drag resizing, and closing an elevated window can fail. Test tiling, pinning, workspace switching, and the recovery shortcut with an elevated app in focus.
- **Windows changes.** Installation would still need administrator rights. Machine-wide policies, restore points, and automatic sign-in would need an elevation prompt or an elevated agent. Keep the fixed catalog of allowed changes and the agent's Windows password prompt. Keep app launches in the normal shell.
- **Storage and recovery.** The agent records workspace assignments, hidden windows, pins, and Windows changes beside the executable in `%ProgramFiles%\aeos`. A normal agent needs writable storage for its own state. Keep privileged recovery records protected and separate.
- **Switching modes.** Require administrator approval to change the elevated sign-in task. Before restarting, restore hidden windows and release pins or verify the next agent can recover them. Test upgrades, uninstall, and offline recovery with changes recorded in both modes.
