<p align="center">
  <img src="icons/aeos.svg" width="128" alt="Aeos logo">
</p>

<h1 align="center">Aeos</h1>
<p align="center">
  <b>AY-ohs · /ˈeɪ.oʊs/</b>
</p>

<p align="center">
  A desktop shell for Windows 11 built on <a href="https://github.com/JanDeDobbeleer/waku">waku</a>.
</p>

<p align="center">
  <a href="https://github.com/aileks/aeos/releases"><img src="https://img.shields.io/github/v/release/aileks/aeos?include_prereleases&filter=v*&label=latest" alt="Latest release"></a>
</p>

> [!WARNING]
> Aeos is in beta and under active development. Expect bugs and changes between releases. Check the [known issues](docs/KNOWN_ISSUES.md) before installing. See the [changelog](CHANGELOG.md) for what changed in each release.

> [!CAUTION]
> Aeos hides the Windows taskbar, tiles windows, and handles keyboard shortcuts. An agent runs with administrator rights at sign-in. Optional changes start disabled and can include removing built-in apps. Review [INSTALL.md](INSTALL.md) before installing.

## Install

Download the installer for your PC from the [releases page](https://github.com/aileks/aeos/releases). Choose the newest beta. Aeos Nightly includes changes between releases and can have more bugs. See [INSTALL.md](INSTALL.md) for specific information.

## Undoing Changes

Press <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Backspace</kbd> to disable Aeos shortcuts, tiling, and workspace switching for the current session. The agent tries to show hidden windows and the Windows taskbar. See [Undoing Changes](INSTALL.md#undoing-changes) for recovery and uninstall options.

## Local Development

Use Windows 11 with Git and PowerShell 7. Install the tools for the checks you want to run.

| Checks | Requirements |
| --- | --- |
| Shell | Python 3.13 |
| Installer | jq |
| Agent | Visual Studio C++ Build Tools, the Windows SDK, and stable Rust MSVC with rustfmt and Clippy |

For all checks, open PowerShell 7 (`pwsh`) at the root of the clone and run both commands.

```powershell
.\tools\dev.ps1 setup
.\tools\dev.ps1 check
```

Setup installs Qt in `%LOCALAPPDATA%\aeos-dev\qt`. The first shell check downloads and verifies waku's QML types. You can run the checks without installing Aeos or waku.

To work on just one part, add `shell`, `installer`, or `agent` to both commands. For example, run `.\tools\dev.ps1 setup shell` and then `.\tools\dev.ps1 check shell`.

| Command | What It Does |
| --- | --- |
| `.\tools\dev.ps1 run` | Start a trial with live reload. Follow [First Run](INSTALL.md#first-run) to install waku and the font first. |
| `.\tools\dev.ps1 status` | Check the trial from a second terminal. |
| `.\tools\dev.ps1 stop` | Stop the trial. |
| `.\tools\dev.ps1 installer` | Build the x64 installers with Inno Setup 6. See [Installer Builds](INSTALL.md#installer-builds) for ARM64 and other options. |

A trial keeps the Windows taskbar visible and saves changes in memory. It can still control a running Aeos agent.

## License

Aeos is licensed under the [GNU General Public License v3.0](LICENSE).
