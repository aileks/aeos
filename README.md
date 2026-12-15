# Aeos

A desktop shell for Windows, built on [waku](https://github.com/JanDeDobbeleer/waku).

Aeos is in active development with constant breaking changes. Clone and build at your own risk. Current status is in [DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Disclaimer

> [!CAUTION]
> **Aeos changes how Windows works.** It replaces parts of the Windows desktop and can change system settings, remove built-in apps, create System Restore points, run a helper with administrator rights and, in later versions, inject code into Explorer and other programs. Read this section before you install it. Use it at your own risk.

Aeos is in early development. Some of the changes below are planned and not built yet. This section describes what Aeos does or will do, so you can decide before it does any of it.

### Default Changes

These happen as part of a normal install:

- The Windows taskbar is hidden, and the Aeos bar reserves its own space at the edge of the screen. waku, the engine Aeos runs on, does this and restores the taskbar when it exits.
- The agent tiles windows and gives each monitor nine workspaces. It hides the windows of workspaces that aren't shown with an undocumented Windows interface, the one Explorer uses for virtual desktops. It records each window before hiding it. Windows' own virtual desktops are left alone.
- waku and Iosevka NF are installed, and Aeos starts when you sign in. The shell writes a diagnostics log to `%LOCALAPPDATA%\aeos\waku.log`, up to 20 MiB with its old copies. It holds your screen layout and Aeos's paths, but no window titles.
- A helper program runs with administrator rights. It is installed in `%ProgramFiles%\aeos` and started at every sign-in by a scheduled task, without a UAC prompt. If it crashes, Windows retries up to three times, one minute apart. It applies and undoes the changes Aeos makes to Windows.
- The agent turns off Snap Layouts, Snap Assist, and window minimize and restore animations. Some changes may need a new sign-in.
- The agent watches all keyboard input to provide Aeos's shortcuts, listed in [docs/KEYS.md](docs/KEYS.md). If you choose Win as the modifier, tapping the Windows key alone no longer opens Start. Ctrl+Esc still opens Start.
- Windows notification banners stay on until we verify that Aeos can receive notifications without them.
- The default changes affect your account only. Some optional changes affect every account on the PC. The agent creates a System Restore point before the first of those. If System Protection is off, the agent pauses that change.

### Wallpaper and Weather

Aeos ships a wallpaper for each built-in theme. Settings > Wallpaper's Apply sets an image on every virtual desktop, and on the lock screen if you turn that on. Every desktop must show the same restorable background image first. Keep the original file available. With wallpaper sync on, switching themes sets the theme's wallpaper.

Weather is off until you choose a location. Submitting a search sends the city or postal code to Open-Meteo. Forecasts use the selected coordinates every 30 minutes. Clear the location to stop them.

### Optional Tweaks

These start unchecked on a new install. Upgrades keep your choices by default. If you choose Clean installation during an upgrade, the installer checks the options Aeos has turned on. Unchecking one asks Aeos to restore its previous value where possible. The first ten groups are in the installer and Settings > Windows. Automatic sign-in requires a separate step in Settings. Changes marked "all accounts" affect everyone who uses the PC.

| Area | What Aeos can change |
| --- | --- |
| Keyboard remaps | Caps Lock sends Escape or acts as Ctrl; the Copilot key opens the launcher. |
| Mouse and pointer | Focus follows the mouse without raising windows; turn off mouse acceleration and the Sticky Keys and Filter Keys shortcut prompts. |
| Window behavior | Move and resize windows with the modifier key and a mouse drag, which makes the agent watch mouse input too. A window moved this way floats and stays above tiled windows; turn off Aero Shake and arranging at screen edges; limit Windows' own Alt+Tab to windows. |
| Aeos panels | Alt+Tab, and with Win as the keys modifier Win+A, Win+N, Win+X, and Win+Tab, open Aeos's own panels; show the full right-click menu after you sign in again. Planned: hide Windows' volume and brightness pop-up. |
| AI | Remove the Copilot app for your account; turn off Recall and remove its files and snapshots, for all accounts; turn off Click to Do, and AI in Paint, Notepad and Edge. Removals ask first. A removed app comes back only if Windows still has a copy, or from the Microsoft Store. |
| Ads and suggestions | Turn off Start recommendations, suggestions in Settings, setup reminders, Windows tips, and tips on the lock screen. |
| Web and cloud | Turn off web results in Search, Widgets and its news feed, and Edge's prompts and background running; remove Widgets for your account; stop OneDrive starting, or uninstall it. Uninstalling OneDrive can interrupt sync and access to files that are only online, and Aeos can't reinstall it. |
| Privacy | Set Windows' diagnostic data policy to its lowest level, and turn off tailored experiences, the advertising ID, feedback prompts, and activity history. |
| Theme sync | Windows' dark or light mode and accent color follow the theme; color the focus border and title bars with the theme; square window corners; turn off transparency; switching themes sets the theme's wallpaper on every desktop, and on the lock screen. If you change one of these in Windows, Aeos leaves it alone. Window frames stay as they are if the agent stops, until those windows close. |
| Sign-in | Skip the lock screen on Pro, Education, and Enterprise (all accounts). Show your lock screen picture at sign-in. Set up automatic sign-in for your current local account in Settings > Windows. |
| Code injection (after 1.0) | Load code into Explorer and other programs to hide title bars and change similar details. |
| Shell replacement (after 1.0) | Run Aeos instead of Explorer as your Windows shell. |

### Risks

> [!WARNING]
> - Windows updates can break changes. Some changes rely on undocumented Windows behavior. An update can make them stop working, or work differently.
> - If hiding windows stops working, Aeos shows every hidden window and turns off workspace switching until the agent restarts. If the agent is stopped while windows are hidden, they stay hidden until it starts again or you run `revert-all`.
> - Removed apps may not come back exactly as they were. Reinstalling them from the Microsoft Store or with `winget` is usually possible, but not guaranteed.
> - The helper has administrator rights. It only accepts a fixed list of changes, but it is still a program running with full control of your PC.
> - Automatic sign-in lets anyone who turns on your PC use your account. Windows stores the password as an LSA secret. Administrators can recover it. Aeos leaves Windows Hello settings alone.
> - Code injection can crash programs and may be flagged by antivirus or anti-cheat software. Do not use it on a PC where a ban or a warning would be a problem.
> - Shell replacement turns off Explorer's desktop features. If Aeos fails to start, you need the recovery hotkey or Task Manager to get Explorer back.

### Undoing Changes

- Aeos records the original value before every change it makes.
- Run `& "$env:ProgramFiles\aeos\aeosctl.exe" revert-all` to undo recorded changes. It also shows windows on hidden workspaces. If the agent is stopped, use an elevated terminal and append `--offline`. Safe Mode recovery is untested. The agent leaves settings changed by another program alone.
- To use a restore point, open System Restore (`rstrui.exe`). Restoring system settings, the registry, and installed programs also undoes changes other programs made since that point.
- Uninstalling asks which changes to keep. It always shows hidden windows and undoes automatic sign-in set up by Aeos and removes its saved password. Tasks, day notes, and timer state stay in `%LOCALAPPDATA%\aeos`, even if you delete your settings.
- Win+Ctrl+Alt+Backspace turns Aeos's shortcuts and workspaces off, shows every hidden window, and shows the Windows taskbar until you sign in again.
- If the shell fails to start 3 times in a row at sign-in, the agent leaves the keys to Windows and shows every hidden window.

> [!IMPORTANT]
> Undoing is best effort. If Windows, you, or another program change the same setting after Aeos does, Aeos may not be able to restore the original value. Reverting an app removal reinstalls the app where possible, but not its earlier settings or data.

### Before Installing

> [!TIP]
> - Try Aeos in a virtual machine first.
> - Back up your files. Aeos creates restore points, but a restore point is not a backup of your files.
> - Check that System Protection is on for your system drive, so the restore points Aeos creates can actually be made.
> - Turn on only the changes you understand. Every group is off by default.

## First Run

Use PowerShell to try the shell without installing the agent. References: [waku installation](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md), [waku flags](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/waku.md), [wakuc](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md).

1. Install [Iosevka Nerd Font](https://github.com/ryanoasis/nerd-fonts/releases/tag/v3.5.1) for your user. Qt should list it as Iosevka NF.
2. Check the processor: `$env:PROCESSOR_ARCHITECTURE` (`AMD64` is x64).
3. From the [v0.13.4 release](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4), download `waku-x64.msix` (or `waku-arm64.msix`) and `checksums.txt`. Use the `.msix`, not the `.appinstaller`, which tracks the latest release.
4. Compare `Get-FileHash .\waku-x64.msix -Algorithm SHA256` with `checksums.txt`, then install it: `Add-AppxPackage -Path .\waku-x64.msix`.
5. Check the installed version matches `WAKU_VERSION`: `(Get-AppxPackage JanDeDobbeleer.Waku).Version`. The package can update itself.
6. Clone aeos, for example to `$HOME\src\aeos`.
7. Start a trial run that leaves the taskbar, tray, keys and tiler alone. The bar reserves space so you can reach window titles. Add `--no-app-bar` only if you want it to overlap windows.

   ```powershell
   waku --config-home $HOME\src\aeos --watch --keep-taskbar --no-tray --no-keys --no-tiling --log-file $env:TEMP\waku.log
   ```

   From MSYS2 or Git Bash in the clone, `tools/dev.sh run` starts the same trial. `tools/dev.sh status` and `tools/dev.sh stop` do steps 8 and 10.

8. In a second terminal: `wakuc --config-home $HOME\src\aeos status`. Exit code 0 means the bar runs, and the output shows any shell error. Exit code 2 means no bar is running.
9. Check:
   - a bar on every monitor, in the theme's colors, with Iosevka NF text;
   - the clock shows the right time and changes on the minute;
   - the workspace pills match your virtual desktops, and a click or the mouse wheel switches desktops (compare with `wakuc --config-home $HOME\src\aeos desktop status`). If Windows has no desktop list yet, open Win+Tab and add a second desktop;
   - saving a `.qml` file reloads the bar;
   - a deliberate mistake in a `.qml` file shows waku's error pill in the theme's error color, and `wakuc ... status` reports it.
10. Stop it with `wakuc --config-home $HOME\src\aeos quit`. If waku won't start your config, `waku --safe` runs the built-in bar. The log format is in [waku's logging docs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md).

## Installer Builds

Use a disposable Windows 11 VM for installer tests. Build with stable Rust MSVC, Visual Studio C++ Build Tools, and Inno Setup 6. From the repo root, run `.\installer\build.ps1 -Architecture x64`, or `tools/dev.sh installer` from MSYS2 or Git Bash. For ARM64, add the ARM64 MSVC tools and Rust target and use `-Architecture arm64` (or `tools/dev.sh installer arm64`). The script checks the waku and font downloads and writes the installer under `installer\build\<architecture>`.

Install as the signed-in administrator. Close waku and wakukeys first. A new install stops if it finds existing waku startup tasks or a different waku version. The shell starts at the next sign-in.

Running the installer over an existing Aeos stops the agent and the shell, replaces both, and starts them again. Choose Keep my settings to skip the setup questions. Silent upgrades also keep your settings. Upgrading from the first version removes the obsolete `keys.unavailable` setting, undoes the Explorer shortcut changes, and removes `keys.conf` and its `wakukeys` task.

Clean installation resets Aeos preferences, including themes, shortcuts, and tiling rules. You choose the modifier, font, and optional Windows changes again. Tasks, notes, and timer data stay. Windows changes outside the installer, including automatic sign-in, stay as they are. Restoring a removed app may require the Microsoft Store. Aeos cannot reinstall OneDrive.

## License

Aeos is licensed under the [GNU General Public License v3.0](LICENSE).
