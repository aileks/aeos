# Development

Trial runs, installer builds, and installer testing. For the required tools and everyday commands, see [Local Development](../README.md#local-development).

## Trial Runs

A trial runs the shell from your clone without installing Aeos. It starts with default settings, no tasks or notes, and a fresh timer. Changes stay in memory across reloads and disappear when you quit. "Reset all" only resets trial settings. A trial can still reach an installed Aeos agent, and then its workspace controls affect your real windows.

### Before the First Trial

1. Install [Iosevka Nerd Font](https://github.com/ryanoasis/nerd-fonts/releases/tag/v3.5.1) for your user. Qt should list it as Iosevka NF.
2. From the [waku v0.13.4 release](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4), download `checksums.txt` and `waku-x64.msix`, or `waku-arm64.msix` for an ARM64 PC. Use the `.msix`. The `.appinstaller` tracks the latest release.
3. Compare `Get-FileHash .\waku-x64.msix -Algorithm SHA256` with `checksums.txt`, then run `Add-AppxPackage -Path .\waku-x64.msix`.
4. Check that `(Get-AppxPackage JanDeDobbeleer.Waku).Version` matches [`installer/WAKU_VERSION`](../installer/WAKU_VERSION). The package can update itself.

If Aeos is installed, you already have both. See waku's [installation guide](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md) for more.

### Starting a Trial

From the root of the clone, run `.\tools\dev.ps1 run`. In a second terminal, use `.\tools\dev.ps1 status` to check the trial and `.\tools\dev.ps1 stop` to end it.

`run` starts `waku` with these [flags](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/waku.md):

- `--config-home <clone> --watch` loads the shell from the clone and reloads it when you save a `.qml` file.
- `--keep-taskbar --no-tray --no-keys --no-tiling` leaves the Windows taskbar, tray, shortcuts, and windows alone. The bar reserves its own space, so you can still reach window titles.
- `--log-file "$env:TEMP\waku.log"` sets the log file. waku's [logging docs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md) describe the format.

### Checking a Trial

- Each configured monitor has a bar in the theme's colors and the selected font.
- The clock shows the right time and changes on the minute.
- The launcher opens from the bar and closes with Esc.
- Workspace pills and the layout control stay hidden without an agent.
- Change the theme and type a day note in Calendar. Click "Save" or stop typing for two seconds before reloading. The theme and saved note should survive the reload. Unsaved drafts can be lost on reload.
- A deliberate mistake in a `.qml` file shows a themed error pill and appears in `status`. The bar reloads once you undo it.

### Troubleshooting

- `status` exits with 0 while the bar runs and prints any shell error. It exits with 2 when no bar is running. See [wakuc](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md).
- If waku won't start the shell, `waku --safe` runs its built-in bar.
- Only `.qml` and `qmldir` files trigger a reload. After changing a `.json` file, restart the trial.

## Installer Builds

From the root of the clone, run `.\tools\dev.ps1 installer`. It checks the waku, font, and wallpaper downloads, then writes a full installer and a smaller [update installer](../INSTALL.md#upgrades) to `installer\build\<architecture>`.

| Option | Result |
| --- | --- |
| None | An x64 installer labeled Development |
| `-Architecture arm64` | An ARM64 installer. Run `rustup target add aarch64-pc-windows-msvc` first, and add the ARM64 MSVC tools in the Visual Studio Installer. |
| `-Type release` | A label with the Aeos version from `agent/Cargo.toml` |
| `-Type nightly` | A label with the commit date and hash |

Release and Nightly builds need the complete Git history and no uncommitted changes to tracked files. Development builds never update themselves, so use Nightly builds to test updates.

## Testing Installers

Use a disposable Windows 11 VM with a snapshot to go back to. Read [INSTALL.md](../INSTALL.md) for what setup changes and how to undo it.

- Click "View log" on the last page of setup to open its log. It stays in `%TEMP%` as `Setup Log <date> #<number>.txt`.
- `%ProgramFiles%\aeos\setup.log` says why setup restored a previous version. `%LOCALAPPDATA%\aeos\setup.log` has the details of failed user setup steps.
- Run `& "$env:ProgramFiles\aeos\aeosctl.exe" status` to check the agent and shell.
- Run `& "$env:ProgramFiles\aeos\aeosctl.exe" logs` to save these and the [agent and shell logs](../INSTALL.md#logs) in one zip.
- With the installed shell idle, expect one `aeosctl watch` process. Reload the shell and check that the old process exits. During an upgrade, check that setup can replace `aeosctl.exe` after the agent stops.
