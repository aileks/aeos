## New Features

- The installer now asks for a default tiling layout.
- The Settings page now shows the Aeos version at the bottom of the sidebar.
- Added the ability to drag to reorder elements in the bar
- Added the ability to drag to reorder the cards in the Home tab of Central Command.
- Added the ability to set the font size in Settings > Look.
- Renamed the Default layout to Main + Stack.
- A workspace's main area size now resets once its last tiled window closes or moves away, and after every sign-in.
- Upgrades now update waku if Aeos installed it. When setup needs a different waku version, it offers the download page.
- Uninstall now asks two questions and lists the Windows changes it would undo.
- Installing over settings from an earlier installation now offers to import them, along with the Windows changes you kept.
- New installs now start the shell right away.

## Fixes

- Aeos now tracks held modifier keys itself, so shortcuts work correctly even when another app intercepts the Win key.
- Cleaned up titles and wording throughout Settings: section titles now stand out, extra hint text is gone, and shortcut names are shorter so they no longer get cut off.
- Disabling rounded corners for Windows 11 now properly does the same in Aeos.
- Apps started by a shortcut, such as Win+Enter, now properly get the focus instead of only the focus border.
- With focus follows mouse, tiles moving under a still pointer no longer move the focus.
- Tapping Win alone with Win as the modifier now correctly keeps Start closed.
- Every edge between tiles in Main + Stack, BSP, and Columns layouts can now be properly resized with the mouse.
- Resize shortcuts now work in the Columns layout.
- Clarified that the main area percentage setting only affects the Main + Stack layout.
- The agent now keeps running when a connection to it fails.
- Fixed a bug where the bar could lose its workspace list with several hundred windows or long titles.
- Apply all now removes only the apps named in its confirmation.
- Web Search and Windows mode can now be applied or restored after an interrupted change.
- Fixed a bug where a setting changed in Windows during an apply could no longer be cleared in Settings.
- Restoring the classic context menu now keeps registry values that other apps added beside it.
- Day notes, tasks, and the timer no longer overwrite each other's changes when two shells run at once.
- Changing the wallpaper and theme in quick succession now applies the right image.
- Restoring the original wallpaper now reports a failure instead of success.
- Fixed a bug where a failed wallpaper change could leave a lock screen record for an image Windows never received.
- A tile that floats while fullscreen now returns to its earlier size when it leaves fullscreen.
- Moving a floating window to another monitor with the keyboard now moves it there.
- Growing the main tile now works when the first tile is minimized.
- A gap too large for the screen now shrinks so every tile keeps room, instead of producing broken tiles.
- Fixed a bug where an app or command shortcut pressed while the list changed could run a different entry.
- Settings now warns before a shortcut replaces Ctrl+Esc, Win+Minus, Win+Equals, or Win+Shift+Space.
- Adding an app or command named like a built-in action, such as Terminal, no longer resets every custom shortcut.
- Resetting a shortcut now names the action that already uses its default, instead of creating a duplicate.
- Settings now refuses title patterns with lookaround or backreferences, and the agent skips only a rule it can't read instead of every tiling setting.
- Theme sync no longer undoes a Windows mode or color you changed back in Windows.
- Win+Tab now opens the overview on the monitor that holds the focused window.
- Clicking a window in the workspace overview now correctly goes to it.
- Uninstall no longer fails while the shell is still closing.
- Upgrading now shows windows on hidden workspaces before the agent stops.
