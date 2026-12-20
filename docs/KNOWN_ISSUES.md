# Known Issues

Open reports still need investigation, reproduction, or installed verification. See the [Beta 6 release notes](release-notes/1.0.0-beta.6.md) for fixes included in that release.

## Installation and Builds

- **Fullscreen borderless games can come to the front after uninstall or upgrade.** Leave a fullscreen game on a hidden workspace, then uninstall or upgrade. Aeos sends restored windows behind visible ones, but the game may raise itself when shown. Alt+Tab still switches away from it.

## Workspaces and Tiling

- **The bar can highlight the previous workspace after an app shortcut switches workspaces.** Open an app on one workspace, switch to another workspace, and press a shortcut set to launch the app. The existing window receives focus and Aeos switches to its workspace, but the bar still highlights the previous workspace.

## Themes and Wallpaper

- **Theme sync can paint a solid band behind title bar controls.** On the installed beta on Windows 11 x64, enable themed title bars and the focus border with Dustveil. Open Notepad and Task Manager. Screenshots show a `#171717` band behind the tabs and search box. The rest of each window keeps its own colors (`#202020` to `#2c2c2c`). The `#d6c99a` focus border appears along the top and, in Task Manager, the left edge. `DWMWA_CAPTION_COLOR` may be painting over app content. The cause is unconfirmed.
