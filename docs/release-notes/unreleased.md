This update fixes installer recovery, workspace selection and window placement at sign-in, and reopening Central Command.

## Fixes

- Uninstall keeps Aeos and its recovery records if it cannot restore windows, notification banners, or automatic sign-in settings.
- Uninstall stops if the installation receipt is missing, damaged, or belongs to another installation.
- Clean installation reports failed restores and continues with the other choices.
- Tiled windows stay below the bar after sign-in even if Windows reports the entire screen as available.
- Each monitor starts on workspace 1 at sign-in. Restarting the agent during the same session keeps the active workspaces.
- Central Command reopens from the bar after you close it with the title bar button.
