# Phase 0: structure and docs

Status: written and linted on Linux. Not yet run on Windows.

## Goal

Set up the repo so later phases have a fixed place for everything. Wire the dustveil palette into one token file. Prove the structure and the theme wiring with a minimal top bar (workspaces and a clock). Write the docs for every phase.

## Scope

- Repo layout and module structure.
- `Dustveil` (the palette) and `Tokens` (aeos's colours, type and sizes).
- `theme.qml`, so what waku draws itself matches aeos.
- A top bar on every screen: workspaces on the left, clock on the right.
- `tools/lint.sh` for checking the QML on Linux.
- These docs, [decisions.md](decisions.md), and the [README](../README.md).

## Layout

The repo root is the waku config home: waku is started with `--config-home` pointing at it.

```
shell.qml                  ShellRoot: one top Panel per screen and what goes in it
theme.qml                  ThemeSpec filled from Tokens, for what waku draws itself
WAKU_VERSION               the waku release aeos targets (0.13.4)
modules/Aeos/Theme/        module Aeos.Theme
  Dustveil.qml             singleton: the dustveil palette, data only
  Tokens.qml               singleton: aeos colours, type and sizes
modules/Aeos/Bar/          module Aeos.Bar
  BarSections.qml          start, center and end groups of a bar
  BarClock.qml             date and time
  BarWorkspaces.qml        Windows virtual desktops as pills
tools/lint.sh              qmlformat and qmllint against waku's type files
docs/                      one file per phase, plus decisions.md
```

## Structure rules

- waku adds `<config home>/modules` to the QML import path ([architecture: user-built QML plugins](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md#user-built-qml-plugins)). aeos code therefore lives in named modules under `modules/Aeos/<Area>/`, each with a `qmldir`, and is imported as `import Aeos.<Area>`. Later areas: `Ui`, `Settings`, `Services`, `Overlays`.
- Pure logic (settings merging, calculations, filters) goes in `.js` libraries or in QML files that don't import waku. Only that code can run in tests on Linux: waku's type files describe its modules but contain no runtime.
- aeos does not import `waku.widgets` or `Quickshell`. It builds its own widgets on waku's engine types (`waku`) and data sources (`waku.services`, always imported `as S`).
- File names never reuse a waku type name, including the 1.x names `Bar` and `BarLayout` that waku 2.0 removed ([building: 1.x to 2.0 names](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/building.md)). Shadowing rules are in [shells.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#singleton-transformwatcher-and-name-shadowing).
- The bar uses waku's `Panel` preset (one `PanelWindow` per matching screen) with aeos's own `BarSections`. waku's `PanelLayout` is not used: most of it draws "island" backgrounds aeos doesn't need.

## Theme wiring

The data flows one way:

- `Dustveil` → `Tokens` → aeos components.
- `Tokens` → `theme.qml` → waku's `Theme`, which styles waku's own drawing: the error pill after a failed reload, tooltips and `waku.PopupWindow`.

aeos components read `Tokens` only, never waku's `Theme`. Only `Tokens.qml` reads `Dustveil`.

`theme.qml` must have a `ThemeSpec` at its root. waku copies only ThemeSpec's own properties into `Theme`, so aeos-specific values cannot live there ([theme.h](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/host/qml/theme.h), [Customization](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Customization.md#set-a-theme)). On a reload waku clears QML singletons before it applies the theme, so edits to `Tokens.qml` are picked up.

`Dustveil.qml` is a hand copy of `PALETTE` in the dustveil repo's `scripts/palette.py` at commit `5c9fb3a`, with names in camelCase. When the palette changes, copy it again and update the commit in the file's header.

Colour roles follow dustveil's README and `docs/design.md` (focused workspace text uses `accent`; readable muted text uses `ui_muted` or lighter; focus uses neutral surfaces):

| Token | Dustveil | Use |
| --- | --- | --- |
| `barBackground` | `waybarBg` | the bar, opaque, no backdrop |
| `text` | `foreground` | normal text |
| `textMuted` | `uiMuted` | readable muted text |
| `accent` | `accent` | focused workspace text |
| `textOnAccent` | `accentFgNeutral` | text on accent fills |
| `focusBackground` | `selection` | focused item background |
| `hoverBackground` | `surface` | hovered item background |
| `border` | `border` | separators and outlines |
| `popupBackground` | `surface` | popups |
| `error`, `warning`, `success` | same names | states |

Type and sizes: `fontFamily` is Iosevka. The sizes are waku's own `ThemeSpec` and `Panel` defaults: `fontPixelSize` 13, `smallFontPixelSize` 12, `barHeight` 40, `pillHeight` 24, `pillSpacing` 4 (waku's Workspaces gap), `radius` 12 (half the pill height, waku's fully rounded look), `padding` 10, `spacing` 12.

`theme.qml` sets `text`, `surface`, `accent`, `warn`, `good`, `caution`, `popupSurface`, `popupBorder`, `fontFamily`, `fontSize`, `smallFontSize`, `pillHeight`, `radius`, `padding` and `spacing` from the tokens. It leaves ThemeSpec's `onAccent` alone. In QML a name that starts with `on` and a capital letter reads as a signal handler (qmllint flags it on a declared property). aeos uses no built-in widget that needs it.

## The bar

`shell.qml` declares one `Panel` on the top edge of every screen. `exclusive: true` reserves its height in the work area: `Panel` defaults to `false` ([QML reference](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/QML-reference.md#common-types)). waku sizes a window's content to the window, so `BarSections` sets no size of its own.

- `BarClock`: `Qt.formatDateTime` of a waku `SystemClock` at minute precision, in waku's default clock format.
- `BarWorkspaces`: the `S.Workspaces` service. Virtual desktops belong to no monitor, so the service lists one entry with handle 0 that every bar shows ([workspaces design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/workspaces/design.md)). A `ScriptModel` keyed by `id` updates the pills in place. A click calls `S.Workspaces.focus`, the wheel calls `focusNext` and `focusPrevious`. Modelled on waku's built-in [Workspaces.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/workspaces/qml/Workspaces.qml).

## waku facts this relies on

Checked against v0.13.4 ([release](https://github.com/JanDeDobbeleer/waku/releases/tag/v0.13.4)), the latest release on 2026-12-10. waku is built with Qt 6.12.0 ([building](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/building.md)).

- Config home order: `--config-home`, then `WAKU_CONFIG_HOME`, then `%USERPROFILE%\.config\waku` ([Installation](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md#customise)).
- A saved `.qml` or `qmldir` file reloads the shell only when waku runs with `--watch`; otherwise run `wakuc reload`. Writing any other file (JSON, `keys.conf`) never reloads the shell ([waku flags](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/waku.md#options), [shells.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#singleton-transformwatcher-and-name-shadowing)).
- waku checks every `qmldir` under the config home for plugin lines before a reload ([architecture](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md#user-built-qml-plugins)). Keep foreign module folders, such as waku's type files, out of the repo.
- Input masks are enforced by polling the cursor, with a 6 px pad; give click targets a few pixels of slack ([shells.md: masks](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#input-regions-mask)).
- `waku.PopupWindow` is themed; `Quickshell.PopupWindow` is bare ([shells.md: PopupWindow](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#popupwindow)). Only the Basic style of Qt Quick Controls ships ([shells.md: Controls](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#qt-quick-controls)).
- Workspaces are Windows virtual desktops, the only provider. The tiler is built in and on by default; `wakukeys` starts with waku when `keys.conf` exists ([wakuc: tiling](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#window-tiling), [wakukeys](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakukeys.md)).
- The MSIX contains an App Installer file and may update itself ([Installation: updates](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md#updates)). Compare the installed version with `WAKU_VERSION`.

## Checking the QML on Linux

`tools/lint.sh` runs `qmlformat` (format and syntax) and `qmllint` (types) over every `.qml` file in the repo. qmllint resolves waku's types from `waku-qml-types.zip`, which each waku release ships: `qmldir`, `.qmltypes` and the QML sources of `waku`, `waku.services`, `waku.widgets` and the `Quickshell` modules. The script downloads the zip for `WAKU_VERSION`, checks its SHA-256 against the release's `checksums.txt`, and caches it in `~/.cache/aeos/`. Setup and commands are in the [README](../README.md#lint-on-linux). Tool docs: [qmllint](https://doc.qt.io/qt-6/qtqml-tooling-qmllint.html), [qmlformat](https://doc.qt.io/qt-6/qtqml-tooling-qmlformat.html).

What was checked in phase 0, with Qt 6.12.1 from PySide6:

- waku's own [examples/config](https://github.com/JanDeDobbeleer/waku/tree/v0.13.4/examples/config) lints clean with the same flags, so the tools read waku's types correctly.
- aeos lints clean.
- Deliberate typos are flagged: a token name, a `SystemClock` enum value, an `S.Workspaces` method, and a `Panel` property.
- `Aeos.Theme` loads in a QML engine with the expected values.

What Linux cannot check: data from Windows services (typed `var`), work-area reservation, DPI, fonts, and whether `theme.qml` resolves `import Aeos.Theme` at runtime. That is the first Windows run.

## Done when

- `tools/lint.sh` passes. (Done.)
- The first Windows run in the [README](../README.md#first-run-on-windows) passes every check listed there.

## Links

- waku docs: [shells.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md), [architecture.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md), [building.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/building.md), [logging.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md), [wiki pages](https://github.com/JanDeDobbeleer/waku/tree/v0.13.4/docs/wiki)
- [Quickshell type docs](https://quickshell.org/docs/types/) for the shared types
