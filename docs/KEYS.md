# Keys

The default key bindings. Mod is the keys modifier (<kbd>Win</kbd> by default). Update this file whenever a binding changes.

Mod+Shift+C, Mod+Shift+N, Mod+Shift+E, and Mod+Shift+R use Shift because Windows owns Win+C, Win+N, Win+E, and Win+R. With the Aeos panels change on, Win+N also opens the notification popup.

## Bindings

| Keys | Action | ID |
| --- | --- | --- |
| Mod+Enter | open Windows Terminal | `terminal` |
| Mod+D | open the launcher | `launcher` |
| Mod+Shift+C | toggle Central Command on the last page | `central-command` |
| Mod+Shift+N | toggle the notification popup | `notifications` |
| Mod+Shift+E | open the power menu | `power-menu` |
| Mod+Shift+R | reload the shell | `reload-shell` |
| Mod+Comma | open Settings in Central Command | `settings` |
| Mod+Shift+/ | show every shortcut in use, with a search | `keyboard-shortcuts` |
| Mod+Q | close the focused window | `close` |
| Mod+F | fullscreen the focused window over the bar, or return it to its place | `fullscreen` |
| Mod+1-9 | show workspace 1-9 on the focused window's monitor, else the pointer's | `workspace-1` to `workspace-9` |
| Mod+Shift+1-9 | send the focused window to workspace 1-9 and stay | `send-to-workspace-1` to `send-to-workspace-9` |
| Mod+arrows | focus a window in that direction, including on another monitor | `focus-left`, `focus-down`, `focus-up`, `focus-right` |
| Mod+Shift+arrows | move the focused tile within its workspace. Floating windows and windows in the Float layout stay put | `move-left`, `move-down`, `move-up`, `move-right` |
| Mod+Shift+Space | float or tile the focused window | `float` |
| Mod+[, Mod+] | switch to the previous or next layout | `previous-layout`, `next-layout` |
| Mod+Minus, Mod+Equals | shrink or grow the main area, the focused column in Columns, or the focused window's part of its split in BSP. Does nothing in Monocle and Float | `shrink-main`, `grow-main` |
| Mod+J, Mod+K | focus the next or previous tiled window | `focus-next`, `focus-previous` |
| Mod+Shift+J, Mod+Shift+K | swap with the next or previous tiled window | `swap-next`, `swap-previous` |

Focus and swaps wrap at both ends. A swap keeps focus on the moved window.

- Main + Stack starts with the main window, then follows the stack from top to bottom.
- BSP visits the left or top part of each split first, then the right or bottom part.
- Monocle and Float follow the order in which windows were added.
- Columns goes from left to right.

In BSP, a new window splits the last tile you focused and takes the right or bottom part. The first split follows the longer side of the screen. Each split after that runs across the one around it, so tiles alternate between side by side and stacked even after you resize them. Minimized windows don't count when a new window picks its direction, and restoring one doesn't turn the others. Drag a shared edge to resize the split. Closing a window gives its space to the other side of the split, which can turn to keep that pattern.

Use Mod+Shift+arrows to rearrange BSP windows.

- A window that fills its side trades places with everything beside it. With one window on the right and two on the left, moving the right one left gives it the whole left side.
- A window that shares its side swaps with the nearest window in that direction.
- If there is no window in that direction, the focused window leaves its split and takes that side. For example, moving the top window left puts two stacked windows side by side. Repeat to take more of that side. Once the window fills the side, it stops.

Each monitor has nine workspaces. Opening an app that a rule assigns to a workspace shows that workspace. Focusing a window on a hidden workspace, for example from the taskbar or Alt+Tab, shows its workspace.

When a monitor disconnects, its windows keep their workspace numbers on the next connected monitor. Aeos follows the previous screen order from left to right, then top to bottom. After the last monitor, it wraps to the first. When a monitor returns, it gets its windows and layouts back. Windows you moved yourself stay where you put them.

## Custom Shortcuts

Use Settings > Keys to change, clear, or reset an action's shortcut, or to add an app or command. Each action has one shortcut. Defaults follow Mod. A saved override stays literal. Recording the current default removes the override, so that shortcut follows Mod too. Only one shortcut can be recorded at a time. Press Esc to cancel.

If your saved shortcuts already use Mod+Shift+/, they keep it, and the shortcut list has no shortcut until you give it one. Win+X > Keyboard shortcuts opens it too.

Settings saves custom shortcuts in `keys.bindings` in `%LOCALAPPDATA%\aeos\settings.json`, by the IDs above. A missing ID keeps its default, and `null` turns the action off. Apps and commands live in `shellActions` by their own IDs.

[Normal and silent upgrades](../INSTALL.md#upgrades) keep these shortcuts. Clean installation removes custom shortcuts and app and command definitions. Defaults use the modifier you choose during setup.

A shortcut needs Win, Ctrl, or Alt. Two actions can't share one, and none can take Win+L, Ctrl+Alt+Delete, or the recovery shortcut. Settings asks before a shortcut replaces one of Windows' own and names what Windows did with it. Changing the modifier, or turning on a change in Settings > Windows that takes a Windows key, is checked against your shortcuts the same way. If the saved shortcuts are invalid, the agent uses the defaults and Settings > Keys shows why.

The agent runs elevated, so it never starts apps or commands itself. It asks the shell, which runs them as you.

## Launcher

These work only in the launcher's search field. Other text editing shortcuts keep their Windows behavior.

| Keys | Action |
| --- | --- |
| Ctrl+N, Down | select the next result |
| Ctrl+P, Up | select the previous result |
| Ctrl+G, Esc | close the launcher |
| Enter | use the selected result |
| Ctrl+Shift+Enter | run the selected app as administrator |

Select or hover over a supported app to see Run as admin. Windows handles the elevation prompt. The shortcut does nothing for unsupported apps, Steam links, calculations, shell actions, and commands.

## Windows Keys

- Win+L stays with Windows and locks the PC.
- With Win as the modifier, Aeos takes Win+Shift+Space (input language switch), Win+Minus and Win+Plus (Magnifier). Win+Space still switches input languages.
- Ctrl+Esc opens Start. With Win as the modifier, tapping Win alone does nothing.
- Win+Ctrl+Alt+Backspace returns to Windows. It closes the Aeos shell and disables shortcuts, tiling, and workspace switching until you [start Aeos again](../INSTALL.md#undoing-changes) or sign in again. You can press it again if something didn't come back.

## Optional Keys

These work while the corresponding option is enabled in the installer or Settings > Windows. Win+A, Win+N, Win+X, and Win+Tab require Win as the modifier. With Alt or Ctrl+Alt, Windows keeps them.

| Keys | Action | Group |
| --- | --- | --- |
| Caps Lock | sends Escape, or acts as Ctrl | Keyboard remaps |
| Copilot key | open the launcher | Keyboard remaps |
| Mod+left-drag | move the window under the pointer, floating a tiled window; dropped on another monitor, it joins the workspace shown there | Window behavior |
| Mod+right-drag | resize the window from the corner nearest the pointer (a tiled window stays tiled) | Window behavior |
| Win+A | toggle quick settings; needs the quick settings widget on the bar | Aeos panels |
| Win+N | toggle the notification popup | Aeos panels |
| Win+X | toggle the power-user menu | Aeos panels |
| Alt+Tab | open the window switcher, or move to the next window; release Alt or click a window to switch | Aeos panels |
| Alt+Shift+Tab | open the window switcher, or move to the previous window | Aeos panels |
| Esc (switcher open) | close the window switcher without switching | Aeos panels |
| Win+Tab | show the nine workspaces on the focused monitor. Click or press Enter to choose a window or workspace. Drag a window to move it. | Aeos panels |

## How Keys Are Handled

The agent's keyboard hook handles global bindings, and its window manager carries out the window and workspace actions. The launcher handles its own shortcuts. The default binding table is in `agent/crates/aeos-agent-core/src/keys.rs`. Both `aeosctl keys` and Settings > Keys show every action with its shortcut.

If the shell fails to start 3 times in a row at sign-in, the agent leaves the keys to Windows.

## Troubleshooting

`aeosctl` isn't on your PATH. In PowerShell, use the full path, such as `& "$env:ProgramFiles\aeos\aeosctl.exe" keys`.

Check Settings > Keys or run `aeosctl keys` to see why custom shortcuts were rejected. If the agent can't read or parse `settings.json` during a reload, it keeps the current shortcuts and tiling settings. At startup it uses defaults if it can't read the file.

For intermittent shortcuts, run `aeosctl keys diagnose`, try the shortcut, then run the command again. Compare the number of matches and dropped actions. The last 32 actions include queue time, command duration, and errors. The counters cover the agent's lifetime. Action history starts on request and stays in memory. Run `aeosctl keys stop-diagnostics` to clear it and stop recording.

Open Central Command with the bar button and choose Settings > Keys. If the agent is running, Restart hotkeys reinstalls its keyboard and mouse hooks. From a terminal, use `aeosctl keys restart`. `aeosctl reload` rereads the modifier, custom shortcuts, and tiling settings from settings.json.

Win+X > Agent status checks the agent and shows a notification. Click it to open Settings > Keys.

If the agent connection closes, Aeos tries to reconnect before warning you. After an outage alert, Aeos tells you when the connection returns. Aeos restarts a crashed agent right away. If restarting doesn't help, Aeos returns to Windows. [Start it again](../INSTALL.md#undoing-changes) without signing out.
