This update adds BSP window controls, automatic workspace recovery, wind direction, and readable `aeosctl` output. It also improves performance, settings, wallpaper sync, and setup.

## New Features

- In BSP, use <kbd>Mod</kbd>+<kbd>Shift</kbd>+<kbd>Arrow</kbd> to rearrange splits. You can move a window beside a stack or trade places with the whole stack.
- In BSP, <kbd>Mod</kbd>+<kbd>Minus</kbd> and <kbd>Mod</kbd>+<kbd>Equals</kbd> now shrink and grow the focused tile within its split. Aeos remembers your splits after a restart.
- BSP focus and swap shortcuts now visit the left or top half of each split first.

- The bar's media widget is wider. Titles that don't fit start scrolling after 0.6 seconds. Choose "Always" or "On hover" under "Media Scrolling" in Settings > Bar.
- The window title and media widgets now share the same maximum width.
- Weather now shows wind direction beside the speed. "NE" means the wind is blowing toward the northeast.
- If workspace switching fails, Aeos automatically retries and restores your window assignments without restarting the agent.
- `aeosctl` now prints plain text by default. Add `--json` to commands in scripts that read JSON.
- `aeosctl status` now shows whether the agent and shell are running and reports problems with shortcuts and workspaces.
- Use `aeosctl config` for the Windows settings previously listed by `aeosctl status`.

## Fixes

- Fixed a bug where BSP always split the last tile. New windows now split the last tile you focused.
- Fixed a bug where BSP could leave a window unplaced when many windows were open.
- Settings > Tiling still warns about removed layouts. `aeosctl windows --json` no longer includes `layoutNotice`.
- Aeos now ignores File Explorer progress windows by default when you copy, move, delete, or recycle files.
- Fixed a bug where certain settings wouldn't display until after a delay.
- Fixed a bug where a widget could appear more than once if the settings file listed it twice.
- Settings > Tiling now shows the percentage Main + Stack uses when a saved value falls outside the 10% to 90% range.
- Fixed a bug where Settings > Windows showed a blank list instead of "No matches" when only hidden settings matched a search.
- The launcher loads large Steam libraries and searches long app lists faster.
- The launcher now checks for Start Menu shortcuts that waku misses at most once every five minutes. Reopen the launcher after that interval to see new shortcuts.
- Switching days in the calendar is faster with a long task list.
- Checking for new notification pop-ups is faster with a long notification history.
- Notification banners now have a border to differentiate them a bit better in the UI.
- Hover pop-ups now follow the "Square window corners" setting.
- Fixed a bug where themed title bars could leave a solid band of color behind tabs and search boxes in apps such as Notepad and Task Manager.
- Bar pop-ups now stay open when focus moves to another window. Click outside the pop-up or press <kbd>Esc</kbd> to close it.
- Trial shells now use temporary storage so developers can test changes without affecting their installed settings or data.
- Fixed a bug where window management wouldn't start after a monitor with a corrupted workspace list was disconnected.
- Fixed a bug where closing or hiding one window could disable workspace switching for every app.
- Switching workspaces now requires fewer disk writes when several windows are open.
- Fixed a bug where an upgrade could forget which workspace you had just moved a window to.
- Windows recovered during an upgrade or uninstall now stay behind the windows already on screen.
- Fixed a bug where using a shortcut to bring an existing window to the front could give focus to the next unrelated window you opened.
- Starting a second shortcut recording no longer cancels the first.
- Fixed a bug where the shortcut prompt stayed open if the recorder couldn't start.
- Settings now reports when Aeos can't start checking a new modifier key.
- Fixed a bug where Aeos could hide the reason it disabled custom shortcuts at startup.
- Aeos now keeps your current shortcuts and tiling settings if it can't read the settings file during a reload.
- Fixed a bug where changing two settings in quick succession could undo the first change.
- Settings now shows save errors beside the affected control and keeps unsaved drafts of tiling rules and custom commands.
- Fixed a bug where custom theme names that differed only in capitalization could block an upgrade or settings import. "Save as custom theme" now ignores capitalization when checking for duplicate names.
- Fixed a bug where switching between themes with the same colors could leave the previous theme's wallpaper in place.
- Aeos now skips wallpaper sync if it can't read the wallpaper on any one of your virtual desktops.
- Fixed a bug where "Revert all" could turn off wallpaper sync even when the request never reached the agent.
- Fixed a bug where a slow wallpaper change could prevent Aeos from restoring your original lock screen.
- Aeos now syncs the lock screen only if it can restore your original picture or Windows Spotlight.
- Fixed a bug where Aeos could remove your Windows Spotlight setting if it couldn't read it during sync.
- After applying a wallpaper with lock screen sync enabled, Aeos now prompts you to check the result in Windows Settings.
- Upgrades now keep files you added to the shell folder and back up modified files in `%LOCALAPPDATA%\aeos\shell-backup`.
- Fixed a bug where a failed first install could leave files behind that blocked the next attempt.
- Setup now allows more time for Windows to create a restore point or remove apps.
- Fixed a bug where an interruption while saving the installation record could block upgrades or uninstall.
- Fixed a bug where an interrupted uninstall could fail again on retry.
- Keeping your wallpaper during uninstall now keeps the image file too.
- Fixed a bug where uninstalling Aeos could delete unrelated files whose names started with `waku.log`.
- Deleting preferences during uninstall now also removes leftover settings backups and temporary copies.
- Local installer builds now exclude stray wallpapers left over from earlier builds.
