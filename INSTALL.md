# Install

## Disclaimer

> [!CAUTION]
> Aeos changes how Windows works. It replaces parts of the desktop, runs a helper with administrator rights, and can change system settings, remove built-in apps, and create System Restore points. Code injection and replacing Explorer are planned for after 1.0. Read this section before installing. Use Aeos at your own risk.

This guide covers the current source tree. The latest installer can be older. Check the [changelog](CHANGELOG.md) for the features and fixes in each release.

### Default Changes

These happen as part of a normal install:

- The Windows taskbar is hidden, and the Aeos bar reserves its own space at the edge of the screen. waku, the engine Aeos runs on, does this and restores the taskbar when it exits.
- The agent tiles windows and gives each monitor nine workspaces. It hides the windows of workspaces that aren't shown with an undocumented Windows interface, the one Explorer uses for virtual desktops. It records each window before hiding it. Windows' own virtual desktops are left alone.
- When floating windows share a workspace with visible tiles, the agent turns on Always on Top for the floating windows. They stay pinned when focus changes and can cover other apps and their dialogs. Fullscreen apps take precedence on their monitor. Switching to the Float layout or minimizing the last tile removes the agent's pins on that workspace. Recovery removes only pins the agent set.
- waku and Iosevka NF are installed, and Aeos starts when you sign in. An upgrade updates waku if Aeos installed it. During an upgrade, a temporary scheduled task with administrator rights can [restore the previous version](#upgrades) at sign-in. The shell writes a diagnostics log to `%LOCALAPPDATA%\aeos\waku.log`, up to 20 MiB with its old copies. It holds your screen layout and Aeos's paths, but no window titles.
- A helper program runs with administrator rights. It is installed in `%ProgramFiles%\aeos` and started at every sign-in by a scheduled task, without a UAC prompt. If it crashes, Windows retries up to three times, one minute apart. It applies and undoes the changes Aeos makes to Windows.
- The agent turns off Snap Layouts, Snap Assist, and window minimize and restore animations. Some changes may need a new sign-in.
- The agent watches all keyboard input to provide Aeos's shortcuts, listed in [docs/KEYS.md](docs/KEYS.md). If you choose Win as the modifier, tapping the Windows key alone no longer opens Start. Ctrl+Esc still opens Start.
- Windows shows app banners by default. The Aeos bell reads Windows notification history.
- The default changes affect your account only. Some optional changes affect every account on the PC. The agent creates a System Restore point before the first of those. If System Protection is off, setup and Settings ask before turning it on for your Windows drive. If you say no, Aeos skips those changes. Silent setup never turns it on. Aeos never turns System Protection off again, because that deletes your restore points.

### Wallpaper and Weather

In Settings > Wallpaper, "Apply" sets an image on every virtual desktop. With wallpaper sync enabled, switching themes applies the new theme's wallpaper even if the colors match. Aeos skips sync if it can't read a desktop's wallpaper. All desktops must start with the same picture or a solid color. "Restore original" brings either one back. Keep the original picture available for recovery.

"Sync lock screen with wallpaper" requires Windows Spotlight or a local picture Aeos can restore. Otherwise, Aeos changes only the wallpaper and leaves the lock screen alone. Keep the original picture available. Windows applies the lock screen separately. After sync, use "Lock screen settings" to check the result in Windows Settings.

Weather is off until you choose a location. Submitting a search sends the city or postal code to Open-Meteo. Forecasts use the selected coordinates every 30 minutes. Clear the location to stop them.

### Updates

Automatic updates are disabled unless you choose them in the installer or in Settings > Updates. Aeos contacts GitHub on the schedule you choose, and when you check, download, or read release notes yourself. GitHub sees your IP address, as it does when you visit its website. Aeos sends no other information about you or your PC. Downloads and update records stay in `%LOCALAPPDATA%\aeos\update` until the update is installed or you uninstall Aeos.

Aeos checks that an update is signed with its own key and that the installer matches before it starts setup. The installers aren't signed with a Windows certificate, so the administrator prompt shows an unknown publisher.

### Optional Tweaks

Optional changes start unchecked on a new install. [Upgrades](#upgrades) keep your choices by default. The first ten groups are in the installer and Settings > Windows. Automatic sign-in requires a separate step in Settings. Changes marked "all accounts" affect everyone who uses the PC.

| Area | What Aeos can change |
| --- | --- |
| Keyboard remaps | Caps Lock sends Escape or acts as Ctrl; the Copilot key opens the launcher. |
| Mouse and pointer | Focus follows the mouse, with an optional delay and optional raising of the focused window. While Aeos moves windows under a still pointer, it pauses focus follows mouse in memory until the mouse moves again. Turn off mouse acceleration and the Sticky Keys and Filter Keys shortcut prompts. |
| Window behavior | Move and resize windows with the modifier key and a mouse drag, which makes the agent watch mouse input too. A tiled window floats when moved this way. This group also turns off Aero Shake and arranging at screen edges and limits Windows' own Alt+Tab to windows. |
| Aeos panels | Replace Windows banners with Aeos notification pop-ups. Use Aeos for Alt+Tab and, with Win as the modifier, Win+A, Win+N, Win+X, and Win+Tab. Show the full right-click menu after you sign in again. Planned: hide Windows' volume and brightness pop-up. |
| AI | Remove the Copilot app for your account; turn off Recall and remove its files and snapshots, for all accounts; turn off Click to Do, and AI in Paint, Notepad and Edge. Removals ask first. A removed app comes back only if Windows still has a copy, or from the Microsoft Store. |
| Ads and suggestions | Turn off Start recommendations, suggestions in Settings, setup reminders, Windows tips, and tips on the lock screen. |
| Web and cloud | Turn off web results in Search, Widgets and its news feed, and Edge's prompts and background running; remove Widgets for your account; stop OneDrive starting, or uninstall it. Uninstalling OneDrive can interrupt sync and access to files that are only online, and Aeos can't reinstall it. |
| Privacy | Set Windows' diagnostic data policy to its lowest level, and turn off tailored experiences, the advertising ID, feedback prompts, and activity history. |
| Theme sync | Match Windows mode, accent, focus borders, and title bars to the theme. Apps that draw their own title bars keep their own title bar colors. Square window corners, which also squares Aeos's own corners, or turn off transparency. Sync the wallpaper across desktops and optionally the lock screen. Restore original stops sync. Aeos normally leaves later Windows changes alone. It cannot compare lock screen pictures before restoring the original. If the agent stops, window frames keep their changes until those windows close. |
| Sign-in | Skip the lock screen on Pro, Education, and Enterprise (all accounts). Show your lock screen picture at sign-in. Set up automatic sign-in for your current local account in Settings > Windows. |
| Code injection (after 1.0) | Load code into Explorer and other programs to hide title bars and change similar details. |
| Shell replacement (after 1.0) | Run Aeos instead of Explorer as your Windows shell. |

> [!NOTE]
> Some options may not be supported in Windows 11 Home.

In Settings > Windows > Aeos Panels, enable Aeos notification pop-ups to see messages below the bar. Keep Windows notifications and notification history on. Aeos turns off banners for registered apps and shows messages even from apps whose banners were already off. A new app's first banner can still come from Windows. Click to open, close to dismiss, or let a message time out to keep it in the bell.

The agent restores the previous banner settings when you disable the option, uninstall, use recovery, or lose notification access. If the shell stops responding, restoration can take up to 20 seconds while the agent is running. If the agent also stops, use the recovery steps below.

### Risks

> [!WARNING]
> - Windows updates can break changes. Some changes rely on undocumented Windows behavior. An update can make them stop working, or work differently.
> - Windows can stay hidden if the agent stops or cannot identify a window during recovery. Aeos keeps unresolved records so you can [retry recovery](#undoing-changes).
> - Removed apps may not come back exactly as they were. Reinstalling them from the Microsoft Store or with `winget` is usually possible, but not guaranteed.
> - The helper has administrator rights. It only accepts a fixed list of changes, but it is still a program running with full control of your PC.
> - Automatic sign-in lets anyone who turns on your PC use your account. Windows stores the password as an LSA secret. Administrators can recover it. Aeos leaves Windows Hello settings alone.
> - Code injection can crash programs and may be flagged by antivirus or anti-cheat software. Do not use it on a PC where a ban or a warning would be a problem.
> - Shell replacement turns off Explorer's desktop features. If Aeos fails to start, you need the recovery hotkey or Task Manager to get Explorer back.

### Undoing Changes

- Aeos tries to show hidden windows and resume switching automatically after a workspace failure. Run `& "$env:ProgramFiles\aeos\aeosctl.exe" status` in PowerShell to check the agent and shell. Use `config` for Windows settings.
- For immediate recovery while the agent is running, press Win+Ctrl+Alt+Backspace. The agent turns off Aeos shortcuts, tiling, and workspace switching for this sign-in. It tries to show hidden windows and the Windows taskbar.
- To bring windows back without undoing other Windows settings, run `& "$env:ProgramFiles\aeos\aeosctl.exe" windows restore` in PowerShell. This gathers windows on the visible workspaces and pauses switching until the agent restarts.
- To undo recorded changes as well, run `& "$env:ProgramFiles\aeos\aeosctl.exe" revert-all`. With the agent stopped, open PowerShell as administrator under the installing account and append `--offline`. Safe Mode recovery is untested.
- To use a restore point, open System Restore (`rstrui.exe`). Restoring system settings, the registry, and installed programs also undoes changes other programs made since that point.
- Uninstall lists the Windows changes Aeos made and asks whether to keep them, then whether to keep your settings. It always tries to show hidden windows, restore Windows notification banners, and undo Aeos automatic sign-in, including deleting its saved password. It tries every step even if one fails. If any step fails, Aeos stays installed and uninstall lists what failed, so you can retry.
- Uninstall also stops if it cannot verify the installation receipt. Restore `%LOCALAPPDATA%\aeos\installation.json` from a backup of the same installation, then retry. Tasks, day notes, and timer state stay in `%LOCALAPPDATA%\aeos`, even if you delete your settings. If you keep the wallpaper, uninstall keeps its image file. Deleting preferences also removes temporary settings files and backups of your preferences.
- If the shell fails to start three times in a row at sign-in, the agent disables its shortcuts and window management and tries to show hidden windows.

> [!IMPORTANT]
> Undoing is best effort. If Windows, you, or another program change the same setting after Aeos does, Aeos may not be able to restore the original value. Reverting an app removal reinstalls the app where possible, but not its earlier settings or data.

### Before Installing

> [!TIP]
> - Try Aeos in a virtual machine first.
> - Back up your files. Aeos creates restore points, but a restore point is not a backup of your files.
> - Turn on System Protection for your Windows drive if you want your own restore point first. New Windows installations often have it off.
> - Turn on only the changes you understand. Every group is off by default.

## First Run

Use PowerShell to try the shell without installing the agent. References: [waku installation](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md), [waku flags](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/waku.md), [wakuc](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md).

1. Install [Iosevka Nerd Font](https://github.com/ryanoasis/nerd-fonts/releases/tag/v3.5.1) for your user. Qt should list it as Iosevka NF.
2. Check the processor: `$env:PROCESSOR_ARCHITECTURE` (`AMD64` is x64).
3. From the [v0.13.4 release](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4), download `waku-x64.msix` (or `waku-arm64.msix`) and `checksums.txt`. Use the `.msix`, not the `.appinstaller`, which tracks the latest release.
4. Compare `Get-FileHash .\waku-x64.msix -Algorithm SHA256` with `checksums.txt`, then install it: `Add-AppxPackage -Path .\waku-x64.msix`.
5. Check the installed version matches [`installer/WAKU_VERSION`](installer/WAKU_VERSION): `(Get-AppxPackage JanDeDobbeleer.Waku).Version`. The package can update itself.
6. Clone aeos, for example to `$HOME\src\aeos`.
7. Start a trial with the Windows taskbar visible and waku's tray, keys, and tiler disabled. The bar reserves space so you can reach window titles.

   Each trial starts with default settings, no tasks or notes, and a fresh timer. Changes stay in memory across reloads and disappear when you quit. "Reset all" only resets trial settings. A trial can still reach a running Aeos agent.

   ```powershell
   waku --config-home $HOME\src\aeos --watch --keep-taskbar --no-tray --no-keys --no-tiling --log-file $env:TEMP\waku.log
   ```

   From MSYS2 or Git Bash in the clone, `tools/dev.sh run` starts the same trial. `tools/dev.sh status` and `tools/dev.sh stop` do steps 8 and 10.

8. In a second terminal: `wakuc --config-home $HOME\src\aeos status`. Exit code 0 means the bar runs, and the output shows any shell error. Exit code 2 means no bar is running.
9. Check the trial.
   - Each configured monitor has a bar in the theme's colors and the selected font.
   - The clock shows the right time and changes on the minute.
   - The launcher opens from the bar and closes with Esc. Workspace pills and the layout control stay hidden without an active window manager. With an installed agent, these controls affect its workspaces.
   - Change the theme and add a day note. Saving a `.qml` file reloads the bar and keeps both changes.
   - A deliberate mistake in a `.qml` file shows a themed error pill and appears in `wakuc ... status`. Undo the mistake and check that the bar reloads.
10. Stop it with `wakuc --config-home $HOME\src\aeos quit`. If waku won't start your config, `waku --safe` runs the built-in bar. The log format is in [waku's logging docs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md).

## Installer Builds

Use a disposable Windows 11 VM for installer tests. Build with stable Rust MSVC, Visual Studio C++ Build Tools, and Inno Setup 6. From the repo root, run `.\installer\build.ps1 -Architecture x64`, or `tools/dev.sh installer` from MSYS2 or Git Bash. For ARM64, add the ARM64 MSVC tools and Rust target and use `-Architecture arm64` (or `tools/dev.sh installer arm64`). The script checks the waku and font downloads and writes a full installer and a smaller [update installer](#upgrades) under `installer\build\<architecture>`. These builds say Development. Add `-Type release` (or `--release`) to label the installer with the Aeos version from `agent/Cargo.toml`. Add `-Type nightly` (or `--nightly`) to label it with the commit date and hash. Both need the complete Git history and no uncommitted changes to tracked files.

For a new installation, sign in as an administrator and close waku and wakukeys first. Setup stops if it finds existing waku startup tasks. If you installed a different waku version, setup stops and offers its download page. The shell starts when setup finishes.

If `%LOCALAPPDATA%\aeos\settings.json` exists from an earlier installation, setup offers two choices:

- Import my settings keeps your preferences, skips the other setup choices, and reapplies the Windows changes you kept when you uninstalled. Import never removes apps again.
- Start with new settings replaces your earlier preferences with the new setup choices.

Setup lists each step while it runs. Click "View log" on the last page to open the full log. It stays in your temporary folder as `Setup Log <date> #<number>.txt`.

If a Windows option you chose fails, setup finishes anyway and lists what failed and why. You can try it again in Settings > Windows. If the installation itself fails, setup undoes its changes, and you can run it again.

## Upgrades

Run the installer as the account that installed Aeos. Leave the agent and shell running so setup can read your current choices and restore wallpaper. Setup restarts both during the upgrade.

Each release has two installers for x64 and two for ARM64. Files with `update` in their name are about 4 MB and only work on a PC that already has Aeos. They leave out waku, Iosevka NF, and the wallpapers. If your installed copies differ from the ones the new version needs, setup stops before it changes anything and asks you to use the full installer.

Before it changes anything, setup copies the installed version to `%ProgramFiles%\aeos\upgrade` and adds a temporary scheduled task named "Aeos recovery". This needs at least 500 MB of free space. Setup then installs the new version and gives the agent and shell about 15 seconds to start. Once both work, it deletes the backup and the task.

If the upgrade fails, setup restores the previous version, its waku version, your settings, and the startup tasks. If the PC restarts or setup closes partway through, "Aeos recovery" does the same at your next sign-in. You can also run the installer again. Workspaces, tasks, notes, timer data, and the record of Windows changes stay.

If setup can't restore the previous version, it keeps the backup and tries again at the next sign-in. Check `%ProgramFiles%\aeos\setup.log` for the reason. If windows are missing, press Win+Ctrl+Alt+Backspace. If uninstall finds an unfinished upgrade, it restores the previous version and asks you to uninstall again.

Upgrades keep files you added under `%LOCALAPPDATA%\Programs\aeos`. If you edited a bundled file or added a file that conflicts with the new version, check `%LOCALAPPDATA%\aeos\shell-backup` for your copy before making further changes. Later backups of the same file get a number, such as `shell.qml.2`.

- Keep my settings is the default. It skips the modifier, layout, font, theme, and Windows options. If your settings don't say how to update yet, setup asks. Silent upgrades always use this path and leave automatic updates disabled until you choose them.
- Clean installation resets all Aeos preferences, including the theme, shortcuts, and tiling rules. It keeps tasks, day notes, and timer data. You can choose the modifier, layout, font, theme, update, and Windows options again.

Clean installation starts with your current choices checked. It reads wallpaper and lock screen sync from your preferences. For other Windows options, it checks only changes Aeos recorded that are still in effect. If setup cannot read your choices, start the agent and try again or choose Keep my settings.

Uncheck an option to restore its original value where possible. New removals ask for confirmation. Restoring an app may require the Microsoft Store. Aeos cannot reinstall OneDrive. Changes outside the installer, including automatic sign-in, stay as they are. Setup makes these changes to Windows only after the new version works, so a failed upgrade never makes them. If some of them fail, setup lists what failed and why.

Upgrades from the first version also remove the obsolete `keys.unavailable` setting, undo the Explorer shortcut changes, and remove `keys.conf` and its `wakukeys` task.

### Automatic Updates

Choose how to update in the installer or in Settings > Updates.

| Choice | What Aeos does |
| --- | --- |
| Disabled | Nothing by itself. You can still check, download, and install. |
| Download only | Checks and downloads updates, then shows a notification. You start the installation. |
| Automatic install | Checks and downloads updates, then asks before it installs one. Windows also asks for administrator rights. |

- The Beta channel offers betas and RCs. Nightly offers builds from `main` between releases and is always checked daily. A Nightly installer switches you to the Nightly channel.
- After you change the channel, Aeos waits until that channel is newer than your build. It never offers an older build.
- "What's new" in Settings > Updates shows the changes in the available update, or in your installed version if there is none.
- You can delay an update, or skip one version. Skipped versions stay available in Settings > Updates.
- Pop-ups wait while Do Not Disturb or a fullscreen app is active.
- If setup restores your previous version, Aeos tells you and leaves that build alone. Settings > Updates shows the reason and lets you try again.
- Development builds and trials don't update.

### Updating With aeosctl

These commands work even when the shell and agent aren't running.

| Command | What it does |
| --- | --- |
| `aeosctl update check` | Looks for an update without downloading it. |
| `aeosctl update download` | Downloads and checks the newest update. It picks the update installer if it works on your PC, or the full installer. |
| `aeosctl update install` | Asks you to confirm, then starts setup with administrator rights. Aeos restarts and keeps your settings. |

In PowerShell, use the full path, such as `& "$env:ProgramFiles\aeos\aeosctl.exe" update check`. Add `--json` for scripts. A script also needs `--confirm` to install, and Windows still shows the administrator prompt.

The commands use the channel from Settings > Updates and share downloads with it. They work in every update mode and ignore skipped versions.

If setup restores your previous version, the next `update check` says why. If you installed waku yourself and an update needs another version, install that version first.
