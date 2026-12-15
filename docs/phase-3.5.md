# Phase 3.5: Shell Polish

Status: finished. See [development](DEVELOPMENT.md) for Windows checks.

## Goal

Follow Windows regional formats, keep notifications close to the bell, and give actions visible feedback.

## Scope

### Dates and Times

Central Command > Settings > Look has separate Date format and Time format controls. System follows Windows. Pick one of six date examples or choose a 12-hour or 24-hour clock. Changes apply immediately.

The bar, tasks, calendar, weather, and notifications use short dates. The clock popup and Home use long dates when set to System. Home also shows seconds. The task editor accepts the displayed format, 24-hour input, and English AM or PM. The forecast uses the selected city's dates. The update time uses the computer's clock.

### Notifications

The bell opens a popup on its own bar. Mod+Shift+N and the launcher use the primary bar, or the first configured bar when the primary has none. If the bell is hidden, the popup opens at the right edge of the bar.

The count and Clear all stay at the top. Scroll the list, click a message to open it, or click its X to dismiss it. Escape and clicking away close the popup. Empty and unavailable states have separate messages.

The bell reads Windows notification history. Beta 2 optionally replaces Windows banners with Aeos pop-ups. [Phase 9 research](phase-9.md#notifications) explains why a simulated queue cannot establish whether every real notification arrives.

Timer and agent alerts share a queue. Only the timer plays a sound. The installed shell checks the agent every 15 seconds and retries a missed check after 3 seconds. Two missed checks show one alert. The next successful check shows a recovery notice. Turning hotkeys off with the recovery shortcut leaves the agent reachable.

### Motion

Settings > Look > Motion defaults to Enabled. Popups, the launcher, the power menu, Central Command pages, toasts, and the volume and brightness display fade or slide into view. Buttons, calendar days, task and notification lists, the tray, and meters give feedback as they change. Select Disabled for immediate transitions.

[Phase 9](phase-9.md#buttons-and-motion) keeps the 150 ms duration. Reopening a visible page leaves its reveal in progress. Moving a list row during its fade brings it to full opacity. Pressing a button changes its colors without scaling the label.

## APIs Used

- Qt's `Qt.locale()`, date and time format strings, and `Date.fromLocaleTimeString` read and display local values.
- The bell uses the same waku `PopupWindow` wrapper as the other widgets. The agent calls `wakuc call aeos toggle notifications`. The popup uses `S.Notifications` and a `ScriptModel` keyed by ID.
- Qt Quick animations use `Tokens.motionDuration`. The shell also sets `ThemeSpec.popupFadeMs`.

## Design Notes

- Store local dates as `YYYY-MM-DD` and optional due times as `HH:mm`. Formatting never rewrites a task or a note. Timer and stopwatch values are durations.
- waku 0.13.4 supplies a time for today's messages and only a day and month for older messages. Keep the year out of those labels.
- Aeos uses 150 ms for most transitions. The Windows agent's separate minimize and restore setting is unchanged.

## Done When

- Format choices survive a restart. Changing either one keeps the same due date and time, including during an edit.
- The bell, launcher, and shortcut reach the popup. Long lists scroll without moving the header.
- Motion works on first open and repeated use. Turning it off needs no reload.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Use the system locale by default and keep saved date overrides.
- Keep the existing bell, launcher entry, and key binding.
- Share the existing Motion preference across the shell.
