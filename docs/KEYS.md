# Keys

The default key bindings. Mod is the keys modifier (<kbd>Win</kbd> by default). Update this file whenever a binding changes.

Mod+Shift+C, Mod+Shift+N, Mod+Shift+E, and Mod+Shift+R use Shift because Windows owns Win+C, Win+N, Win+E, and Win+R. With the Aeos panels change on, Win+N also opens the notification popup.

## Bindings

| Keys | Action |
| --- | --- |
| Mod+Enter | open Windows Terminal |
| Mod+D | open the launcher |
| Mod+Shift+C | toggle Central Command on the last page |
| Mod+Shift+N | toggle the [notification popup](phase-3.5.md#notifications) |
| Mod+Shift+E | open the power menu |
| Mod+Shift+R | reload the shell |
| Mod+Comma | open Settings in Central Command |
| Mod+Q | close the focused window |
| Mod+F | fullscreen the focused window (waku's monocle) |
| Mod+1-9 | go to workspace 1-9 |
| Mod+Shift+1-9 | move the focused window to workspace 1-9 |
| Mod+arrows | focus the window to the left, below, above or to the right |
| Mod+Shift+arrows | move the focused window left, down, up or right |
| Mod+Shift+Space | float or tile the focused window |
| Mod+[, Mod+] | switch to the next or previous layout |
| Mod+Minus, Mod+Equals | shrink or grow the main area |
| Mod+J, Mod+K | focus the next or previous tiled window |
| Mod+Shift+J, Mod+Shift+K | swap with the next or previous tiled window in the main and stack layout |

Swaps follow the same order as focus. The main window comes first, followed by the stack from top to bottom. The order wraps at both ends. Focus stays on the moved window.

## Launcher

These work only in the launcher's search field. Other text editing shortcuts keep their Windows behavior.

| Keys | Action |
| --- | --- |
| Ctrl+N, Down | select the next result |
| Ctrl+P, Up | select the previous result |
| Ctrl+G, Esc | close the launcher |
| Enter | use the selected result |

## Windows Keys

- Win+L stays with Windows and locks the PC. [focus-keys.md](focus-keys.md) has research on taking Win+L.
- With Win as the modifier, Aeos takes Win+Shift+Space (input language switch), Win+Minus and Win+Plus (Magnifier). Win+Space still switches input languages.
- Ctrl+Esc opens Start. With Win as the modifier, tapping Win alone does nothing.
- Win+Ctrl+Alt+Backspace turns Aeos's keys off and shows the Windows taskbar, until you sign in again.

## Optional Keys

These work only while their change is on in Settings > Windows, or after picking their group in the installer. Win+A, Win+N, Win+X, and Win+Tab work only with Win as the modifier. With Alt or Ctrl+Alt, Windows keeps them.

| Keys | Action | Group |
| --- | --- | --- |
| Caps Lock | sends Escape, or acts as Ctrl | Keyboard remaps |
| Copilot key | open the launcher | Keyboard remaps |
| Mod+left-drag | move the window under the pointer (floats a tiled window, which then stays above tiled windows) | Window behavior |
| Mod+right-drag | resize the window from the corner nearest the pointer (a tiled window stays tiled) | Window behavior |
| Win+A | toggle quick settings; needs the quick settings widget on the bar | Aeos panels |
| Win+N | toggle the notification popup | Aeos panels |
| Win+X | toggle the power-user menu | Aeos panels |
| Alt+Tab | open the window switcher, or move to the next window; release Alt to switch | Aeos panels |
| Alt+Shift+Tab | open the window switcher, or move to the previous window | Aeos panels |
| Esc (switcher open) | close the window switcher without switching | Aeos panels |
| Win+Tab | toggle the workspace overview: click or Enter picks a window or workspace, and dragging a window onto a workspace moves it there | Aeos panels |

## How Keys Are Handled

The agent's [keyboard hook](os-changes.md#keyboard-hook) handles global bindings. The launcher handles its own shortcuts. The global binding table is in `agent/crates/aeos-agent-core/src/keys.rs`. Both `aeosctl keys` and Settings > Keys show that list.

If the shell fails to start 3 times in a row at sign-in, the agent leaves the keys to Windows.

## Troubleshooting

For intermittent shortcuts, run `aeosctl keys diagnose`, try the shortcut, then run the command again. Compare the number of matches and dropped actions. The last 32 actions include queue time, command duration, and errors. The counters cover the agent's lifetime. Action history starts on request and stays in memory. Run `aeosctl keys stop-diagnostics` to clear it and stop recording.

Open Central Command with the bar button and choose Settings > Keys. If the agent is running, Restart hotkeys reinstalls its keyboard and mouse hooks. From a terminal, use `aeosctl keys restart`. The separate `aeosctl keys reload` command only rereads the modifier.

Win+X > Agent status shows a notification. Click it to open Settings > Keys. If the agent stops answering, Aeos alerts you automatically. Windows retries a crashed agent up to three times, one minute apart. If it stays down, run the Aeos agent task in Task Scheduler.
