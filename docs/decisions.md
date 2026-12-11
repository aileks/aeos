# Decisions

Choices made while planning aeos on 2026-12-10, with the reason for each. When a decision changes, edit it here and in the phase doc it affects.

## Phases

- **Phase 0: structure and docs.** Repo layout, theme wiring, a minimal bar, lint, these docs. See [phase-0.md](phase-0.md).
- **Phase 1: daily driver.** The minimum to replace the Windows taskbar day to day. See [phase-1.md](phase-1.md).
- **Phase 2: polish.** Settings UI and the gaps phase 1 leaves. See [phase-2.md](phase-2.md).
- **Phase 3: extras.** Nice-to-haves. See [phase-3.md](phase-3.md).

Reason: splitting by readiness means aeos becomes usable as early as possible.

## Platform and engine

- **Windows only, on waku.** aeos targets waku directly (`import waku`, `waku.services`). No Linux or Quickshell compatibility.
- **Pinned waku version.** `WAKU_VERSION` names the release; lint and the installer use it. Reason: the QML is checked against that release's type files ([waku releases](https://github.com/JanDeDobbeleer/waku/releases)).
- **Tiler: waku's built-in tiler**, driven by keys through `wakukeys` and a `keys.conf`. Reason: it is waku's default and what waku-ports use ([tiling design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/design.md), [wakukeys](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakukeys.md)).

## Theme and look

- **A theme is a set of colors only.** Fonts and sizes are not part of it.
- **Colors are named by role** (`bar`, `surface`, `hover`, `selection`, `text`, `accent`...), and every theme sets every role. Reason: themes can be swapped, and a role can be overridden on its own. The list is in [phase-0.md](phase-0.md#color-roles).
- **The color singleton is `Colors`**, not `Theme`. Reason: `Theme` is waku's own singleton, and two types with one name clash in any file that imports both.
- **Built-in themes:** Dustveil (the default), Catppuccin, Rosé Pine, Tokyo Night, Gruvbox and Dracula. Each ships its main dark variant, plus its light variant where one exists (Latte, Dawn, Day, Gruvbox Light, Alucard). No more than five themes besides Dustveil. They live in `modules/Aeos/Theme/themes.js`, with values from each theme's official palette.
- **Custom colors** (phase 2): pick a built-in theme, override single roles, and save the result as a named custom theme. Reset returns to the theme's colors. The theme data is in place from phase 0; the picker and custom colors come with the phase 2 settings overlay.
- **Sizes are waku's own defaults** (ThemeSpec and Panel), kept in `Tokens.qml`. Reason: themes define none, and waku's defaults are documented values rather than new ones.
- **Bar background:** the theme's `bar` role, opaque, no Windows backdrop. In Dustveil it is a shade darker than the main background, so the bar stands apart from the wallpaper.
- **Text font:** Iosevka at first. Phase 2 adds a font choice in the installer and in settings, from the fonts installed on the machine (`Qt.fontFamilies()`).
- **Icons:** Segoe Fluent Icons, waku's default icon font ([Microsoft docs](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font)). Reason: ships with Windows 11; nothing to install.
- **Monitors:** a setting. Default: a bar on every monitor.
- **Motion:** a setting. Default: subtle, about 150 ms fades and slides.
- **The look of reference screenshots is not copied**; only the ideas behind them are used.

## Bar

- **Layout:** like the Windows taskbar, plus a power button.
  - Left: launcher button, workspaces.
  - Center: running apps.
  - Right: tray, status icons, clock, notification bell, power button.
- **Running apps:** one icon per app (grouped), only windows on the current virtual desktop and this monitor, window title in a tooltip.
- **Stubs:** a planned widget that isn't built yet shows a shared "Not implemented yet" placeholder. This starts in phase 1. Reason: the bar can list everything planned from the start, and each widget is filled in later.
- **Widgets can be turned on and off** in settings (phase 2) and from the central command (phase 3).

## Keys

- **Modifier:** Win for every binding by default. The installer asks for it (phase 1) and settings can change it (phase 2).
- **One generator for `keys.conf`.** aeos writes `keys.conf` from its settings. The installer only stores the chosen modifier in settings. Reason: a single place builds the bindings, so the installer and the settings window cannot disagree.
- In a development clone, the generated `keys.conf` is ignored by git.

## Notifications

- **aeos draws its own toasts** and a notification center. The installer turns off Windows' notification banners.
- **Risk to check in phase 1:** turning the banners off must not stop waku's notification listener from receiving notifications.

## Launcher

- Phase 1: installed apps only.
- Phase 2: shell actions (power, settings, and so on) and a run-command prefix.
- Phase 3: a calculator.

## Settings and data

- **Defaults** are a JSON file committed in the repo.
- **Your changes** are stored as overrides in `%LOCALAPPDATA%\aeos\settings.json`, outside git.
- **Reset to defaults** deletes the overrides. Reason for the split: defaults stay versioned, and reset is simple.
- **One settings model** backs both the settings overlay (phase 2) and the central command (phase 3).
- **The settings window** is a centered overlay, like the launcher. It may become a normal window later.
- **Tasks, day notes and timer state** are aeos JSON files in `%LOCALAPPDATA%\aeos\`.
- **Calendar:** aeos tasks and notes only. No outside calendar feed.
- **App shortcuts and links** are edited in the settings UI and stored with the settings.

## Outside services

- **Weather:** [Open-Meteo](https://open-meteo.com/en/docs), no API key, location entered by hand in settings (no IP lookup). This is the only outside service aeos calls.

## Installer

- **An Inno Setup `.exe`**, built in phase 1 ([Inno Setup](https://jrsoftware.org/isinfo.php)). Its compiler runs on Windows (or under Wine).
- **What it does** (uninstall reverses each step):
  - Installs the waku MSIX for `WAKU_VERSION`. The MSIX is bundled and its SHA-256 checked when the installer is built.
  - Installs Iosevka for the current user.
  - Copies aeos to `%LOCALAPPDATA%\Programs\aeos`, which becomes the config home, and runs `wakuc startup enable --config-home` there ([wakuc: startup](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#startup)).
  - Asks for the keys modifier.
  - Changes these Windows settings and records the old values so uninstall restores them: notification banners off, Snap Layouts and Snap Assist off, window animations off, Win-key shortcuts freed for aeos.
- **Development** runs from the git clone: `waku --config-home <clone> --watch`.

## Tests

- `tools/lint.sh` (qmlformat and qmllint) and unit tests for pure logic, run locally.
- No CI.

## Placed by Claude

You didn't name a phase for these, so they were placed by fit. Move them if you prefer:

- Volume and brightness OSD: phase 2.
- Caffeine toggle (keep the machine awake): phase 2, in quick settings.
- Wallpaper (one that matches the theme, plus a picker): phase 3.
