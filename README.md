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
  <a href="https://github.com/aileks/aeos/releases/tag/nightly"><img src="https://img.shields.io/github/last-commit/aileks/aeos/nightly?label=nightly" alt="Latest Nightly"></a>
  <a href="https://github.com/aileks/aeos/actions/workflows/build.yml?query=branch%3Amain"><img src="https://img.shields.io/github/actions/workflow/status/aileks/aeos/build.yml?branch=main&label=nightly%20build" alt="Nightly build status"></a>
</p>

> [!WARNING]
> Aeos is a release candidate for 1.0 and under active development. Expect bugs and changes between releases. Check the [known issues](docs/KNOWN_ISSUES.md) before installing. See the [changelog](CHANGELOG.md) for what changed in each release.

> [!CAUTION]
> Aeos hides the Windows taskbar, tiles windows, and handles keyboard shortcuts. An agent runs with administrator rights at sign-in. Optional changes start disabled and can include removing built-in apps. Review [INSTALL.md](INSTALL.md) before installing.

## Install

Download the installer for your PC from the [releases page](https://github.com/aileks/aeos/releases). Choose the newest release. Aeos Nightly includes changes between releases and can have more bugs. See [Installing](INSTALL.md#installing) for the steps.

## Undoing Changes

Press <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Backspace</kbd> to disable Aeos shortcuts, tiling, and workspace switching for the current session. The agent tries to show hidden windows and the Windows taskbar. See [Undoing Changes](INSTALL.md#undoing-changes) for recovery and uninstall options.

## Local Development

Required tools:
- PowerShell 7
- Python 3.13 or later
- [`jq`](https://github.com/jqlang/jq)
- Inno Setup 6
- Rust MSVC (stable)
- Visual Studio C++ Build Tools

To install them with winget, run both commands, then open a new terminal.

```pwsh
winget install -e Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install -e Git.Git Microsoft.PowerShell Python.Python.3.13 jqlang.jq JRSoftware.InnoSetup Rustlang.Rustup
```

For all checks, open PowerShell 7 (`pwsh`) at the root of the clone and run both commands.

```pwsh
.\tools\dev.ps1 setup
.\tools\dev.ps1 check
```

Setup installs Qt in `%LOCALAPPDATA%\aeos-dev\qt`. The first shell check downloads and verifies waku's QML types. You can run the checks without installing Aeos or waku.

To work on just one part, add `shell`, `installer`, or `agent` to both commands. For example, run `.\tools\dev.ps1 setup shell` and then `.\tools\dev.ps1 check shell`.

| Command | What It Does |
| --- | --- |
| `.\tools\dev.ps1 run` | Start a trial with live reload. [Install waku and the font](docs/DEVELOPMENT.md#before-the-first-trial) first. |
| `.\tools\dev.ps1 status` | Check the trial from a second terminal. |
| `.\tools\dev.ps1 stop` | Stop the trial. |
| `.\tools\dev.ps1 installer` | Build the x64 installers. |

See [Development](docs/DEVELOPMENT.md) for trial runs, other installer builds, and installer testing.

## Acknowledgements

Aeos comes with waku and the Iosevka NF font. Setup copies their licenses to `%ProgramFiles%\aeos`.

| Project | License |
| --- | --- |
| [waku](https://github.com/JanDeDobbeleer/waku) by Jan De Dobbeleer | [MIT](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/LICENSE) |
| [Iosevka](https://github.com/be5invis/Iosevka) by Belleve Invis | [SIL Open Font License 1.1](https://github.com/ryanoasis/nerd-fonts/blob/v3.5.1/patched-fonts/Iosevka/LICENSE.md) |
| [Nerd Fonts](https://github.com/ryanoasis/nerd-fonts), for the icons in Iosevka NF | [MIT and SIL Open Font License 1.1](https://github.com/ryanoasis/nerd-fonts/blob/v3.5.1/LICENSE) |

These projects made the themes and wallpapers:

| Theme | Colors | Wallpapers |
| --- | --- | --- |
| Catppuccin | [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin) | [zhichaoh/catppuccin-wallpapers](https://github.com/zhichaoh/catppuccin-wallpapers) |
| Dracula | [dracula/dracula-theme](https://github.com/dracula/dracula-theme) | [dracula/wallpaper](https://github.com/dracula/wallpaper) |
| Gruvbox | [morhetz/gruvbox](https://github.com/morhetz/gruvbox) | [AngelJumbo/gruvbox-wallpapers](https://github.com/AngelJumbo/gruvbox-wallpapers) |
| Rosé Pine | [rose-pine/rose-pine-theme](https://github.com/rose-pine/rose-pine-theme) | [rose-pine/wallpapers](https://github.com/rose-pine/wallpapers) |
| Tokyo Night | [folke/tokyonight.nvim](https://github.com/folke/tokyonight.nvim) | [tokyo-night/wallpapers](https://github.com/tokyo-night/wallpapers) |

## License

Aeos is licensed under the [GNU General Public License v3.0](LICENSE).
