# Changelog

## 1.1.0-beta.2

Aeos now tells you what's happening while it recovers from a crash or freeze.

### New Features

- Added a pop-up that appears whenever Aeos recovers from a crash or freeze, or returns you to Windows. It names what stopped, shows the progress, and tells you when your desktop is ready.
- The recovery pop-up follows your theme and font. It also appears during Do Not Disturb and when Aeos notification pop-ups are disabled.
- If part of your desktop still isn't back after a restart, Aeos now offers "Retry", "Return to Windows", and "View Logs".

### Fixes

- Improved the wording of the recovery window.
- Fixed an issue where the recovery window could blame the Aeos supervisor after you pressed <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Backspace</kbd>.
- Aeos no longer shows an "Agent unavailable" alert while it's already restarting the agent.

## 1.1.0-beta.1

Aeos can now recover from crashes and return you to Windows without signing out. Beta 1 also fixes issues with multiple monitors, notifications, and workspace switching.

### New Features

- Implemented a new recovery system so agent, shell, and other crashes or freezes don't leave your system in a broken or half-working state.
- Aeos can now restart `explorer.exe` after a crash if Windows fails to recover it.
- <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Backspace</kbd> now returns you to Windows and lets you restart Aeos without signing out.
- Added a `recover` option to the `aeos-shell.exe` program for easy manual recovery via the CLI.
- Added `aeos-shell.exe start` to start Aeos again without signing out. Both `start` and `recover` exit with 0 on success and 1 on failure.
- In `aeosctl keys diagnose --json` and `aeosctl keys stop-diagnostics --json`, `shellStarted` now reports whether the shell is running without a load error. Before, it reported whether the shell started at sign-in.
- Beta names in JSON now include the version number, such as "1.1.0 Beta 1" instead of "Beta 1". This affects `version` in `aeosctl status --json` and `display` in `aeosctl update` commands with `--json`.

### Fixes

- Settings, setup, and `aeosctl status` now correctly include the version number in beta releases.
- Improved "Detailed" level logs to show how long workspace switches and focus changes take.
- Fixed an issue that could leave windows hidden and the taskbar on auto-hide after recovery if Explorer or the Aeos shell had stopped.
- Improved how Aeos handles notifications.
- Windows notification banners now return immediately when the Aeos shell closes or crashes.
- Fixed an issue that could delay workspace switches by several seconds while a fullscreen app was loading.
- Fixed a bug where the network pop-up could show the incorrect local IP address if the active network was disconnected.
- Fixed an issue that could leave floating windows on the primary monitor after another monitor reconnects.
- Fixed an issue that could briefly show two bars on the primary monitor after another monitor disconnects.

## 1.0.0

The first stable release of Aeos is here!

Aeos is a desktop shell for Windows 11, built on [waku](https://github.com/JanDeDobbeleer/waku).

Read [INSTALL.md](https://github.com/aileks/aeos/blob/main/INSTALL.md) before you install it.

### How It Works

- The shell draws everything you see, such as the bar, the launcher, and Central Command.
- The agent runs in the background, handling shortcuts, arranging windows, and changing Windows settings from a fixed list that you opt into.
- Use the command-line tool, `aeosctl`, to check Aeos's status, change Windows settings, or update Aeos via a terminal.

### Key Features

- **Bar:** See your workspaces, running apps, media, weather, tray icons, and the clock via clickable bar widgets. Choose and arrange the widgets in Settings > Bar.
- **Tiling:** Give each workspace its own layout: Main + Stack, BSP, Monocle, Columns, or Float. Window rules in Settings > Tiling can float an app, leave it alone, or send it to a workspace.
- **Launcher:** Press <kbd>Mod</kbd>+<kbd>D</kbd> to find apps and Steam games, do math, or run a command. Mod is set through the installer or in Settings > Keys.
- **Central Command:** Use the dashboard, tasks, a calendar with day notes, a focus timer, and Settings, all in one window.
- **Themes:** Choose from ten themes with matching wallpapers, or make your own colors. Windows' accent color, title bars, and wallpaper can follow along.
- **Shortcuts:** Change them, or add your own for apps and commands, in Settings > Keys. See the [defaults](https://github.com/aileks/aeos/blob/main/docs/KEYS.md).
- **Panels:** Use Aeos for <kbd>Alt</kbd>+<kbd>Tab</kbd>, the <kbd>Win</kbd>+<kbd>Tab</kbd> workspace overview, and notification pop-ups. Enable these through the installer or in Settings > Windows.
- **Windows settings:** Remap keys, turn off ads and AI features, tighten privacy, and more. Enable these changes during installation or in Settings > Windows.

### Troubleshooting

See [Undoing Changes](https://github.com/aileks/aeos/blob/main/INSTALL.md#undoing-changes) for recovery steps and how to uninstall.

### Changes Since the RC

#### New Features

- Added a searchable keyboard shortcut list. Access it via the Power User menu (<kbd>Win</kbd>+<kbd>X</kbd> by default with Aeos Panels enabled) or by pressing <kbd>Win</kbd>+<kbd>Shift</kbd>+<kbd>/</kbd>.
- Added a Logs page in Settings for more control over local logging for troubleshooting, issue reporting, etc.

#### Fixes

- Setup now properly offers to restart your PC when it finishes.
- "Reset all" and "Revert all" now show a warning before they run.
- Improved the note saving process from the Calendar widget.
- The shell now detects agent disconnects without repeatedly starting background programs.
- Fixed a bug where checking many custom shortcuts prevented keyboard input during validation.
- Improved the speed of checking for an update when no update is available.
- Fixed a bug where changing channels during startup could show an update from the previous channel.
- Fixed a bug where update controls would disappear after an error and stay hidden despite retrying.
- Fixed a bug where checking for updates could delete unrelated files in the update folder.
- Fixed a bug where floating windows did not return to their current display when they left fullscreen or the display was disconnected.
- Workspaces now retry recovery if a window stops responding while the agent starts.
- Fixed a bug in Settings > Windows where all settings disappeared when only one was unavailable.
- Fixed a race condition when applying the selected theme's accent color to the Windows theme during installation.
- Fixed a bug where an unreadable accent color setting blocked recovery of other Windows settings.
- Fixed a bug where a failed wallpaper change over a slideshow could cause the shell to hang.
- "Revert all" in Settings > Windows now names settings it failed to restore.
- "Apply all" in Settings > Windows now lists the changes it skipped applying.
- Swapped the default layout switching keybinds to be more intuitive.
- Fixed a bug where <kbd>Alt</kbd>+<kbd>Tab</kbd> skipped your most recent window on an empty workspace.
- Fixed a bug where your own wallpaper was replaced at sign-in while "Sync wallpaper with theme" was enabled.
- Fixed a bug where Calendar could open on the previous day after midnight.
- Settings > Keys now warns you before you replace <kbd>Win</kbd>+<kbd>Q</kbd>, <kbd>Win</kbd>+<kbd>J</kbd>, <kbd>Win</kbd>+<kbd>Comma</kbd>, <kbd>Win</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd>, or <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>Q</kbd>.
- Removed "Revert all Windows changes" from the <kbd>Win</kbd>+<kbd>X</kbd> menu. Use "Revert all" in Settings > Windows.
- Added the Nerd Fonts license to the About page.
- Fixed a bug where a missing file on GitHub or a file another program had open could hide or discard a downloaded update.
- Settings > Updates offers "Download" again if the downloaded installer has changed.
- The "Beta" channel now also offers final releases, and "Nightly" also offers newer betas, RCs, and final releases. On the RC, switch to "Stable" to get 1.0.0.
- Turning off automatic installation now closes its open prompt.
- "At next sign-in" no longer appears when Aeos can't tell when you signed in. Choosing it reopened the prompt right away.
- Fixed a bug where growing one column could leave another with no width.
- <kbd>Mod</kbd>+<kbd>Minus</kbd> and <kbd>Mod</kbd>+<kbd>Equals</kbd> no longer change the Main + Stack split from Monocle or Float.
- Settings > Tiling now refuses exactly the title patterns that window rules can't use, and accepts ones such as `(?i)hello`.
- Settings > Keys asks for a shortcut again if you change the modifier before you choose "Replace".
- Fixed a bug where number settings read `1.000` or `1,000` incorrectly.
- Fixed a bug where completing a task could undo a newer change to it.
- Improved the speed of task management with a long list of tasks.
- Settings > Keys opens "Apps and Commands" faster with many custom actions.
- Fixed a bug where setup could incorrectly say it restored your previous version while the new one was still installed.
- Settings you change while an upgrade is running now stay if setup restores your previous version.
- Fixed a bug where a window restored while the agent was stopped failed to get retiled after restarting the agent.
- Fixed a bug where Aeos could keep showing pop-ups after Windows banners returned.
- "Restore original" now properly shows an error if the lock screen can't be restored.
- The installer no longer incorrectly applies certain Windows overrides when they were not selected.
- Fixed a bug where Central Command could open with its contents cut off.

## 1.0.0-rc

The 1.0.0 RC is here! The final bugs logged in the known issues list have been fixed, plus some quality of life changes.

### New Features

- Added the ability to click windows in the Alt+Tab switcher.
- Added a new About page in Settings.
- Windows now asks for administrator approval before Aeos changes a setting for all accounts.

### Fixes

- Rearranged the default bar widgets.
- Fixed an issue where windows would get lost or become permanently hidden when disconnecting monitors.
- Fixed a bug where "What's new" in the install prompt could fail to load release notes that Aeos had already downloaded.
- Fixed a bug where Aeos kept starting the updater over and over while setup was open.
- Fixed a bug where the "Automatic install" pop-up could open again right after you chose to install.
- Fixed a bug where Aeos could offer a failed update again without saying why it failed.
- Shortened the text in the install prompt.
- Fixed a bug where window shortcuts pressed while the shell was slow to respond were ignored.
- Fixed a bug where a shortcut could fail with "failed to write whole buffer".
- Fixed a bug where notification pop-ups that were still waiting could disappear.
- Fixed a bug where weather could stay empty for 30 minutes if your PC wasn't online yet. Aeos now tries again after a minute.
- Fixed a bug where the focus timer froze if it couldn't be saved.
- Fixed an issue where if an app had hidden a window it could stay hidden after you uninstalled Aeos.
- Fixed a bug where uninstall could get stuck if it was interrupted.
- Fixed a bug where a clean installation could skip some of your Windows choices if it was interrupted.
- Aeos now waits to install an update until an interrupted installation is finished.
- Fixed an issue where the autostart task would fail to launch on some setups.
- Fixed a bug where a damaged update reminder file stopped automatic updates without saying so.
- Fixed a bug where "Skip this version" could show the same update again if the choice couldn't be saved.
- Fixed a bug where trying a failed update again repeated the old "wasn't installed" message.
- Fixed a bug where "What's new" kept showing old notes when a newer update was found while it was open.
- Fixed a bug where one unknown setting in `settings.json` reset all settings and stopped them from saving.
- "Reset all" now says when it fails and also replaces a damaged settings file.
- Fixed a bug where "Restore original" could leave wallpaper sync on, so the restored wallpaper was replaced later.
- Fixed a bug where clicking into the "Main + Stack main area in percent" field could change a split without a new value.
- Fixed a bug where the calendar kept yesterday highlighted if it stayed open past midnight.
- Settings > Tiling now shows an error when Aeos can't save your workspaces or the agent doesn't answer.
- Fixed a bug where the workspace overview could drop the window you had just selected with the arrow keys.
- Fixed a bug where a workspace command that timed out could still run.
- Fixed a bug where an optional shortcut could bring back older shortcuts if you turned it on or off during a reload.
- Fixed the removal example in `aeosctl apply --help`.
- `aeosctl revert` now says "Nothing to restore." when Aeos hasn't changed the setting.
- Fixed a bug where turning on a theme sync option in setup or with `aeosctl apply` did nothing if the accent color was changed in Windows.
- Fixed a bug where losing power during an upgrade could damage the backup of your settings.
- Fixed a bug where uninstalling after an interrupted installation could leave waku or the font behind.
- Setup's message after a canceled upgrade now opens above the installer window.
- Aeos no longer says the agent is unavailable during an upgrade.
- Settings > Wallpaper now shows errors in the appropriate color.
- Fixed a bug where changing the theme or pressing "Apply" could leave the old wallpaper in place on an account that had never used virtual desktops.
- Fixed a bug where the accent color stopped following the theme if Windows was set to pick it automatically.
- The uninstaller now properly lists each step.
- "Restore original" and uninstalling now properly bring your original wallpaper back on every desktop.
- Fixed a bug where a silent installation could wait on a message about a leftover Aeos folder.
- Silent uninstall is now actually silent.
- Removed incorrect refusals by Aeos when setting a chosen wallpaper or restoring your original.
- "Restore original" and uninstall now set the default Windows 11 picture if your original wallpaper is gone.
- Restoring the lock screen now sets the default Windows 11 picture if your original one is gone.
- "Apply" and wallpaper sync now work if you use a slideshow or a different picture on each monitor.
- Fixed a bug where windows, layouts, and splits didn't return to a monitor after it reconnected.
- Switching to a workspace with many windows is faster.
- "Import my settings" now skips changes for all accounts that are no longer in effect. You can enable them again in Settings > Windows.
- Fixed a bug where Settings > Windows could wait forever for Windows, or show Recall as not installed after a failed check.
- Fixed a bug where a Windows setting could still change after Aeos said the request had failed.
- Uninstall now checks that hidden windows, notification banners, and automatic sign-in were restored before it deletes Aeos' records.

## 1.0.0-beta.8

Automatic updates are here! Beta 8 also adds Nightly builds and recovery from failed upgrades. It also fixes bugs in setup, tiling, workspace switching, and wallpaper sync.

### Automatic Updates

If you're on Beta 7 or earlier, download and run the Beta 8 installer from GitHub. Choose how to get future updates during setup or in Settings > Updates.

- "Disabled" is the default. Use "Check now" to look for updates yourself.
- "Download only" downloads updates in the background and tells you when they're ready to install.
- "Automatic install" downloads each update and asks before installing it. Choose "Install now", "Remind me later", or "Skip this version". The prompt waits while Do Not Disturb is on or a fullscreen app is active.

With automatic updates enabled, the "Beta" channel checks daily, weekly, or monthly for betas and release candidates. "Nightly" checks daily for the latest build from `main`. Switching channels never downgrades Aeos. When the first stable release is available, Aeos will ask once if you want to switch to "Stable".

Aeos checks the download against the signed list of installers. Windows asks for administrator rights before setup starts. Aeos restarts and keeps your settings.

### New Features

- "What's new" in Settings > Updates shows the release notes for the available update. If there's no update, it shows the notes for your installed version.
- If you skip an update, you can still install it from Settings > Updates.
- The "Aeos Nightly" release on GitHub tracks the latest successful build of `main`. Installing it switches you to the "Nightly" channel. These builds can have more bugs than betas.
- To update from a terminal, run `aeosctl update check`, `aeosctl update download`, and `aeosctl update install`. These commands share downloads with Settings.
- For manual upgrades, use the installer with `update` in its name. It's about 4 MB instead of 39 MB on x64. Setup tells you if you need the full installer.
- Updates from Settings and the terminal use the smaller installer whenever Aeos can reuse waku, the font, and the wallpapers.
- Setup now needs 500 MB of free space to back up Aeos before an upgrade. It keeps the backup until the new version starts.
- If an upgrade fails, setup restores your previous version and settings. If setup closes or your PC restarts partway through, Aeos tries to restore them at your next sign-in.
- After setup restores a previous version, Aeos won't try to install that update again on its own. Open Settings > Updates to see why it failed or choose "Try again".
- Setup now lists each step as it runs. Click "View log" on the last page to open the full log.
- If System Protection is off, setup and Settings > Windows now offer to turn it on so Aeos can create a restore point. Choose "No" during setup to skip the changes that affect all accounts.
- You can also turn on System Protection for your Windows drive with `aeosctl enable-system-protection`. It stays on after you uninstall Aeos.

### Fixes

- Fixed a bug where resizing a BSP tile could make new windows open in narrow columns. Splits now alternate between side by side and stacked, even after you resize a tile or close a window.
- Fixed a bug where a fullscreen app could keep keyboard focus after you switched to another workspace.
- The bar now highlights the new workspace as soon as you switch.
- Fixed a bug where window management could stop if Windows reported no displays at startup.
- Fixed a bug where saving custom window rules could make Aeos tile File Explorer progress windows and prompts such as "File In Use".
- Fixed a bug where bar pop-ups could flash or appear to open twice when you reopened them.
- The power menu, window switcher, workspace overview, and volume and brightness pop-up now have the same border as the launcher.
- Fixed a bug where Aeos couldn't set the wallpaper on a new Windows account or replace a solid color with a picture. "Restore original" now brings back the solid color too.
- Fixed a bug where Aeos could report different wallpapers on your virtual desktops even when only one desktop was open.
- If Aeos can't save the original lock screen setting, it now applies the wallpaper and leaves the lock screen alone. Settings > Wallpaper explains why.
- In Settings > Wallpaper, the section headings now use the regular text color. Removed the note below "Apply".
- Settings and `aeosctl status` now show the same short version name as setup, such as "Beta 8".
- `aeosctl` now checks that it's talking to the Aeos agent before sending a command.
- Fixed a bug where the agent and `aeosctl` could accept messages larger than their size limits.
- If an installation or upgrade fails, the last page of setup now explains why.
- Fixed a bug where one failed Windows option could undo a new installation. Setup now lists which options failed and why. You can retry them in Settings > Windows.
- Fixed a bug where files left behind by a failed installation could prevent you from running setup again.
- Fixed a bug where setup could report success after a step failed because it read an earlier step's result.
- You can no longer run two copies of setup at once.
- When you choose "Clean installation" during an upgrade, setup now waits for the new version to start before changing Windows settings.
- Fixed a bug where a second upgrade could overwrite the backup of a shell file you edited.
- Fixed a bug where setup could delete folders named `aeos.new` or `aeos.old` that it didn't create.
- Fixed a bug where uninstalling without keeping your settings could delete your own files with names like `settings-personal.bak`.
- Fixed a bug where uninstalling Aeos could remove another waku setup's startup task if the folder names were similar.

## 1.0.0-beta.7

This update adds BSP window controls, automatic workspace recovery, wind direction, and readable `aeosctl` output. It also improves performance, settings, wallpaper sync, and setup.

### New Features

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

### Fixes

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

## 1.0.0-beta.6

Aeos Beta 6 is a massive bugfix release that fixes bugs across setup and uninstall, window recovery, tiling, shortcuts, notifications, and Aeos Settings.

### Fixes

- Importing your settings when reinstalling Aeos no longer removes apps such as Copilot a second time. You can still remove them in Settings > Windows.
- Upgrades now check the installation record before stopping Aeos or replacing any files.
- If a reinstall with new settings fails, setup now restores your previous preferences.
- Choosing Float during setup no longer rearranges your open windows.
- Uninstalling now stops if the installation owner record is missing and keeps its recovery records so you can try again.
- Uninstalling now reports a failed lock screen restore and lets you try again.
- Fixed a bug where uninstall could not be retried after the agent failed to stop.
- The uninstall prompt now properly lists wallpaper and lock screen changes.
- Aeos no longer starts a program from your user folder with administrator rights.
- Windows banners now return within 20 seconds even while Aeos is removing apps or creating a restore point.
- Pop-ups waiting in the queue now show the latest notification text.
- Fixed a bug where reverting focus delay could overwrite a value you later chose in Windows.
- Aeos can now restore your original accent color after an interrupted change.
- Fixed a bug where a damaged record of this account's Windows changes stopped Aeos from turning automatic sign-in back off.
- Fixed a bug where a damaged record of all-accounts Windows changes stopped Aeos from restoring your notification banners.
- Fixed a bug where turning on "Sync lock screen with wallpaper" while a wallpaper was being applied could change the lock screen without a way to restore it.
- Wallpaper recovery now keeps its record until every virtual desktop shows the original wallpaper again.
- "Restore original" and "Revert all" now turn off wallpaper sync, so the original wallpaper stays after a restart.
- "Apply all" in Aeos Panels no longer turns on hidden <kbd>Win</kbd> shortcuts while another modifier is selected.
- "Apply all" in Keyboard Remaps now keeps Caps Lock as Ctrl if it was previously set.
- Settings > Windows now refreshes after "Apply all" or "Revert all" partly fails.
- Decluttered the "Sign In" tab in Settings > Windows.
- Floating windows now use the native Windows always-on-top functionality.
- Fixed a bug where switching a workspace from Columns to BSP could push windows off-screen.
- A workspace's main area size now also resets when its last tile becomes floating.
- Fullscreening an app via the hotkey (default is <kbd>Mod</kbd>+<kbd>F</kbd>) no longer pins a maximized window above other apps without resizing it.
- Window recovery and the emergency shortcut (<kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Backspace</kbd>) now return fullscreen windows to their previous size or tile.
- Sending a floating window to another monitor now moves it to that screen.
- Failed workspace switches and window moves now show an error.
- A custom command that opens no window no longer gives focus to the next window that opens.
- Fixed a bug where adding an app or command while the agent was unavailable could turn off custom shortcuts.
- Deleting a command now cancels its pending shortcut confirmation.
- Shortcut search now finds optional panel shortcuts and key remaps.
- Long shortcuts no longer overlap the "Change", "Clear", and "Reset" buttons in narrow windows.
- "Delete" buttons in Apps and Commands now line up with the other shortcut buttons.
- Settings now warns before a shortcut replaces <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>Tab</kbd>, <kbd>Win</kbd>+number keys, or <kbd>Win</kbd>+arrow keys.
- Fixed a bug where turning off the Caps Lock remap while holding the key left Ctrl pressed.
- Caps Lock remapped to Escape now cancels the window switcher.
- Fixed a bug where Aeos could show rounded corners after sign-in even with "Square window corners" enabled.
- The Settings sidebar now scrolls, so "Reset all" and the version stay reachable at minimum height.
- The <kbd>Win</kbd>+<kbd>X</kbd> menu now scrolls on short screens.
- Fixed a bug where the <kbd>Win</kbd>+<kbd>X</kbd> menu could get hidden indefinitely.
- The start and end of the bar now scroll separately when there isn't room for every widget.
- Right-clicking a tray icon now keeps the tray flyout open while its menu is shown.
- Fixed a bug where deleted tasks, notes, or timer files came back with old entries after the next save.
- The timer now shows the correct session count after decreasing the number of sessions before a long break.
- The color editor now shows the latest accent after you save a custom theme.
- "Save as custom theme" now refuses a name that another theme already uses.
- Fixed a bug where a trial shell and the installed shell saving at the same moment could lose one of the edits.

## 1.0.0-beta.5

Aeos Beta 5 adds more tiling and customization options, improves setup, and fixes bugs in window recovery, shortcuts, and Windows settings.

### New Features

- The installer now asks for a default tiling layout.
- The Settings page now shows the Aeos version at the bottom of the sidebar.
- Central Command now shows the Aeos icon in its title bar.
- Central Command uses the full window width and has larger tab and Home card titles.
- You can now drag to reorder bar widgets and Home cards in Central Command.
- Font size is now adjustable in Settings > Look.
- Aeos now uses Windows 11 corner sizes. Square window corners now also apply to Aeos.
- Renamed the Default layout to Main + Stack. The main area percentage setting now applies only to this layout.
- You can now resize every edge between tiles in Main + Stack, BSP, and Columns with the mouse. Resize shortcuts also work in Columns.
- A workspace's main area size now resets once its last tiled window closes or moves away, and after every sign-in.
- Upgrades now update waku if Aeos installed it. Otherwise, setup offers the download page when a different version is needed.
- Uninstall now lists the Windows changes Aeos made and lets you choose separately whether to keep those changes and your preferences.
- Reinstalling now offers to keep your earlier preferences and reapply the Windows changes you kept, or start with new settings.

### Fixes

- New installs now start the shell right away.
- Shortcuts using <kbd>Win</kbd> as the modifier now work even when another app intercepts the key.
- Fixed a bug where tapping <kbd>Win</kbd> opened Start when Win was set as the modifier.
- Mod+drag now works in Central Command.
- Cleaned up titles and wording throughout Settings.
- Fixed a bug where apps launched with a keyboard shortcut did not get focus.
- With "Focus follows mouse" enabled, windows moving under a stationary cursor no longer steal focus.
- Fixed a bug where the agent would exit when a client failed to connect.
- Fixed a bug where the workspace list could disappear with hundreds of windows or long window titles.
- Clicking "Apply all" for AI or Web and Cloud changes now removes only apps listed in the confirmation.
- Fixed a bug where interrupted changes to Web Search and Windows mode could no longer be completed or undone.
- Aeos no longer records a failed Windows change when another app modifies the setting before it can be applied.
- Fixed a bug where turning off the classic right-click menu deleted registry values added by other apps.
- Running a trial shell alongside the installed shell no longer overwrites earlier changes to notes, tasks, or the timer.
- Rapid wallpaper or theme changes now apply the last selected wallpaper.
- Fixed a bug where wallpaper restoration could report success after an error.
- Failed wallpaper changes no longer cause Aeos to think the lock screen was changed.
- A tiled window switched to floating while fullscreen now returns to its previous size when exiting fullscreen.
- Fixed a bug where floating windows stayed on the wrong monitor when moved using keyboard shortcuts.
- The main tile now grows correctly when the first window in the layout is minimized.
- Window gaps now shrink automatically if there isn't enough room for every tile.
- Fixed a bug where shortcuts could launch the wrong app or command when the shortcut list changed.
- Settings now warns before a shortcut replaces Ctrl+Esc, Win+Minus, Win+Equals, or Win+Shift+Space.
- Adding an app or command with the same name as a built-in action no longer resets custom shortcuts.
- Resetting a shortcut now warns and prevents duplicates.
- Window rules now reject title patterns with lookaround or backreferences. Invalid rules no longer disable all tiling settings.
- Fixed a bug where theme sync overrode your Windows mode or accent color if you restored their original values in Windows.
- Win+Tab now opens the overview on the monitor that holds the focused window.
- Clicking a window in the workspace overview now switches to and focuses it.
- Uninstall now waits for the shell and agent to exit before deleting their files.
- Uninstall now continues restoring Windows settings if one restoration fails and lists the failures.
- Fixed a bug where windows made fullscreen by Aeos could stay on top after uninstall.
- During window recovery, Aeos now places restored windows behind the ones already visible.
- Fixed a bug where windows on hidden workspaces could stay hidden during an upgrade.
- Upgrades from a different Windows account are now blocked before files are replaced.

## 1.0.0-beta.4

Aeos Beta 4 adds a Float layout, focus follows mouse settings, a theme choice in the installer, and a tray flyout, and fixes Revert all and window recovery.

### New Features

- The installer now asks for a theme.
- The tray now opens as a flyout from a chevron, like the Windows 11 tray.
- The launcher and Win+X menu now have a border in the theme's colors.
- A new Float layout leaves windows where you put them, for using Aeos without tiling.
- Focus follows mouse now has an optional delay and can raise the focused window. Its settings are also in Settings > Tiling.

### Fixes

- Wallpaper sync chosen during setup now sets the theme's wallpaper when Aeos starts.
- Aeos now keeps hidden windows on the recovery list if Windows cannot confirm their identity.
- Recovered windows now stay visible when you disconnect a monitor or Explorer restarts.
- Win+X now shows errors if "Revert all Windows changes" cannot recover windows or restore Windows settings.
- Revert all now correctly turns Snap at screen edges back on.
- Revert all no longer reports a failure after it correctly restores the accent color.
- Revert all now turns off wallpaper and lock screen sync, so the restored wallpaper stays.
- Installer setup no longer opens a PowerShell window.

## 1.0.0-beta.3

Aeos Beta 3 fixes installer recovery, workspace selection at sign-in, window placement, and reopening Central Command.

### Fixes

- Uninstall keeps Aeos and its recovery records if it cannot restore windows, notification banners, or automatic sign-in settings.
- Uninstall stops if the installation receipt is missing, damaged, or belongs to another installation.
- Fixed a bug where clean installation could silently fail to restore Windows settings.
- Tiled windows stay below the bar after sign-in even if Windows reports the entire screen as available.
- Each monitor starts on workspace 1 at sign-in. Restarting the agent during the same session keeps the active workspaces.
- Central Command reopens from the bar after you close it with the title bar button.

## 1.0.0-beta.2

Aeos Beta 2 adds optional notification pop-ups.

### New Features

- Choose Aeos notification pop-ups in the installer or Settings > Windows > Aeos Panels. Click a message to open it, or close it to dismiss it. Messages that time out stay in the bell menu.

### Fixes

- Aeos can now show app notifications even if you previously turned off their Windows banners.
- New messages can show a pop-up even when the app displays an older time.

## 1.0.0-beta

The first Aeos beta! A tiling desktop shell for Windows 11, built on [waku](https://github.com/JanDeDobbeleer/waku).

> [!WARNING]
> Aeos changes how Windows works. Read the [disclaimer](https://github.com/aileks/aeos#disclaimer) and the [known issues](https://github.com/aileks/aeos/blob/main/docs/KNOWN_ISSUES.md) before installing. Try it in a virtual machine first.

### New Features

- A bar replaces the Windows taskbar. It shows workspaces, the window title, media, the clock, weather, the tray, and CPU and memory.
- Windows tile on their own. Each monitor has nine workspaces and four layouts: Default, BSP, monocle, and columns.
- Mod+D opens the launcher. It finds apps, Steam games, and Start Menu shortcuts, does math, runs commands, and can start apps as admin.
- Central Command holds tasks, day notes, a timer, weather, and Settings.
- Quick settings, a notification popup, a clock popup, volume and brightness pop-ups, and a power menu.
- Alt+Tab and Win+Tab can open Aeos's own window switcher and workspace overview.
- Ten built-in themes, each with its own wallpaper. Dustveil is the default. You can also make your own colors.
- Every shortcut can be changed in Settings > Keys. The defaults are in [KEYS.md](https://github.com/aileks/aeos/blob/main/docs/KEYS.md).
- Optional Windows tweaks for keys, the mouse, windows, AI, ads, web and cloud, privacy, theme sync, and sign-in. All start off, and each can be undone.
- If something goes wrong, Win+Ctrl+Alt+Backspace turns off Aeos's shortcuts and tiling and brings hidden windows back.
