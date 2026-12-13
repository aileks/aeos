# Keys

The default key bindings. Mod is the keys modifier (<kbd>Win</kbd> by default). Update this file whenever a binding changes.

## Bindings

| Keys | Action |
| --- | --- |
| Mod+Enter | open Windows Terminal |
| Mod+D | open the launcher |
| Mod+Shift+N | open the notification center |
| Mod+Shift+E | open the power menu |
| Mod+Shift+R | reload the shell |
| Mod+Comma | open the settings window |
| Mod+Q | close the focused window |
| Mod+F | fullscreen the focused window (waku's monocle) |
| Mod+1-9 | go to workspace 1-9 |
| Mod+Shift+1-9 | move the focused window to workspace 1-9 |
| Mod+H/J/K/L, Mod+arrows | focus the window to the left, below, above or to the right |
| Mod+Shift+H/J/K/L, Mod+Shift+arrows | move the focused window left, down, up or right |

## Windows Keys

- Win+L stays with Windows and locks the PC. With Win as the modifier, use Mod+Right to focus right.
- Ctrl+Esc opens Start.

## How Keys Are Handled

Today the shell writes these bindings to `keys.conf`, and waku's `wakukeys` registers them. Windows keeps any combination it already owns, so some bindings may be missing. Setup lists them under `keys.unavailable` in `%LOCALAPPDATA%\aeos\settings.json`.

From [Windows track stage 2](windows.md#stage-2-keys-and-input), the agent's keyboard hook handles every binding and none are missing.
