# Aeos

A desktop shell for Windows, built on [waku](https://github.com/JanDeDobbeleer/waku).

Status: phase 0 (structure and docs). The bar has workspaces and a clock. It has been linted on Linux but not yet run on Windows.

aeos targets the waku release in [`WAKU_VERSION`](WAKU_VERSION) (currently [v0.13.4](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4)).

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
