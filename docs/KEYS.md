# Keys

The default key bindings. Mod is the keys modifier (<kbd>Win</kbd> by default). Update this file whenever a binding changes.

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
| Mod+H/J/K/L, Mod+arrows | focus the window to the left, below, above or to the right |
| Mod+Shift+H/J/K/L, Mod+Shift+arrows | move the focused window left, down, up or right |

## Windows Keys

- Win+L stays with Windows and locks the PC. With Win as the modifier, use Mod+Right to focus right.
- Ctrl+Esc opens Start. With Win as the modifier, tapping Win alone does nothing.
- Win+Ctrl+Alt+Backspace turns Aeos's keys off and shows the Windows taskbar, until you sign in again.

## How Keys Are Handled

The agent's keyboard hook handles every binding ([Windows track stage 2](os-changes.md#stage-2-keys-and-input)). It runs each one as a fixed `wakuc` command. The binding table is in `agent/crates/aeos-agent-core/src/keys.rs`, and `aeosctl keys` lists it. The settings window shows the same list.

If the shell fails to start 3 times in a row at sign-in, the agent leaves the keys to Windows.
