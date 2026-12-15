# Phase 3: Extras

Status: finished. See [development](DEVELOPMENT.md) for Windows checks.

## Goal

Bring daily tools and settings together in a single movable window.

## Scope

### Central Command

Central Command replaces the standalone Settings window and floats by default. Mod+Shift+C, the button beside Launcher, and the Central Command launcher entry toggle the last page. A reload starts on Home. Mod+Comma and the Settings launcher entry open Settings directly. A customized bar section keeps its existing order.

Home uses a centered grid with equal columns, matching heights in each row, and a full-width final card when the count is odd. A narrow window shows one column. The default order is Profile, Clock, Up next, Weather, Media, Audio and display, Resource usage, System, and Shortcuts.

- Profile shows the Windows name and picture, dark mode, wallpaper, and settings.
- Up next shows the timer, today's note, and the next three active tasks.
- Media shows art, title, artist, progress, and playback controls. Volume and brightness sliders share the bar's OSD suppression.
- Resource usage shows CPU, RAM, and system disk use. System shows Windows version, host, shell, window manager, app count, and uptime.
- Settings > Dashboard hides and reorders cards, restores their layout, and edits installed app and web shortcuts. Resetting the layout keeps shortcuts.
- Settings > Look chooses [date and time formats](phase-3.5.md#dates-and-times). Both follow the Windows locale by default.

### Tasks

Add, edit, complete, reopen, and delete tasks. Pick an optional priority and due date. The month picker opens on the saved date or today. Clearing the date clears the optional due time. Active tasks come before completed ones. Within each group, dated tasks come first, ordered by date, time, and priority. Filter by All, Active, or Done. Focus links an active task to the timer. The optional Tasks bar button opens this page.

### Calendar and Day Notes

The calendar, clock popup, and due-date picker share a month grid. Dates with notes or due tasks have a marker. Pick a day in the clock popup to open its plain-text note and due tasks in Central Command. There are no due-time alerts or outside calendars.

### Timer

The default cycle has four 25-minute focus periods, 5-minute short breaks, and a 15-minute long break. Settings > Timer changes the cycle. Pause, resume, skip, or reset it independently of the stopwatch. The timer saves a deadline. A period that expired during sleep or a restart advances once, plays a Windows sound, and shows an Aeos toast. The next period waits for Start.

### Weather

Submit a city or postal code in Settings > Weather. Choose a result to save the location and start forecasts. Auto uses the Windows locale. Metric and Imperial override it. The Home card shows current conditions, today's high and low, humidity, wind, and the last update time. The next five days start tomorrow in the selected city. Each day shows a weather icon, high, and low. Hover over a day for its date and conditions. Refresh every 30 minutes. Keep the previous reading on a failed refresh until the shell closes or the location or units change.

The weather widget sits before the clock by default. It stays hidden until the chosen location has a reading. Click the temperature to see the location, current conditions, high, low, humidity, wind, and a link to Settings > Weather. The popup and Home card share one forecast.

### Launcher Calculator

Arithmetic appears ahead of app matches. Enter copies the result. Supports parentheses, decimals, unary signs, addition, subtraction, multiplication, division, and right-associative powers with `^`. No script evaluation. The `>` and `>>` commands take precedence.

### Wallpaper

Settings > Wallpaper previews local images. Development runs only preview them. Phase 3 applied an image to one desktop. Since [phase 6](phase-6.md#wallpaper), Apply sets every Windows virtual desktop and optionally the lock screen. Wallpaper sync uses each theme's bundled image. Aeos workspaces have no separate wallpaper.

## APIs Used

- The waku `FloatingWindow` keeps its `settings` surface name. Use `wakuc call aeos toggle central` to toggle it or replace `central` with `home`, `settings`, `tasks`, `timer`, or `calendar` to select a page.
- The dashboard uses `S.ControlCenter`, `S.AudioOutput`, `S.Media`, `S.Cpu`, `S.Memory`, `S.Disks`, and `S.AppsService`. A fixed, non-elevated PowerShell query gets Windows version and uptime. The calculator writes `S.ClipboardText.text`.
- Open-Meteo provides [location search](https://open-meteo.com/en/docs/geocoding-api) and [forecasts](https://open-meteo.com/en/docs) over HTTPS. No IP lookup.
- The [waku wallpaper service](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/wallpapers/design.md) lists images and applies the chosen picture with lock screen sync enabled only when the agent recorded the lock screen. The [agent](os-changes.md#manual-wallpaper) records and verifies the change.

## Design Notes

`Aeos.Services` shares state across windows and monitors. Tasks, notes, and timer state use separate files in `%LOCALAPPDATA%\aeos`. Dates use local calendar days stored as `YYYY-MM-DD`. Writes are atomic. Invalid files block writes and show an error. [Clean installation](../README.md#upgrades) keeps these files but resets preferences such as timer durations, dashboard shortcuts, and the weather location.

## Done When

- All entry points reach the intended page, and the dashboard works at narrow and wide sizes.
- Tasks, notes, and timer state survive a reload and restart. Alerts fire once.
- Invalid files are preserved. Weather failure leaves the last successful reading visible.
- Applying and reverting an image leaves unrelated Windows settings alone.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Use one window so switching apps keeps the current work open. Give Settings its own navigation.
- Center the pages. Let users hide and reorder Home cards with buttons.
- Keep one note per day. Task due times never start an alert.
- Play a sound and show a toast at the end of each timer period. Wait for the next start.
- Apply wallpaper only by request. Keep wallpaper preferences separate from theme colors.
