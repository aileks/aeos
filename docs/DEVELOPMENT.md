# Development

This guide covers running live trials of the shell, building installers, and testing setup changes. If you just need the required tools and everyday check commands, start with [Local Development](../README.md#local-development) in the README.

## Trial Runs

A trial lets you run the Aeos shell straight from your local clone without installing anything. It starts with default settings, empty tasks and notes, and a fresh timer. Any changes you make stay in memory while you reload QML files, and they disappear as soon as you quit—using "Reset all" only resets the trial's own settings.

Keep in mind that if you already have Aeos installed, a trial can still talk to the installed Aeos agent, which means its workspace controls will affect your real windows.

### Before the First Trial

If you already have Aeos installed on your PC, you can skip these steps—you already have both dependencies. Otherwise:

1. Install [Iosevka Nerd Font](https://github.com/ryanoasis/nerd-fonts/releases/tag/v3.5.1) for your user account. Qt should recognize it as `Iosevka NF`.
2. From the [waku v0.13.4 release](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4), download `checksums.txt` and `waku-x64.msix` (or `waku-arm64.msix` on an ARM64 PC). Grab the `.msix` package rather than the `.appinstaller`, since `.appinstaller` automatically tracks newer releases.
3. Verify the hash by comparing `Get-FileHash .\waku-x64.msix -Algorithm SHA256` against `checksums.txt`, then install it with `Add-AppxPackage -Path .\waku-x64.msix`.
4. Confirm that `(Get-AppxPackage JanDeDobbeleer.Waku).Version` matches [`installer/WAKU_VERSION`](../installer/WAKU_VERSION) (the package can sometimes update itself).

For more details, see waku's [installation guide](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md).

### Starting a Trial

From the root of your clone, run `.\tools\dev.ps1 run`. Open a second terminal to check its status with `.\tools\dev.ps1 status` or shut it down with `.\tools\dev.ps1 stop`.

Under the hood, `run` launches `waku` with these [flags](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/waku.md):

- `--config-home <clone> --watch` loads the shell from your clone and automatically reloads whenever you save a `.qml` file.
- `--keep-taskbar --no-tray --no-keys --no-tiling` leaves your Windows taskbar, system tray, shortcuts, and windows untouched. The bar still reserves its own strip of screen space so you can reach window title bars.
- `--log-file "$env:TEMP\waku.log"` writes logs to your temp folder. See waku's [logging docs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md) for the log format.

### Checking a Trial

Once the trial is running, a quick sanity check should confirm that:

- Every configured monitor shows a bar using the active theme colors and selected font.
- The clock displays the current time and updates on the minute.
- The launcher opens from the bar and closes when you press `Esc`.
- Workspace pills and the layout switcher stay hidden when no agent is running.
- Theme changes and saved Calendar day notes survive a reload (click **Save** or pause typing for two seconds before reloading, since unsaved drafts can be lost).
- Introducing a deliberate syntax error in a `.qml` file shows a themed error pill on the bar and reports the error in `status`, then recovers cleanly as soon as you undo the mistake.

### Troubleshooting

- `.\tools\dev.ps1 status` exits with `0` while the bar is running (printing any shell errors) and `2` when no bar is active. See the [wakuc docs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md) for details.
- If waku refuses to load the shell, run `waku --safe` to start its built-in fallback bar.
- Live reload only watches `.qml` and `qmldir` files. If you edit a `.json` file, stop and restart the trial to pick up the change.

## Installer Builds

Run `.\tools\dev.ps1 installer` from the root of the clone. It verifies the waku, font, and wallpaper assets, then builds both a full installer and a smaller [update installer](../INSTALL.md#upgrades) in `installer\build\<architecture>`.

| Option | Result |
| --- | --- |
| *(none)* | Builds an x64 installer labeled **Development**. |
| `-Architecture arm64` | Builds an ARM64 installer. Run `rustup target add aarch64-pc-windows-msvc` first and make sure the ARM64 MSVC tools are installed in Visual Studio Installer. |
| `-Type release` | Labels the build with the Aeos version from `agent/Cargo.toml`. |
| `-Type nightly` | Labels the build with the commit date and hash. |

Release and Nightly builds require the full Git history and a clean working tree with no uncommitted changes to tracked files. Development builds never self-update, so build a Nightly installer if you need to test the update flow.

## Testing Installers

Always test installers inside a disposable Windows 11 virtual machine with a snapshot you can roll back to. Review [INSTALL.md](../INSTALL.md) beforehand so you know what setup modifies and how to undo it.

A few handy checks when testing an installation or upgrade:

- Click **View log** on the final page of the installer to open the setup log, which is also saved in `%TEMP%` as `Setup Log <date> #<number>.txt`.
- Check `%ProgramFiles%\aeos\setup.log` if an upgrade rolled back to a previous version, and `%LOCALAPPDATA%\aeos\setup.log` if any per-user setup steps failed.
- Run `& "$env:ProgramFiles\aeos\aeosctl.exe" status` to verify that both the agent and shell are healthy.
- Run `& "$env:ProgramFiles\aeos\aeosctl.exe" logs` to bundle the setup logs along with the [agent and shell logs](../INSTALL.md#logs) into a single zip file.
- While the installed shell is idle, there should only be one `aeosctl watch` process running. Try reloading the shell and make sure the old process exits cleanly. When testing an upgrade, confirm that setup can replace `aeosctl.exe` once the agent stops.
