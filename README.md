# Aeos

A desktop shell for Windows, built on [waku](https://github.com/JanDeDobbeleer/waku).

Status: phase 0 (structure and docs). The bar has workspaces and a clock. It has been linted on Linux but not yet run on Windows.

aeos targets the waku release in [`WAKU_VERSION`](WAKU_VERSION) (currently [v0.13.4](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4)).

## Disclaimer

> [!CAUTION]
> **Aeos changes how Windows works.** It replaces parts of the Windows desktop and can change system settings, remove built-in apps, create System Restore points, run a helper with administrator rights and, in later versions, inject code into Explorer and other programs. Read this section before you install it. Use it at your own risk.

Aeos is in early development. Most of the changes below are planned and not built yet. This section describes what Aeos does or will do, so you can decide before it does any of it.

### What changes when you install Aeos

These happen as part of a normal install:

- **The Windows taskbar is hidden**, and the Aeos bar reserves its own space at the edge of the screen. waku, the engine Aeos runs on, does this and restores the taskbar when it exits.
- **Windows are tiled automatically** by waku's tiler.
- **waku and the Iosevka font are installed**, and Aeos starts when you sign in.
- **A helper program runs with administrator rights.** It is installed in `%ProgramFiles%\aeos` and started at every sign-in by a scheduled task, without a UAC prompt. It applies and undoes the changes Aeos makes to Windows.
- **A few Windows settings change:** notification banners, Snap Layouts and Snap Assist, and window animations are turned off, and some Windows key shortcuts are freed for Aeos.
- **System Restore points are created.** Before the first system-wide change Aeos makes in a session (for example, turning on the privacy or "AI off" group), it creates a System Restore point. Restore points use the disk space Windows sets aside for System Protection, and Windows only creates them when System Protection is on for your system drive.

### What changes only if you turn it on

Everything else is off until you check it, in the installer or in Aeos's settings:

| Area | What Aeos can change |
| --- | --- |
| Built-in features | Turn off and **remove** Copilot, Recall, Click to Do, Widgets, OneDrive and AI features in built-in apps; turn off ads, suggestions and web results in search. |
| Privacy | Set Windows' diagnostic data policy to its lowest level and turn off tracking settings such as the advertising ID. |
| Keyboard and mouse | Watch all keyboard input to provide shortcuts and remaps; stop the Windows key from opening Start; change mouse and focus behavior. |
| Windows' own interface | Replace Alt+Tab, Task View, the Win+X menu and the quick settings, notification and search panels; hide Windows' volume and brightness pop-up. |
| Look | Change Windows' dark/light mode, accent color, wallpaper, lock screen and transparency. |
| Sign-in | Skip the lock screen and sign in automatically. |
| Code injection | Load code into Explorer and other programs to change window corners, title bars and similar details. |
| Shell replacement | Run Aeos instead of Explorer as your Windows shell. |

### Risks

> [!WARNING]
> - **Windows updates can break changes.** Some changes rely on undocumented Windows behavior. An update can make them stop working, or work differently.
> - **Removed apps may not come back exactly as they were.** Reinstalling them from the Microsoft Store or with `winget` is usually possible, but not guaranteed.
> - **The helper has administrator rights.** It only accepts a fixed list of changes, but it is still a program running with full control of your PC.
> - **Automatic sign-in lowers security.** Anyone who can turn on your PC can use your account.
> - **Code injection can crash programs** and may be flagged by antivirus or anti-cheat software. Do not use it on a PC where a ban or a warning would be a problem.
> - **Shell replacement turns off Explorer's desktop features.** If Aeos fails to start, you need the recovery hotkey or Task Manager to get Explorer back.

### Undoing changes

- Aeos records the original value before every change it makes.
- **"Revert all"** in the settings, or from the helper's command line, undoes every recorded change. It also works in Safe Mode.
- **Aeos creates System Restore points automatically**, before the first system-wide change in each session. Windows allows one per day, so changes made later the same day share that point. To roll back with one, open System Restore (`rstrui.exe`) and pick a point created by Aeos. A restore point brings back system settings, the registry and installed programs as they were at that moment, so it also undoes changes other programs made since then. It does not touch your personal files.
- **Uninstalling** asks which groups of changes to keep and undoes the rest.
- A **crash guard** turns off Aeos's interface replacements if Aeos fails to start several times in a row, and a **recovery hotkey** brings back Explorer's taskbar and Start.

> [!IMPORTANT]
> Undoing is best effort. If Windows, you, or another program change the same setting after Aeos does, Aeos may not be able to restore the original value. Reverting an app removal reinstalls the app where possible, but not its earlier settings or data.

### Before you install

> [!TIP]
> - Try Aeos in a virtual machine first.
> - Back up your files. Aeos creates restore points, but a restore point is not a backup of your files.
> - Check that System Protection is on for your system drive, so the restore points Aeos creates can actually be made.
> - Turn on only the changes you understand. Every group is off by default.

### No warranty

Aeos is provided as is, without warranty of any kind. You are responsible for what it changes on your PC. Aeos is an independent project and is not affiliated with Microsoft. [waku](https://github.com/JanDeDobbeleer/waku) is a separate project by Jan De Dobbeleer.

## First Run

Until the phase 1 installer exists, set aeos up by hand. Commands are PowerShell. References: [waku installation](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md), [waku flags](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/waku.md), [wakuc](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md).

1. Install the [Iosevka](https://github.com/be5invis/Iosevka) font for your user.
2. Check the processor: `$env:PROCESSOR_ARCHITECTURE` (`AMD64` is x64).
3. From the [v0.13.4 release](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4), download `waku-x64.msix` (or `waku-arm64.msix`) and `checksums.txt`. Use the `.msix`, not the `.appinstaller`, which tracks the latest release.
4. Compare `Get-FileHash .\waku-x64.msix -Algorithm SHA256` with `checksums.txt`, then install it: `Add-AppxPackage -Path .\waku-x64.msix`.
5. Check the installed version matches `WAKU_VERSION`: `(Get-AppxPackage JanDeDobbeleer.Waku).Version`. The package can update itself.
6. Clone aeos, for example to `$HOME\src\aeos`.
7. Start a trial run that leaves the taskbar, tray, keys, tiler and work area alone, and reloads on save:

   ```powershell
   waku --config-home $HOME\src\aeos --watch --no-app-bar --keep-taskbar --no-tray --no-keys --no-tiling --log-file $env:TEMP\waku.log
   ```

8. In a second terminal: `wakuc --config-home $HOME\src\aeos status`. Exit code 0 means the bar runs, and the output shows any shell error. Exit code 2 means no bar is running.
9. Check:
   - a bar on every monitor, in the theme's colors, with Iosevka text;
   - the clock shows the right time and changes on the minute;
   - the workspace pills match your virtual desktops, and a click or the mouse wheel switches desktops (compare with `wakuc --config-home $HOME\src\aeos desktop status`);
   - saving a `.qml` file reloads the bar;
   - a deliberate mistake in a `.qml` file shows waku's error pill in the theme's error color, and `wakuc ... status` reports it.
10. Stop it with `wakuc --config-home $HOME\src\aeos quit`. If waku won't start your config, `waku --safe` runs the built-in bar. The log format is in [waku's logging docs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md).
