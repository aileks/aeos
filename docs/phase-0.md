# Phase 0: Structure and Docs

Status: the minimal bar passed lint and the Windows first-run checks on Windows 11 build 26300.10253 with one display and two virtual desktops.

## Goal

Set up the repo so later phases have a fixed place for everything. Put the built-in color themes and the type and size values in one module. Prove the structure and the theme wiring with a minimal top bar (workspaces and a clock). Write the docs for every phase.

## Scope

- Repo layout and module structure.
- `Colors` (the active theme's colors by role), `themes.js` (the built-in themes) and `Tokens` (type and sizes).
- `theme.qml`, so what waku draws itself matches aeos.
- A top bar on every screen: workspaces on the left, clock on the right.
- `tools/lint.sh` for checking the QML and JavaScript.
- These docs, [decisions.md](decisions.md), and the [README](../README.md).

## Layout

The repo root is the waku config home: waku is started with `--config-home` pointing at it.

```
shell.qml                  ShellRoot: one top Panel per screen and what goes in it
theme.qml                  ThemeSpec filled from Colors and Tokens, for what waku draws itself
WAKU_VERSION               the waku release aeos targets (0.13.4)
modules/Aeos/Theme/        module Aeos.Theme
  Colors.qml               singleton: the active theme's colors, by role
  themes.js                the built-in themes, data only
  Tokens.qml               singleton: type and sizes
modules/Aeos/Bar/          module Aeos.Bar
  BarSections.qml          start, center and end groups of a bar
  BarClock.qml             date and time
  BarWorkspaces.qml        Windows virtual desktops as pills
tools/lint.sh              qmlformat and qmllint against waku's type files
docs/                      one file per phase, plus decisions.md
```

## Structure Rules

- waku adds `<config home>/modules` to the QML import path ([architecture: user-built QML plugins](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md#user-built-qml-plugins)). aeos code therefore lives in named modules under `modules/Aeos/<Area>/`, each with a `qmldir`, and is imported as `import Aeos.<Area>`. Later areas: `Ui`, `Settings`, `Services`, `Overlays`.
- Pure logic and data (settings merging, calculations, filters, the theme list) go in `.js` libraries or in QML files that don't import waku. Only that code can be tested without waku running: waku's type files describe its modules but contain no runtime.
- aeos does not import `waku.widgets` or `Quickshell`. It builds its own widgets on waku's engine types (`waku`) and data sources (`waku.services`, always imported `as S`).
- File names never reuse a waku type name, including the 1.x names `Bar` and `BarLayout` that waku 2.0 removed ([building: 1.x to 2.0 names](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/building.md)). That is also why the color singleton is `Colors`, not `Theme`: `Theme` is waku's own singleton. Shadowing rules are in [shells.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#singleton-transformwatcher-and-name-shadowing).
- The bar uses waku's `Panel` preset (one `PanelWindow` per matching screen) with aeos's own `BarSections`. waku's `PanelLayout` is not used: most of it draws "island" backgrounds aeos doesn't need.

## Colors, Themes and Tokens

The data flows one way:

- `themes.js` → `Colors` → aeos components.
- `Tokens` → aeos components.
- `Colors` and `Tokens` → `theme.qml` → waku's `Theme`, which styles waku's own drawing: the error pill after a failed reload, tooltips and `waku.PopupWindow`.

aeos components read `Colors` and `Tokens`, never waku's `Theme`. `Colors` picks the active theme from `themes.js`. In phase 0 that is always the default theme, Dustveil. The theme picker and custom colors come in [phase 2](phase-2.md#settings-window).

`theme.qml` must have a `ThemeSpec` at its root. waku copies only ThemeSpec's own properties into `Theme`, so aeos-specific values cannot live there ([theme.h](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/host/qml/theme.h), [Customization](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Customization.md#set-a-theme)). On a reload waku clears QML singletons before it applies the theme, so edits to `Colors`, `themes.js` and `Tokens` are picked up.

### Color Roles

Every theme sets every role. `Colors.qml` declares the list; add a role there and in every theme together.

| Role | Use |
| --- | --- |
| `bar` | the bar's background (opaque, no Windows backdrop) |
| `surface` | popups and panels |
| `hover` | a hovered item, on the bar or on a surface |
| `selection` | a focused or selected item, such as the current workspace |
| `border` | separators and outlines |
| `text` | normal text |
| `textMuted` | readable secondary text, such as an empty workspace |
| `accent` | emphasis, such as the current workspace's text |
| `textOnAccent` | text on an accent fill |
| `error`, `warning`, `success` | states |

### Built-in Themes

Each theme ships its main dark variant, plus its light variant where one exists. Values come from each theme's official palette.

| Id | Theme | Source | Accent |
| --- | --- | --- | --- |
| `dustveil` | Dustveil (default) | aeos's own | accent |
| `catppuccin-mocha`, `catppuccin-latte` | Catppuccin Mocha, Latte | [catppuccin/palette](https://github.com/catppuccin/palette), [style guide](https://github.com/catppuccin/catppuccin/blob/main/docs/style-guide.md) | mauve |
| `rose-pine`, `rose-pine-dawn` | Rosé Pine, Rosé Pine Dawn | [palette](https://rosepinetheme.com/palette/ingredients/) | iris |
| `tokyo-night`, `tokyo-night-day` | Tokyo Night Night, Day | [tokyonight.nvim extras](https://github.com/folke/tokyonight.nvim/tree/main/extras/lua) | blue |
| `gruvbox-dark`, `gruvbox-light` | Gruvbox Dark, Light (medium contrast) | [gruvbox.vim](https://github.com/morhetz/gruvbox/blob/master/colors/gruvbox.vim) | yellow |
| `dracula`, `alucard` | Dracula, Alucard | [Dracula spec](https://draculatheme.com/spec) | purple |

How each theme's palette maps to the roles:

- `bar`: the theme's secondary or status-line background where it has one (Catppuccin mantle, Tokyo Night bg_dark, Gruvbox hard/soft background, Dracula Background Dark). Otherwise its main background. Alucard uses its main background, because its darker backgrounds are almost the same as its selection color.
- `surface`: the theme's popup or main background.
- `hover` and `selection`: the next steps up the theme's highlight or surface scale, so both show on the bar and on a surface.
- `border`: the theme's inactive-border or divider color.
- `textMuted`: the theme's subtext or subtle color.
- `accent`: the color the theme uses for focus, or its most common UI accent. `textOnAccent`: the theme's background color with the best contrast on it.
- `error`, `warning`, `success`: the theme's own state colors. Gruvbox uses orange for warnings because its accent is yellow.

Some light variants have lower text contrast than the dark ones. That is how those themes are designed; aeos keeps their values.

### Type and Sizes

`fontFamily` is Iosevka NF. The sizes are waku's own `ThemeSpec` and `Panel` defaults: `fontPixelSize` 13, `smallFontPixelSize` 12, `pillHeight` 24, `pillSpacing` 4 (waku's Workspaces gap), `radius` 12 (half the pill height, waku's fully rounded look), `padding` 10, `spacing` 12. The one exception is `barHeight`: 30, chosen by the maintainer, where waku's default is 40.

The icon size (16) comes from waku's Taskbar. Overlay dimensions (640 by 420) and row height (36) come from its launcher example. Popup width (360) comes from its ControlCenter.

### theme.qml Mappings

`text`, `surface` (from `bar`), `accent`, `warn` (from `error`), `good` (from `success`), `caution` (from `warning`), `popupSurface` (from `surface`), `popupBorder` (from `border`), `fontFamily`, `fontSize`, `smallFontSize`, `pillHeight`, `radius`, `padding` and `spacing`.

It leaves ThemeSpec's `onAccent` alone. In QML a name that starts with `on` and a capital letter reads as a signal handler (qmllint flags it on a declared property). aeos uses no built-in widget that needs it.

## The Bar

`shell.qml` declares one `Panel` on the top edge of every screen. `exclusive: true` reserves its height in the work area: `Panel` defaults to `false` ([QML reference](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/QML-reference.md#common-types)). waku sizes a window's content to the window, so `BarSections` sets no size of its own.

- `BarClock` uses a Qt timer aligned to the next minute with the same 20 ms allowance as waku's Clock. This also lets the clock run in Qt without waku.
- `BarWorkspaces`: the `S.Workspaces` service. Virtual desktops belong to no monitor, so the service lists one entry with handle 0 that every bar shows ([workspaces design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/workspaces/design.md)). A `ScriptModel` keyed by `id` updates the pills in place. A click calls `S.Workspaces.focus`, the wheel calls `focusNext` and `focusPrevious`. Modeled on waku's built-in [Workspaces.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/workspaces/qml/Workspaces.qml).

## Facts About waku

Checked against v0.13.4 ([release](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4)), the latest release on 2026-12-10. waku is built with Qt 6.12.0 ([building](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/building.md)).

- Config home order: `--config-home`, then `WAKU_CONFIG_HOME`, then `%USERPROFILE%\.config\waku` ([Installation](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md#customise)).
- A saved `.qml` or `qmldir` file reloads the shell only when waku runs with `--watch`; otherwise run `wakuc reload`. Writing any other file (JSON, `keys.conf`) never reloads the shell ([waku flags](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/waku.md#options), [shells.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#singleton-transformwatcher-and-name-shadowing)).
- waku checks every `qmldir` under the config home for plugin lines before a reload ([architecture](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md#user-built-qml-plugins)). Keep foreign module folders, such as waku's type files, out of the repo.
- Input masks are enforced by polling the cursor, with a 6 px pad; give click targets a few pixels of slack ([shells.md: masks](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#input-regions-mask)).
- `waku.PopupWindow` is themed; `Quickshell.PopupWindow` is bare ([shells.md: PopupWindow](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#popupwindow)). Only the Basic style of Qt Quick Controls ships ([shells.md: Controls](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#qt-quick-controls)).
- Workspaces are Windows virtual desktops, the only provider. The tiler is built in. waku's docs say it is on by default, but on the pinned release it reports `enabled=no` until the shell sets `S.Tiling.enabled = true`, which `shell.qml` does; `wakukeys` starts with waku when `keys.conf` exists, which Aeos stopped using with the [keyboard hook](os-changes.md#keyboard-hook) ([wakuc: tiling](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#window-tiling), [wakukeys](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakukeys.md)).
- The MSIX contains an App Installer file and may update itself ([Installation: updates](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md#updates)). Compare the installed version with `WAKU_VERSION`.

## Lint

`tools/lint.sh` runs `qmlformat` and `qmllint` over every tracked or unignored `.qml` and `.js` file. On its first run the script downloads `waku-qml-types.zip` for `WAKU_VERSION`, checks its SHA-256 against the release's `checksums.txt`, and caches it in `~/.cache/aeos/`. It needs Git, Bash, curl, diff, sha256sum, and either unzip or Windows tar. See [qmllint](https://doc.qt.io/qt-6/qtqml-tooling-qmllint.html) and [qmlformat](https://doc.qt.io/qt-6/qtqml-tooling-qmlformat.html).

It needs Qt 6's QML tools, `qmlformat` and `qmllint`, on `PATH` or in the folder `QT_BIN` names. PySide6 ships both in its package folder, and PySide6-Essentials 6.12.1 matches the Qt minor version waku is built with (6.12). This is what phase 0 was checked with:

1. Install `PySide6-Essentials==6.12.1` with pip, in an environment outside the repo. Its package folder contains `qmldir` files, which waku would scan if they were inside the config home.
2. Point `QT_BIN` at the package folder. `python -c "import os, PySide6; print(os.path.dirname(PySide6.__file__))"` prints it.

Then:

```sh
tools/lint.sh             # exits non-zero on any format diff or qmllint warning
qmlformat -i <file>       # fix formatting in place ("$QT_BIN/qmlformat" if the tools aren't on PATH)
```

What was checked in phase 0, with Qt 6.12.1 from PySide6:

- waku's own [examples/config](https://github.com/JanDeDobbeleer/waku/tree/v0.13.4/examples/config) lints clean with the same flags, so the tools read waku's types correctly.
- aeos lints clean.
- Deliberate typos are flagged: a token name, a `SystemClock` enum value, an `S.Workspaces` method, and a `Panel` property.
- `Aeos.Theme` loads in a QML engine with the expected values, and every built-in theme sets every role with a valid color.

On Windows, use Git Bash. The script detects PySide6 in the environment below. It uses Windows tar when unzip is missing and ignores line-ending differences in formatter output.

```powershell
$venv = "$env:LOCALAPPDATA\aeos-dev\qt"
python -m venv $venv
& "$venv\Scripts\python.exe" -m pip install PySide6-Essentials==6.12.1
& "$env:ProgramFiles\Git\bin\bash.exe" tools/lint.sh
```

## Done When

- `tools/lint.sh` passes. (Done.)
- The [first run on Windows](../README.md#first-run) passes. Checked the font and colors, clock rollover, desktop clicks and wheel, reload, themed error pill, recovery and quit. Multiple displays remain untested.

## Links

- waku docs: [shells.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md), [architecture.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md), [building.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/building.md), [logging.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md), [wiki pages](https://github.com/JanDeDobbeleer/waku/tree/v0.13.4/docs/wiki)
- [Quickshell type docs](https://quickshell.org/docs/types/) for the shared types
