# aeos

A desktop shell for Windows, built on [waku](https://github.com/JanDeDobbeleer/waku) and themed with the dustveil palette.

Status: phase 0 (structure and docs). The bar has workspaces and a clock. It has been linted on Linux but not yet run on Windows.

## Docs

- [Phase 0: structure and docs](docs/phase-0.md): layout, theme wiring, the waku facts aeos relies on
- [Phase 1: daily driver](docs/phase-1.md)
- [Phase 2: polish](docs/phase-2.md)
- [Phase 3: extras](docs/phase-3.md)
- [Decisions](docs/decisions.md): what was chosen and why

aeos targets the waku release in [`WAKU_VERSION`](WAKU_VERSION) (currently [v0.13.4](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4)).

## Lint on Linux

`tools/lint.sh` checks formatting with `qmlformat` and types with `qmllint`, against the type files of the waku release in `WAKU_VERSION`. On its first run it downloads `waku-qml-types.zip` from that release, checks its SHA-256, and caches it in `~/.cache/aeos/`. It needs `curl`, `unzip` and `sha256sum`.

It needs Qt's QML tools. `QT_BIN` names the folder that holds them (default `/usr/lib/qt6/bin`). Either:

- **PySide6 (Qt 6.12, the same minor version waku is built with; no root needed).** This is what phase 0 was checked with.

  ```sh
  uv venv ~/.local/share/aeos/qt
  uv pip install --python ~/.local/share/aeos/qt/bin/python 'PySide6-Essentials==6.12.1'
  export QT_BIN=$(~/.local/share/aeos/qt/bin/python -c 'import os, PySide6; print(os.path.dirname(PySide6.__file__))')
  ```

- **Ubuntu's packages (Qt 6.10).** Not tried yet; the older Qt may report warnings that 6.12 doesn't.

  ```sh
  sudo apt install qt6-declarative-dev-tools qml6-module-qtquick qml6-module-qtquick-shapes qml6-module-qtquick-window qml6-module-qtquick-layouts
  ```

Then:

```sh
tools/lint.sh                      # exits non-zero on any format diff or qmllint warning
"$QT_BIN/qmlformat" -i <file.qml>  # fix formatting in place
```

## First run on Windows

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
   - a bar on every monitor, in dustveil colours, with Iosevka text;
   - the clock shows the right time and changes on the minute;
   - the workspace pills match your virtual desktops, and a click or the mouse wheel switches desktops (compare with `wakuc --config-home $HOME\src\aeos desktop status`);
   - saving a `.qml` file reloads the bar;
   - a deliberate mistake in a `.qml` file shows waku's error pill in dustveil's error colour, and `wakuc ... status` reports it.
10. Stop it with `wakuc --config-home $HOME\src\aeos quit`. If waku won't start your config, `waku --safe` runs the built-in bar. The log format is in [waku's logging docs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md).
