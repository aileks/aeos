# Phase 2: Polish

Status: finished. Phase 3 moved the settings window into Central Command.

## Goal

Make aeos configurable without editing files, and fill the gaps phase 1 leaves. The agent's [keyboard hook](os-changes.md#keyboard-hook) is built alongside, so the agent owns every key.

## Scope

The work ships in slices, in this order. Each slice is committed once it passes its checks.

1. Settings window. The keyboard hook is built alongside it.
2. Quick settings and the OSD.
3. Clock popup.
4. Bar extras.
5. Launcher additions.
6. Font choice in the installer.

### Settings Window

Settings originally opened in a movable `FloatingWindow`. [Central Command](phase-3.md#central-command) now hosts Settings. Open it from the launcher, with Mod+Comma, or through `wakuc call aeos toggle settings`. Changes save immediately.

The original sidebar had four sections. [Phase 8](phase-8.md#settings-redesign) added Tiling, custom shortcuts, categories, and search.

- **Bar.** One row per widget, with an on/off switch, a menu for its bar section (start, center or end), and up and down buttons. Monitors: which screens get a bar (default all). `Panel.screens` takes `"all"`, `"primary"` or screen names ([QML reference](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/QML-reference.md#common-types)). Reset to defaults.
- **Look.**
  - Theme: pick a built-in theme from `themes.js` or a saved custom theme. `Colors` reads the chosen theme id from settings instead of always using the default.
  - Custom colors: override single color roles on the chosen theme with a hex field and a color swatch per role, and save the result as a named custom theme. Custom themes are stored with the settings. Reset returns to the theme's own colors. The roles are listed in [phase-0.md](phase-0.md#color-roles).
  - Text font, chosen from the installed fonts (`Qt.fontFamilies()`).
  - [Phase 3.5](phase-3.5.md) adds independent date and time choices for the bar, clock popup, Central Command, and notifications.
  - Motion defaults to on. Fades and slides take about 150 ms throughout the shell.
- **Keys.** Choose the modifier, check agent status, restart hotkeys, and see the bindings. The agent reads the modifier from settings. Restarting hotkeys keeps recovery and the crash guard in effect.
- **Windows.** For the [Windows changes](os-changes.md): the opt-in group checkboxes and other changes that exist so far, "revert all", and buttons that open Windows Settings for startup apps, Windows Update, power and default apps. The agent does the work.

A settings change that only affects QML bindings applies at once. waku does not reload the shell when a JSON file changes ([shells.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#singleton-transformwatcher-and-name-shadowing)), so aeos reacts to its own `FileView` signals.

### Quick Settings

A new bar widget, `quick`, with its own icon and popup, on by default before the clock. The volume, network and Bluetooth popups stay as they are. Keep awake is one switch shared by every monitor's bar, and it turns off when the shell reloads.

- Do Not Disturb, brightness, power mode, Windows dark or light mode: `S.ControlCenter` (`toggleDnd`, `setBrightness`, `setPowerMode`, `toggleTheme`). Reference: [ControlCenter.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/control_center/qml/ControlCenter.qml).
- Audio output device: `S.AudioOutput.devices` and `setDefaultDevice`.
- Caffeine (keep the machine awake): waku's `IdleInhibitor` (`enabled`).

### Volume and Brightness OSD

A small overlay that shows the level for 1.5 seconds when volume or brightness changes. It doesn't take focus. It appears below the bar on the right of the primary monitor, over any toast. Changes in the first second after the shell loads don't show it, because those are the services reporting their state. It also stays hidden while a popup shows that level's slider (volume, or quick settings for brightness) and for 2 seconds after it closes, because a monitor can report a brightness change late.

### Clock Popup

A greeting with your name (`S.ControlCenter.userName`), a large time, an analog clock, the month view, the ISO week number and how much of the day has passed. Day notes come in phase 3. The month view starts on the locale's first day of the week, shows only the rows the month needs, and labels each row with its ISO week. Arrows change the month, and the month name returns to the current one. The date math is in `modules/Aeos/Bar/calendar.js`, tested by `tools/test.py`. Reference: [Clock.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/clock/qml/Clock.qml), [Calendar.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/clock/qml/Calendar.qml).

### Bar Extras

Media and the window title are on by default. The others can be enabled in Settings > Bar. Media hides when nothing plays and the title hides when no window has focus. CPU and memory show readings and tooltips without a click action. The layout control needs a running agent. Clicking it cycles the layout of the visible workspace on that monitor.

| Widget | Data source | waku reference |
| --- | --- | --- |
| Media | `S.Media` (`title`, `artist`, `playing`, `playPause`, `next`, `previous`) | [Media.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/media/qml/Media.qml) |
| Focused window title | the activated row of `S.TaskbarModel`, or `S.WindowControl.foreground()` | [Taskbar.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/taskbar/qml/Taskbar.qml) |
| CPU, memory | `Cpu`, `Memory` from `waku.services` | [Cpu.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/system_stats/qml/Cpu.qml), [Memory.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/system_stats/qml/Memory.qml) |
| Tiler layout | `WorkspaceState` for the bar's monitor | [Aeos window manager](os-changes.md#window-manager) |

### Collapsible Tray

The tray widget starts collapsed to a chevron. The chevron shows the tray icons to its left and hides them again. The state lasts until the shell reloads.

A later change replaced this with a [tray flyout](DECISIONS.md#bar).

### Launcher Additions

- Shell actions include power actions, settings, the notification popup, and Central Command.
- [Phase 9](phase-9.md#launcher) adds Run as admin for supported apps. Normal launches still use Enter.
- Run command: `>` runs the rest of the line hidden with `S.Shell.command`. `>>` runs it in Windows Terminal, so its output stays visible.
- An action matches when a word in its name starts with the query. If its name starts with a query of 2 or more letters, it is listed above the apps; other matches come after them. Power actions ask for a second Enter, like the power menu.
- `>>` opens `wt cmd /k <command>`. The entry logic is in `modules/Aeos/Overlays/launcher.js`, tested by `tools/test.py`.

### Installer Font Choice

New and [clean installations](phase-9.md#installer-upgrades) show the font page after the modifier. Iosevka NF is the default. A clean installation starts with the saved font if available. Normal and silent upgrades skip the modifier, font, and theme pages. Setup omits names with quotes, backslashes, or control characters and writes `look.font` only for a non-default choice.

A theme page follows the font page. Dustveil is the default. A clean installation starts with the saved built-in theme. Setup writes `look.theme` only for a non-default choice.

## Done When

- Every widget can be turned off and back on from the settings window without editing files.
- Theme, custom colors, font, motion, monitors and the keys modifier change from the settings window and apply without a reload.
- Reset to defaults works.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- The settings UI is a normal window, not an overlay. It groups settings into Bar, Look, Keys and Windows. Changes apply right away.
- Custom colors are edited as hex values with a swatch.
- Widgets are arranged with buttons, not drag and drop.
- The OSD appears below the bar on the right, over toasts.
- `>` runs a command hidden through `S.Shell.command`. `>>` runs it in Windows Terminal.
- Quick settings is a separate `quick` bar widget.
- The keyboard hook is built alongside this phase. Its decisions are in [os-changes.md](os-changes.md#keyboard-hook).
