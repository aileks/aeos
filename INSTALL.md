# Install

- [Disclaimer](#disclaimer): what Aeos changes in Windows, and the risks
- [Installing](#installing)
- [Upgrades](#upgrades): new versions, automatic updates, and `aeosctl update`
- [Undoing Changes](#undoing-changes): recovery and uninstall

To run Aeos from a clone or build the installers, see [Development](docs/DEVELOPMENT.md).

## Disclaimer

> [!CAUTION]
> Aeos changes how Windows works. It replaces parts of the desktop, runs a helper with administrator rights, and can change system settings, remove built-in apps, and create System Restore points. Code injection and replacing Explorer are planned for after 1.0. Read this section before installing. Use Aeos at your own risk.

This guide covers the latest code, so your version can differ. Check the [changelog](CHANGELOG.md) for the features and fixes in each release.

### Default Changes

These happen as part of a normal install:

- The Windows taskbar is hidden, and the Aeos bar reserves its own space at the edge of the screen. waku, the engine Aeos runs on, does this and restores the taskbar when it exits.
- The agent tiles windows and gives each monitor nine workspaces. It hides the windows of workspaces that aren't shown with an undocumented Windows interface, the one Explorer uses for virtual desktops. It records each window before hiding it. Windows' own virtual desktops are left alone.
- When floating windows share a workspace with visible tiles, the agent turns on Always on Top for the floating windows. They stay pinned when focus changes and can cover other apps and their dialogs. Fullscreen apps take precedence on their monitor. Switching to the Float layout or minimizing the last tile removes the agent's pins on that workspace. Recovery removes only pins the agent set.
- waku and Iosevka NF are installed, and Aeos starts when you sign in. If the shell or the helper program below stops, freezes, or doesn't start, Aeos restarts it silently. After two restarts without 60 healthy seconds in between, Aeos closes and returns to Windows until you start it again or sign in again. A window says what failed. If Explorer stops, Aeos starts it again, and the bar disappears for a moment. An upgrade updates waku if Aeos installed it. During an upgrade, a temporary scheduled task with administrator rights can [restore the previous version](#upgrades) at sign-in. Aeos keeps [logs](#logs) on your PC, and you can disable them.
- A helper program runs with administrator rights. It is installed in `%ProgramFiles%\aeos` and started at every sign-in by a scheduled task, without a UAC prompt. It applies and undoes the changes Aeos makes to Windows. Another task, "Aeos shell", starts `aeos-shell.exe` at sign-in without administrator rights. It starts and watches the shell. The "Aeos desktop" task starts Explorer during recovery if `aeos-shell.exe` can't.
- The agent watches all keyboard input to provide Aeos's shortcuts, listed in [docs/KEYS.md](docs/KEYS.md). If you choose Win as the modifier, tapping the Windows key alone no longer opens Start. Ctrl+Esc still opens Start.
- Windows shows app banners by default. The Aeos bell reads Windows notification history.
- The default changes affect your account only. Some optional changes affect every account on the PC. Setup makes the ones you pick there. After that, Windows asks for administrator approval before Aeos makes one. Undoing a change never asks. The agent creates a System Restore point before the first of those. If System Protection is off, setup and Settings ask before turning it on for your Windows drive. If you say no, Aeos skips those changes. Silent setup never turns it on. Aeos never turns System Protection off again, because that deletes your restore points.

### Wallpaper and Weather

In Settings > Wallpaper, "Apply" sets an image on every virtual desktop. With wallpaper sync enabled, switching themes applies the new theme's wallpaper even if the colors match. Both replace whatever your desktops show, even if you changed the wallpaper in Windows. After that, a picture you choose yourself stays until you switch themes. Before its first change, Aeos saves the current desktop's picture or solid color. "Restore original" puts that on every desktop, so if they had different pictures, you have to set the others again yourself. If you used a slideshow or a different picture on each monitor, or if the original picture is gone, it sets the default Windows 11 picture instead. Uninstall does the same unless you keep the Windows changes. Keep the original picture available for recovery.

"Sync lock screen with wallpaper" requires Windows Spotlight or a local picture Aeos can restore. Otherwise, Aeos changes only the wallpaper and leaves the lock screen alone. Keep the original picture available. If it's gone, restoring sets the default Windows 11 picture. Windows applies the lock screen separately. After sync, use "Lock screen settings" to check the result in Windows Settings.

Weather is off until you choose a location. Submitting a search sends the city or postal code to Open-Meteo. Forecasts use the selected coordinates every 30 minutes, or sooner after a failed request. Clear the location to stop them.

### Updates

Automatic updates are disabled unless you choose them in the installer or in Settings > Updates. Aeos contacts GitHub on the schedule you choose, and when you check, download, or read release notes yourself. GitHub sees your IP address, as it does when you visit its website. Aeos sends no other information about you or your PC. Downloads and update records stay in `%LOCALAPPDATA%\aeos\update` until the update is installed or you uninstall Aeos.

Aeos checks that an update is signed with its own key and that the installer matches before it starts setup. The administrator prompt still shows an unknown publisher, because the installers aren't signed with a Windows certificate.

### Logs

The shell and the agent write their logs to `%LOCALAPPDATA%\aeos\logs`. Each uses up to 20 MiB with its old copies. Aeos never sends them anywhere.

| Level | What the logs hold |
| --- | --- |
| Disabled | Nothing new. Earlier logs stay until you delete them. |
| Basic | When Aeos, its shortcuts, and its workspaces start, pause, or fail. Your Windows version, screen layout, and the Windows settings Aeos changed. The names of apps with tray icons. This is the default. |
| Detailed | Also every request to the agent, the Aeos shortcuts you use, and when windows open, close, or move to another workspace, with their program names and window classes. It records how long workspace switches and their focus requests take. If a window rule or custom shortcut can't be used, it can name that too. |

No level records window titles, anything else you type, passwords, or notifications. Both can hold file paths, which include your Windows user name.

Change the level in Settings > Logs. The agent follows at once. The shell's log stops or starts when you next sign in, because waku reads that choice only when it starts. If Aeos can't change the startup task, click "Retry" to apply the saved choice.

For a bug report, use "Save logs" there or run `& "$env:ProgramFiles\aeos\aeosctl.exe" logs` in PowerShell. The zip in Downloads includes `agent.log`, `shell.log`, `waku.log`, and up to three older copies of each. It also includes a status report, build and update details, and available setup logs. Setup logs list the options you chose. Look through the files before you share them.

### Optional Tweaks

Optional changes start unchecked on a new install. [Upgrades](#upgrades) keep your choices by default. The first ten groups are in the installer and Settings > Windows. Automatic sign-in requires a separate step in Settings. Changes marked "all accounts" affect everyone who uses the PC.

In Settings > Windows, "Apply all" lists any settings it skipped and why. It reports failed changes separately. "Revert all" tries every recorded change and names the settings it couldn't restore.

| Area | What Aeos can change |
| --- | --- |
| Keyboard remaps | Caps Lock sends Escape or acts as Ctrl; the Copilot key opens the launcher. |
| Mouse and pointer | Focus follows the mouse, with an optional delay and optional raising of the focused window. While Aeos moves windows under a still pointer, it pauses focus follows mouse in memory until the mouse moves again. Turn off mouse acceleration and the Sticky Keys and Filter Keys shortcut prompts. |
| Window behavior | Move and resize windows with the modifier key and a mouse drag, which makes the agent watch mouse input too. A tiled window floats when moved this way. This group also turns off Aero Shake, arranging at screen edges, the Snap Layouts flyout, the Snap bar, Snap Assist, and window minimize and restore animations. It limits Windows' own Alt+Tab to windows. |
| Aeos panels | Replace Windows banners with Aeos notification pop-ups. Use Aeos for Alt+Tab and, with Win as the modifier, Win+A, Win+N, Win+X, and Win+Tab. Show the full right-click menu. Planned: hide Windows' volume and brightness pop-up. |
| AI | Remove the Copilot app for your account; turn off Recall and remove its files and snapshots, for all accounts; turn off Click to Do, and AI in Paint, Notepad and Edge. Removals ask first. A removed app comes back only if Windows still has a copy, or from the Microsoft Store. |
| Ads and suggestions | Turn off Start recommendations, suggestions in Settings, setup reminders, Windows tips, and tips on the lock screen. |
| Web and cloud | Turn off web results in Search, Widgets and its news feed, and Edge's prompts and background running; remove Widgets for your account; stop OneDrive starting, or uninstall it. Uninstalling OneDrive can interrupt sync and access to files that are only online, and Aeos can't reinstall it. |
| Privacy | Set Windows' diagnostic data policy to its lowest level, and turn off tailored experiences, the advertising ID, feedback prompts, and activity history. |
| Theme sync | Match Windows mode, accent, focus borders, and title bars to the theme. Syncing the accent turns off Windows' automatic accent color, and restoring it turns that back on if it was on. Apps that draw their own title bars keep their own title bar colors. Square window corners, which also squares Aeos's own corners, or turn off transparency. Sync the wallpaper across desktops and optionally the lock screen. Restore original stops sync. Aeos normally leaves later Windows changes alone. It cannot compare lock screen pictures before restoring the original. If the agent stops, window frames keep their changes until those windows close. |
| Sign-in | Skip the lock screen on Pro, Education, and Enterprise (all accounts). Set up automatic sign-in for your current local account in Settings > Windows. |
| Code injection (after 1.0) | Load code into Explorer and other programs to hide title bars and change similar details. |
| Shell replacement (after 1.0) | Run Aeos instead of Explorer as your Windows shell. |

> [!NOTE]
> Some options may not be supported in Windows 11 Home.

In Settings > Windows > Aeos Panels, enable Aeos notification pop-ups to see messages below the bar. Keep Windows notifications and notification history on. Aeos turns off banners for registered apps and shows messages even from apps whose banners were already off. A new app's first banner can still come from Windows. Click to open, close to dismiss, or let a message time out to keep it in the bell.

The shell keeps one copy of `aeosctl.exe` running to detect agent disconnects. While pop-ups are enabled, the agent also uses this connection after each notification to confirm that the shell can still show them. Each of these checks also rereads the notification history.

The agent restores the previous banner settings when you disable the option, uninstall, use recovery, or lose notification access. If the shell closes or crashes, the agent restores them right away. If the shell stops responding, the agent notices at the next notification and restores them about 16 seconds later. Until then, messages appear only in Windows notification history. If the agent also stops, use the recovery steps below.

### Risks

> [!WARNING]
> - Windows updates can break changes. Some changes rely on undocumented Windows behavior. An update can make them stop working, or work differently.
> - Windows can stay hidden if the agent stops or cannot identify a window during recovery. Aeos keeps unresolved records so you can [retry recovery](#undoing-changes).
> - Removed apps may not come back exactly as they were. Reinstalling them from the Microsoft Store or with `winget` is usually possible, but not guaranteed.
> - The helper has administrator rights. It only accepts a fixed list of changes, but it is still a program running with full control of your PC. Other programs you run can ask it to change your own account's settings without a prompt.
> - Automatic sign-in lets anyone who turns on your PC use your account. Windows stores the password as an LSA secret. Administrators can recover it. Aeos leaves Windows Hello settings alone.
> - Code injection can crash programs and may be flagged by antivirus or anti-cheat software. Do not use it on a PC where a ban or a warning would be a problem.
> - Shell replacement turns off Explorer's desktop features. If Aeos fails to start, you need the recovery hotkey or Task Manager to get Explorer back.

### Before Installing

> [!TIP]
> - Try Aeos in a virtual machine first.
> - Back up your files. Aeos creates restore points, but a restore point is not a backup of your files.
> - Turn on System Protection for your Windows drive if you want your own restore point first. New Windows installations often have it off.
> - Turn on only the changes you understand. Every group is off by default.

## Installing

1. Download the installer for your PC from the [releases page](https://github.com/aileks/aeos/releases). Most PCs use x64. For a new installation, choose a file without `update` in its name.
2. Sign in to the administrator account that will use Aeos. If waku or wakukeys is running, close it.
3. Run the installer. Windows shows an unknown publisher because the installers aren't signed with a Windows certificate.

The shell starts when setup finishes. Setup lists each step while it runs. After a new or clean installation, the last page offers to restart your PC so that every change takes effect. Click "View log" on the last page to open the full log. It stays in your temporary folder as `Setup Log <date> #<number>.txt`.

Setup stops if it finds existing waku startup tasks, or if another program has a scheduled task with a name Aeos uses. If you installed a different waku version, setup stops and offers its download page.

If a Windows option you chose fails, setup finishes anyway and lists what failed and why. You can try it again in Settings > Windows. If the installation itself fails, setup undoes its changes, and you can run it again.

### Settings From an Earlier Installation

If `%LOCALAPPDATA%\aeos\settings.json` exists from an earlier installation, setup offers two choices:

- Import my settings keeps your preferences, skips the other setup choices, and reapplies the Windows changes you kept when you uninstalled. Import never removes apps again or changes settings for all accounts.
- Start with new settings replaces your earlier preferences with the new setup choices.

## Upgrades

Run the installer as the account that installed Aeos. Leave the agent and shell running so setup can read your current choices and restore wallpaper. Setup restarts both during the upgrade.

If you're editing a day note in Calendar, click "Save" before upgrading. Calendar also saves after two seconds without an edit. Switching dates keeps drafts, but restarting the shell loses any unsaved text.

Each release has two installers for x64 and two for ARM64. Files with `update` in their name are about 4 MB and only work on a PC that already has Aeos. They leave out waku, Iosevka NF, and the wallpapers. If your installed copies differ from the ones the new version needs, setup stops before it changes anything and asks you to use the full installer.

Before it changes anything, setup copies the installed version to `%ProgramFiles%\aeos\upgrade` and adds a temporary scheduled task named "Aeos recovery". This needs at least 500 MB of free space. Setup then installs the new version and checks that it starts. This also turns Aeos back on if you had returned to Windows. If a check fails, it retries for about 15 seconds. Setup deletes the backup and task after it finishes your Windows choices.

If setup closes or the PC restarts, recovery runs at your next sign-in or when you run the installer again, whichever comes first.

- Before the new version passes its startup checks, a failure or interruption restores the previous version, its waku version, your settings, and the startup tasks. Workspaces, tasks, notes, timer data, and the record of Windows changes stay.
- After the checks pass, recovery keeps the new version and finishes pending Windows changes. It asks again before removing any remaining apps or features. Choose No to skip those removals permanently.

If recovery fails, setup keeps the backup and tries again at the next sign-in. Check `%ProgramFiles%\aeos\setup.log` for the reason. If windows are missing, press Win+Ctrl+Alt+Backspace.

Upgrades keep files you added under `%LOCALAPPDATA%\Programs\aeos`. If you edited a bundled file or added a file that conflicts with the new version, check `%LOCALAPPDATA%\aeos\shell-backup` for your copy before making further changes. Later backups of the same file get a number, such as `shell.qml.2`.

- Keep my settings is the default. It skips the modifier, layout, font, theme, and Windows options. If your settings don't say how to update yet, setup asks. Silent upgrades always use this path and leave automatic updates disabled until you choose them.
- Clean installation resets all Aeos preferences, including the theme, shortcuts, and tiling rules. It keeps tasks, day notes, and timer data. You can choose the modifier, layout, font, theme, update, and Windows options again.

Clean installation starts with your current choices checked. It reads wallpaper and lock screen sync from your preferences. For other Windows options, it checks only changes Aeos recorded that are still in effect. If setup cannot read your choices, start the agent and try again or choose Keep my settings.

Uncheck an option to restore its original value where possible. New removals ask for confirmation. Restoring an app may require the Microsoft Store. Aeos cannot reinstall OneDrive. Changes outside the installer, including automatic sign-in, stay as they are. Setup makes these changes to Windows only after the new version works, so a failed upgrade never makes them. If some of them fail, setup lists what failed and why.

Versions through 1.0.0-rc turned off the Snap Layouts flyout, the Snap bar, Snap Assist, and window animations on every PC. Upgrades leave them off. Use Settings > Windows > Window Behavior to turn them back on.

Upgrades from the first version also remove the obsolete `keys.unavailable` setting, undo the Explorer shortcut changes, and remove `keys.conf` and its `wakukeys` task.

### Automatic Updates

Choose how to update in the installer or in Settings > Updates.

| Choice | What Aeos does |
| --- | --- |
| Disabled | Nothing by itself. You can still check, download, and install. |
| Download only | Checks and downloads updates, then shows a notification. You start the installation. |
| Automatic install | Checks and downloads updates, then asks before it installs one. Windows also asks for administrator rights. |

- Stable offers final releases. Beta also offers betas and RCs. Nightly also offers builds from `main` between releases and is always checked daily. Aeos picks the newest build your channel offers. A Nightly installer switches you to the Nightly channel.
- The RC and earlier betas get final releases only on Stable. Choose "Switch to Stable" when Aeos asks, or choose Stable in Settings > Updates. If Stable isn't listed, choose "Check now" first.
- After you change the channel, Aeos waits until that channel is newer than your build. It never offers an older build.
- "What's new" in Settings > Updates shows the changes in the available update, or in your installed version if there is none.
- You can delay an update, or skip one version. Skipped versions stay available in Settings > Updates.
- If the downloaded build changes while the prompt is open, Aeos asks you to confirm the replacement before setup starts.
- Pop-ups wait while Do Not Disturb or a fullscreen app is active.
- While recovery is pending, Aeos postpones installation and keeps the download. A notification and Settings > Updates explain how to finish setup.
- If setup restores your previous version, Aeos tells you and leaves that build alone. Settings > Updates shows the reason and lets you try again.
- Development builds and trials don't update.

### Updating With aeosctl

These commands work even when the shell and agent aren't running.

| Command | What it does |
| --- | --- |
| `aeosctl update check` | Looks for an update without downloading it. |
| `aeosctl update download` | Downloads and checks the newest update. It picks the update installer if it works on your PC, or the full installer. |
| `aeosctl update install` | Asks you to confirm, then starts setup with administrator rights. Aeos restarts and keeps your settings. |

`aeosctl` isn't on your PATH. In PowerShell, use the full path, such as `& "$env:ProgramFiles\aeos\aeosctl.exe" update check`. Add `--json` for scripts. A script also needs `--confirm` to install, and Windows still shows the administrator prompt.

The commands use the channel from Settings > Updates and share downloads with it. They work in every update mode and ignore skipped versions.

If setup restores your previous version, the next `update check` says why. If you installed waku yourself and an update needs another version, install that version first.

## Undoing Changes

- Aeos tries to show hidden windows and resume switching automatically after a workspace failure. Run `& "$env:ProgramFiles\aeos\aeosctl.exe" status` in PowerShell to check the agent and shell. Use `config` for Windows settings.
- For immediate recovery, press Win+Ctrl+Alt+Backspace. This closes the Aeos shell and turns off its shortcuts, tiling, workspaces, and pop-ups until you start Aeos again or sign in again. It starts Explorer if needed, shows hidden windows, and restores the taskbar and its auto-hide setting. Your apps stay open. A window then lets you choose "Restart Aeos", "Stay in Windows", or "View Logs". Closing it stays in Windows. If something doesn't come back, the window lists it and offers "Retry". You can also press the shortcut again.
- If the shortcut doesn't work, press Ctrl+Shift+Esc for Task Manager. Choose "Run new task" and enter `"%ProgramFiles%\aeos\aeos-shell.exe" recover`. This works even if the agent and shell have stopped.
- To start Aeos again without signing out, choose "Restart Aeos" in that window, or run `& "$env:ProgramFiles\aeos\aeos-shell.exe" start` in PowerShell.
- If `aeos-shell.exe` is missing or damaged, run `explorer.exe` from Task Manager. Then run `& "$env:ProgramFiles\aeos\aeosctl.exe" windows restore` in PowerShell. If the taskbar stays on auto-hide, turn that off in Windows Settings > Personalization > Taskbar.
- To bring windows back without undoing other Windows settings, run `& "$env:ProgramFiles\aeos\aeosctl.exe" windows restore` in PowerShell. This gathers windows on the visible workspaces and pauses switching until the agent restarts.
- To undo recorded changes as well, run `& "$env:ProgramFiles\aeos\aeosctl.exe" revert-all`. With the agent stopped, open PowerShell as administrator under the installing account and append `--offline`. Safe Mode recovery is untested.
- To use a restore point, open System Restore (`rstrui.exe`). Restoring system settings, the registry, and installed programs also undoes changes other programs made since that point.
- Uninstall lists the Windows changes Aeos made and asks whether to keep them, then whether to keep your settings. It always tries to show hidden windows, restore Windows notification banners, and undo Aeos automatic sign-in, including deleting its saved password. It tries every step even if one fails. If any step fails, Aeos stays installed and uninstall lists what failed, so you can retry. If an earlier return to Windows didn't finish, uninstall finishes it first.
- A silent uninstall (`/SILENT` or `/VERYSILENT`) asks nothing. It undoes the Windows changes and keeps your settings. If it fails, Aeos stays installed. Add `/LOG` to save the reason to a file.
- If an upgrade still needs to roll back, uninstall restores the previous version and asks you to uninstall again. After the startup checks pass, uninstall discards unfinished choices and asks about changes already made. You can retry an interrupted uninstall even if it already removed waku.
- Uninstall also stops if it cannot verify the installation receipt. Restore `%LOCALAPPDATA%\aeos\installation.json` from a backup of the same installation, then retry. Tasks, day notes, and timer state stay in `%LOCALAPPDATA%\aeos`, even if you delete your settings. If you keep the wallpaper, uninstall keeps its image file. Deleting preferences also removes temporary settings files and backups of your preferences. Uninstall always removes the logs.
- If the shell can't start at sign-in after two restarts, Aeos returns to Windows for that session.

> [!IMPORTANT]
> Undoing is best effort. If Windows, you, or another program change the same setting after Aeos does, Aeos may not be able to restore the original value. Reverting an app removal reinstalls the app where possible, but not its earlier settings or data.
