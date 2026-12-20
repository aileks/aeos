# Known Issues

Open reports still need investigation, reproduction, or installed verification. See the [Beta 6 release notes](release-notes/1.0.0-beta.6.md) for fixes included in that release.

Local reproductions use test data. Check installation, recovery, and Windows changes on a restorable desktop.

## Installation and Builds

- **Fullscreen borderless games can come to the front after uninstall or upgrade.** Leave a fullscreen game on a hidden workspace, then uninstall or upgrade. Aeos sends restored windows behind visible ones, but the game may raise itself when shown. Alt+Tab still switches away from it.

- **Upgrades delete files added to the installed shell.** Add a picture under `%LOCALAPPDATA%\Programs\aeos\wallpapers` and upgrade with settings kept. In a simulated upgrade, `Update-Shell` requested recursive removal of the whole folder before copying its replacement. It also replaces `modules\Aeos` without checking for local edits. A failed copy can leave the shell incomplete.

- **Keeping the wallpaper on uninstall can delete its source image.** Select a bundled wallpaper and keep Windows changes on uninstall. In a simulated uninstall, `Remove-Shell` skipped restoration but still requested deletion of the image because it matched the package. Check the source path even if Windows still shows a cached copy.

- **An interrupted uninstall can get stuck on retry.** Interrupt removal after `Finish-Removal` deletes the receipt but before setup clears `removed.txt` and `owner.txt`. The retry calls `Finish-Removal` again after the agent task is gone. In a local simulation, `Get-Receipt` rejected the missing receipt on that second call.

- **An interrupted receipt write can block recovery.** Simulate a write failure during an upgrade. `Save-Receipt` overwrites `installation.json` in place. A truncated file fails validation on the next upgrade or uninstall.

- **Theme names that differ only in case can block import or upgrade.** Save custom themes named `Ocean` and `ocean` and keep the settings. Qt accepted both names locally. Windows PowerShell rejected the same JSON as duplicate keys in the parser used by `Update-Settings`.

## Tasks, Notes, and Settings

- **Erased note text can return.** Type a letter in an empty day note and erase it before the first save. `CalendarPage` compares the empty text with the last saved note and skips the second edit. Replaying the queued changes locally saved the letter.

- **A stale task edit can restore a deleted task.** Edit a task in one shell, delete it in another, then save the edit. In a local replay, `Agenda.put` added the deleted task again. If the task still exists, a stale save can replace newer fields.

- **Closing the shell can lose pending saves.** Change a task, note, or timer while another shell holds the save lock, then exit before the lock is granted. `LocalStore.update` accepts the edit in memory. Only the later `SaveLock` reply triggers the write.

- **A bad file can leave editing enabled.** Load a valid notes file, then replace it with invalid JSON. `LocalStore.onLoaded` reports that saving is disabled but leaves `ready` true. The editor still accepts changes that the next failed read discards.

- **Two shells can overwrite unrelated settings.** Change the theme in one shell and a bar setting in another before either reloads the other save. `Preferences.change` writes the whole file from its cached overrides without rereading under a lock.

- **Settings write failures can be invisible.** Deny writes to a test settings folder and save a change. `Preferences.onSaveFailed` only logs a warning. The error shown in Central Command stays empty.

- **The shell and agent can disagree after a settings error.** Start with custom shortcuts, break the JSON, and reload the agent. `Preferences.accept` keeps the last valid settings. The agent's `read_file` treats unreadable or malformed JSON like a missing file and uses defaults.

- **A widget can appear more than once.** Put `"clock"` twice in `bar.start`. The Qt settings check accepted both entries. `Settings.widgets` passes both to the bar's repeater.

## Workspaces and Tiling

- **The bar can highlight the previous workspace after an app shortcut switches workspaces.** Open an app on one workspace, switch to another workspace, and press a shortcut set to launch the app. The existing window receives focus and Aeos switches to its workspace, but the bar still highlights the previous workspace.

- **Malformed saved workspaces can stop the window manager at startup.** Load nine workspaces on the primary monitor and ten on a disconnected monitor. A local Rust test reproduced an out-of-bounds panic. `set_displays` moves the tenth workspace before `retain` repairs the saved counts.

- **BSP can leave a window unplaced.** Arrange 22 tiles in a 1920 x 1080 work area with an 8 pixel gap and a 50% split. The last tile had zero width in a local Rust test. `fitted` stops reducing the gap at zero, and `platform::place` skips empty rectangles.

- **Saved focus history can contain repeated windows.** Load two valid windows with history `[1, 2, 1]`. A local Rust test found that `Workspaces::retain` kept all three entries. `dedup` removes only adjacent repeats, and the agent includes the result in its workspace report.

- **A saved split can differ from the applied split.** Set `tiling.ratio` to `0.01` in Main + Stack. Qt accepted 1% locally. The agent limits the ratio to 10% through 90%.

- **Saving a rule can overwrite a different rule.** Start editing the second of three rules. Delete the first rule in another shell, let the list reload, and save the edit. `TilingSettings` keeps the original index. In a local replay, `Settings.withRule` replaced the third rule and left two copies of the second.

## Shortcuts

- **An unrelated window can take focus after an app shortcut.** Use a shortcut for an app that reuses its existing window. Open another window within five seconds. `Manager::add` gives the first new managed window focus without checking which app started it.

- **Two shortcut recordings can cancel each other.** Start a second recording before pressing a key in the first. `keys::record` replaces the first sender. The disconnected first request then clears the second sender. Both can report that no key was pressed.

- **Startup can hide why custom shortcuts were rejected.** Start with an invalid shell action ID and a readable agent journal. `keys::reload` records the parsing error, but `set_feature` rebuilds the shortcuts without that error as each optional change loads.

- **The shortcut prompt can stay open if the recorder fails to start.** After the Keys page loads, simulate a missing `aeosctl.exe` and start recording. `KeysSettings` clears the prompt only on process exit. As noted in `AgentProcess`, a failed start can skip that signal.

## Themes and Wallpaper

- **Theme sync can paint a solid band behind title bar controls.** On the installed beta on Windows 11 x64, enable themed title bars and the focus border with Dustveil. Open Notepad and Task Manager. Screenshots show a `#171717` band behind the tabs and search box. The rest of each window keeps its own colors (`#202020` to `#2c2c2c`). The `#d6c99a` focus border appears along the top and, in Task Manager, the left edge. `DWMWA_CAPTION_COLOR` may be painting over app content. The cause is unconfirmed.

- **Changing themes can leave the previous wallpaper.** Enable wallpaper sync. Switch between two dark custom themes with different base wallpapers but identical accent, border, bar, and text colors. `ThemeSync` watches those four colors and light mode, so the switch alone does not trigger a request.

- **A partial wallpaper change can lose the original lock screen record.** On the first sync, simulate a successful lock screen change followed by a desktop wallpaper mismatch. `confirm_wallpaper` deletes the pending lock screen record based solely on the desktop image. Check whether Windows can apply the two changes separately.

- **Lock screen sync can start without a restorable picture.** With Spotlight off, simulate Windows returning a non-file image URI. `lock_screen::current` records an empty path. Restoration later rejects that same record, which can block uninstall with restoration selected.

- **An unreadable desktop setting can hide a different wallpaper.** Give a second virtual desktop a different picture and simulate a registry read error for that desktop. `desktops_agree` skips the failed read. Sync can then replace both images with only one original recorded.

- **A failed recovery request can turn off wallpaper sync.** Enable sync, stop the agent, and use "Revert all" while the CLI is still available. Both the Windows page and the power-user menu call `stopWallpaperSync` when the process exits, even if the agent never received the request.

## Performance

- **Planning many tiles repeatedly scans the same list.** Put 400 tiles on one visible workspace. `Workspaces::plan` searches from the first slot for each tile, up to 80,200 comparisons. A lookup by window ID could avoid those scans.

- **Notification refreshes repeatedly search the full history.** Enable pop-ups and leave a large history from managed apps. The five-second check calls `notifications.update` even when nothing changed. It searches the active notifications, queue, and previous IDs for each match. Indexing by ID would avoid repeated scans.

- **Large Steam libraries cause repeated copies and sorts.** Start the launcher with many Steam shortcuts. Each file load copies the growing table in `SteamGames.store` and invalidates the sorted games list. Batch the initial updates and measure startup time.

- **Optional shortcuts allocate memory in the keyboard hook.** Enable optional remaps and type ordinary text. On unmatched keys, `optional_action` builds a new shortcut list. The list changes only when the modifier or optional features change.
