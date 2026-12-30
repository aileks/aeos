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
> Aeos is under active development, so expect bugs and occasional breaking changes between releases. Take a look at the [known issues](docs/KNOWN_ISSUES.md) before installing.

> [!CAUTION]
> Aeos hides the Windows taskbar, tiles your windows, and manages global keyboard shortcuts using a background helper that runs with administrator rights when you sign in. Optional Windows tweaks are off by default, though some can remove built-in apps if you enable them. Read [INSTALL.md](INSTALL.md) before you install.

## Install

Download the installer for your PC from the [releases page](https://github.com/aileks/aeos/releases). For most people, the newest standard release is the best choice. Aeos Nightly includes bleeding-edge changes between releases and is more likely to have bugs. Follow the [installation steps](INSTALL.md#installing) to get set up.

## Undoing Changes

If you ever need to get back to the standard Windows desktop without signing out, press <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Backspace</kbd>. Aeos will restore any hidden windows and bring back the Windows taskbar, then stay off until you start it again or sign back in. For more recovery and uninstall options, see [Undoing Changes](INSTALL.md#undoing-changes).

## Local Development

To build and test Aeos locally, you'll need:

- PowerShell 7
- Python 3.13 or later
- [`jq`](https://github.com/jqlang/jq)
- Inno Setup 6
- Rust MSVC (stable)
- Visual Studio C++ Build Tools

You can install everything with `winget` by running these two commands and then opening a fresh terminal:

```pwsh
winget install -e Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install -e Git.Git Microsoft.PowerShell Python.Python.3.13 jqlang.jq JRSoftware.InnoSetup Rustlang.Rustup
```

To set up the dev environment and run the full check suite, open PowerShell 7 (`pwsh`) at the root of the repository and run:

```pwsh
.\tools\dev.ps1 setup
.\tools\dev.ps1 check
```

Setup installs Qt into `%LOCALAPPDATA%\aeos-dev\qt`, and the first shell check downloads and verifies waku's QML types. You don't need Aeos or waku installed on your machine to run these checks.

If you're only working on one component, pass `shell`, `installer`, or `agent` to either command. For example, `.\tools\dev.ps1 setup shell` followed by `.\tools\dev.ps1 check shell`.

| Command | What It Does |
| --- | --- |
| `.\tools\dev.ps1 run` | Starts a live-reloading trial of the shell. [Install waku and the font](docs/DEVELOPMENT.md#before-the-first-trial) first. |
| `.\tools\dev.ps1 status` | Checks whether the trial is running and shows any shell errors (run from a second terminal). |
| `.\tools\dev.ps1 stop` | Stops the running trial. |
| `.\tools\dev.ps1 installer` | Builds the x64 installers. |

See [Development](docs/DEVELOPMENT.md) for more on trial runs, ARM64 and release installer builds, and testing installers safely.

## Acknowledgements

Aeos bundles waku and the Iosevka Nerd Font. The installer also copies their licenses to `%ProgramFiles%\aeos`.

| Project | License |
| --- | --- |
| [waku](https://github.com/JanDeDobbeleer/waku) by Jan De Dobbeleer | [MIT](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/LICENSE) |
| [Iosevka](https://github.com/be5invis/Iosevka) by Belleve Invis | [SIL Open Font License 1.1](https://github.com/ryanoasis/nerd-fonts/blob/v3.5.1/patched-fonts/Iosevka/LICENSE.md) |
| [Nerd Fonts](https://github.com/ryanoasis/nerd-fonts), for the icons in Iosevka NF | [MIT and SIL Open Font License 1.1](https://github.com/ryanoasis/nerd-fonts/blob/v3.5.1/LICENSE) |

The built-in themes and wallpapers come from these projects:

| Theme | Colors | Wallpapers |
| --- | --- | --- |
| Catppuccin | [catppuccin/catppuccin](https://github.com/catppuccin/catppuccin) | [zhichaoh/catppuccin-wallpapers](https://github.com/zhichaoh/catppuccin-wallpapers) |
| Dracula | [dracula/dracula-theme](https://github.com/dracula/dracula-theme) | [dracula/wallpaper](https://github.com/dracula/wallpaper) |
| Gruvbox | [morhetz/gruvbox](https://github.com/morhetz/gruvbox) | [AngelJumbo/gruvbox-wallpapers](https://github.com/AngelJumbo/gruvbox-wallpapers) |
| Rosé Pine | [rose-pine/rose-pine-theme](https://github.com/rose-pine/rose-pine-theme) | [rose-pine/wallpapers](https://github.com/rose-pine/wallpapers) |
| Tokyo Night | [folke/tokyonight.nvim](https://github.com/folke/tokyonight.nvim) | [tokyo-night/wallpapers](https://github.com/tokyo-night/wallpapers) |

## License

Aeos is licensed under the [GNU General Public License v3.0](LICENSE).
