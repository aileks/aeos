# Phase 2: Polish

Status: planned.

## Goal

Make aeos configurable without editing files, and fill the gaps phase 1 leaves.

## Scope

### Settings Overlay

A centered overlay like the launcher (it may become a normal window later; see [decisions.md](decisions.md#settings-and-data)). It edits the settings model from phase 1.

- Turn widgets on and off, and choose the bar sections they sit in.
- Reset to defaults (deletes the overrides file).
- Keys modifier. A change regenerates `keys.conf`; `wakukeys` reloads it on its own ([wakukeys](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakukeys.md)).
- Monitors: which screens get a bar (default all). `Panel.screens` takes `"all"`, `"primary"` or screen names ([QML reference](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/QML-reference.md#common-types)).
- Motion: on or off and speed (default subtle).
- Text font, chosen from the installed fonts (`Qt.fontFamilies()`).
- Theme: pick a built-in theme from `themes.js` or a saved custom theme. `Colors` reads the chosen theme id from settings instead of always using the default.
- Custom colors: override single color roles on the chosen theme, and save the result as a named custom theme. Custom themes are stored with the settings. Reset returns to the theme's own colors. The roles are listed in [phase-0.md](phase-0.md#color-roles).
- A "Windows" section for the [Windows track](windows.md): the opt-in group checkboxes and other changes that exist so far, "revert all", and buttons that open Windows Settings for startup apps, Windows Update, power and default apps. The agent does the work.
- The installer also offers the font choice.

A settings change that only affects QML bindings applies at once. waku does not reload the shell when a JSON file changes ([shells.md](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#singleton-transformwatcher-and-name-shadowing)), so aeos reacts to its own `FileView` signals.

### Bar Extras

| Widget | Data source | waku reference |
| --- | --- | --- |
| Media | `S.Media` (`title`, `artist`, `playing`, `playPause`, `next`, `previous`) | [Media.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/media/qml/Media.qml) |
| Focused window title | the activated row of `S.TaskbarModel`, or `S.WindowControl.foreground()` | [Taskbar.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/taskbar/qml/Taskbar.qml) |
| CPU, memory | `Cpu`, `Memory` from `waku.services` | [Cpu.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/system_stats/qml/Cpu.qml), [Memory.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/system_stats/qml/Memory.qml) |
| Tiler layout | `S.Tiling.currentLayout`, `active` | [tiling design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/design.md) |

### Quick Settings

A popup from the status icons:

- Do Not Disturb, brightness, power mode, Windows dark or light mode: `S.ControlCenter` (`toggleDnd`, `setBrightness`, `setPowerMode`, `toggleTheme`). Reference: [ControlCenter.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/control_center/qml/ControlCenter.qml).
- Audio output device: `S.AudioOutput.devices` and `setDefaultDevice`.
- Caffeine (keep the machine awake): waku's `IdleInhibitor` (`enabled`).

### Clock Popup

A greeting with your name, a large time, an analog clock, the month view, the ISO week number and how much of the day has passed. Day notes come in phase 3. Reference: [Clock.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/clock/qml/Clock.qml), [Calendar.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/clock/qml/Calendar.qml).

### Launcher Additions

- Shell actions as entries: power actions, settings, central command, and the overlays.
- Run command: a prefix (for example `>`) runs the rest as a command line through `S.Shell`.

### Volume and Brightness OSD

A small overlay that shows the level for a moment when volume or brightness changes. It doesn't take focus.

## Done When

- Every widget can be turned off and back on from the settings overlay without editing files.
- Reset to defaults works.
- `tools/lint.sh` and the unit tests pass.

## Decisions at Phase Start

- Which settings appear in the UI, and how they are grouped.
- Where the OSD appears.
- The run-command prefix and which shell runs it.
