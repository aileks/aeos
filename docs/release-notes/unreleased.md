## Fixes

- The elevated agent now contacts the installed shell directly without starting a program from your user folder.
- Fixed a bug where Aeos could show rounded corners after sign-in even with square window corners enabled.
- Fixed a bug where floating windows flickered behind tiles when focus changed. Floating windows can now cover other apps and their dialogs. Fullscreen apps take precedence on their monitor.
- Uninstall now stops if the installation owner is missing and keeps recovery records for a retry.
- Uninstall now reports a failed lock screen restore and lets you retry.
- Fixed a bug where importing settings could remove an app you had reinstalled.
- Upgrades now check the installation receipt before stopping the agent or replacing files.
- The uninstall prompt now lists recorded wallpaper and lock screen changes.
- Fixed a bug where reverting focus delay could overwrite a later Windows setting.
- Aeos can now restore your original accent colors after an interrupted change.
- Setup restores your previous preferences if a reinstall fails.
- Choosing Float during setup no longer briefly tiles your open windows.
- Fixed a bug where failing to stop the agent could prevent a second uninstall attempt.
- Recovery now restores settings from a readable journal even if the other journal is damaged.
- Changing lock screen sync while applying a wallpaper can no longer change the lock screen without a recovery record.
- Wallpaper recovery now keeps its record if the installed shell cannot restore every virtual desktop.
- Queued pop-ups now reflect changes to their notification text.
- Deleted tasks, notes, and timer files no longer reappear with old entries after a save.
