# Phase 3: Extras

Status: planned.

## Goal

The nice-to-haves: a "central command" dashboard, tasks, a focus timer, day notes, weather, a calculator and wallpapers.

## Scope

### Central Command

A centered overlay, toggled by a key or a bar button, that closes on Escape or a click outside (same window setup as the phase 1 overlays). Its layout is decided at the start of the phase. Cards:

- **Profile**: Windows account name and picture (`S.ControlCenter.userName`, `avatarUrl`), with buttons for dark/light mode, wallpaper and settings.
- **Clock and date**, large.
- **Weather** (see below).
- **Volume and brightness sliders**: `S.AudioOutput.defaultDevice.volume`, `S.ControlCenter.setBrightness`.
- **System specs**: Windows version, window manager (waku), shell, host name, uptime, number of installed apps (`S.AppsService.count`).
- **Media card**: art, title, artist, progress and controls from `S.Media` (`thumbnailUrl`, `position`, `duration`, `seek`).
- **CPU, RAM and disk** bars: `Cpu`, `Memory`, `Disks` from `waku.services`.
- **App shortcuts and links**, edited in the settings UI.
- **Up next**: open tasks and today's notes.
- **Settings page**: the same settings model and widget toggles as the phase 2 settings window.

### Tasks

Stored as aeos JSON in `%LOCALAPPDATA%\aeos\`.

- Add a task, with an optional priority and due time.
- Filter by all, active and done.
- Pick a task to focus on in the timer.
- A bar button (an optional widget id) opens the task list.

The filtering and sorting is pure logic with unit tests.

### Timer

- Pomodoro: focus, short break and long break, with a session count (for example "session 2 of 4"), linked to a task.
- Stopwatch.
- State is saved, so a reload or restart keeps a running timer.

### Day Notes

Notes per calendar day, added from the clock popup's month view. Days with notes get a marker. Stored as aeos JSON.

### Weather

From [Open-Meteo](https://open-meteo.com/en/docs) (no API key) over HTTP, using a location entered in settings. Shows current conditions, high and low, humidity, wind, and an hourly forecast. This is the only outside service aeos calls ([decisions.md](decisions.md#outside-services)).

### Launcher Calculator

Typing a math expression shows the result. Enter copies it. The parser and evaluator are pure logic with unit tests.

### Wallpaper

Set a wallpaper that matches the theme, and pick others through `S.Wallpapers` (`setWallpaperAllDesktops`, `toggleGallery`). Reference: [Wallpapers.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/wallpapers/qml/Wallpapers.qml), [WallpaperGallery.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/wallpapers/qml/WallpaperGallery.qml), [wakuc: wallpaper](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#wallpaper).

## Done When

- The central command opens from a key and from the bar, and every card shows live data.
- Tasks, notes and timer state survive a reload and a restart.
- `tools/lint.sh` and the unit tests pass.

## Decisions at Phase Start

- The central command layout and which cards it shows by default.
- Weather units and how often it refreshes.
- How the timer alerts you when a period ends (sound, toast, or both).
