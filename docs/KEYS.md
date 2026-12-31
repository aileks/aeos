# Keys

These are the default keyboard shortcuts in Aeos. `Mod` refers to your chosen modifier key—<kbd>Win</kbd> by default, or whatever you picked during setup.

A few shortcuts (`Mod+Shift+C`, `Mod+Shift+N`, `Mod+Shift+E`, and `Mod+Shift+R`) include `Shift` so they don't collide with built-in Windows shortcuts (`Win+C`, `Win+N`, `Win+E`, and `Win+R`). If you enable the **Aeos panels** option in Windows settings, plain `Win+N` also opens the notification pop-up.

## Bindings

| Keys | Action | ID |
| --- | --- | --- |
| `Mod+Enter` | Open Windows Terminal | `terminal` |
| `Mod+D` | Open the launcher | `launcher` |
| `Mod+Shift+C` | Toggle Central Command on the last page you viewed | `central-command` |
| `Mod+Shift+N` | Toggle the notification pop-up | `notifications` |
| `Mod+Shift+E` | Open the power menu | `power-menu` |
| `Mod+Shift+R` | Reload the shell | `reload-shell` |
| `Mod+Comma` | Open Settings in Central Command | `settings` |
| `Mod+Shift+/` | Show a searchable list of every active shortcut | `keyboard-shortcuts` |
| `Mod+Q` | Close the focused window | `close` |
| `Mod+F` | Make the focused window fullscreen over the bar, or return it to its previous spot | `fullscreen` |
| `Mod+1`–`9` | Switch to workspace 1–9 on the focused window's monitor (or the monitor under your cursor if none is focused) | `workspace-1` to `workspace-9` |
| `Mod+Shift+1`–`9` | Send the focused window to workspace 1–9 without switching away | `send-to-workspace-1` to `send-to-workspace-9` |
| `Mod+Arrows` | Move focus to a window in that direction, crossing monitors if needed | `focus-left`, `focus-down`, `focus-up`, `focus-right` |
| `Mod+Shift+Arrows` | Move the focused tiled window within its workspace (floating windows and windows in the Float layout stay put) | `move-left`, `move-down`, `move-up`, `move-right` |
| `Mod+Shift+Space` | Toggle the focused window between floating and tiled | `float` |
| `Mod+[`, `Mod+]` | Switch to the previous or next tiling layout | `previous-layout`, `next-layout` |
| `Mod+Minus`, `Mod+Equals` | Shrink or grow the main area, the focused column in Columns, or the focused window's half of its split in BSP (no effect in Monocle or Float) | `shrink-main`, `grow-main` |
| `Mod+J`, `Mod+K` | Focus the next or previous tiled window | `focus-next`, `focus-previous` |
| `Mod+Shift+J`, `Mod+Shift+K` | Swap the focused window with the next or previous tiled window | `swap-next`, `swap-previous` |

### How Layouts, Focus, and Workspaces Behave

Moving focus or swapping windows wraps around at both ends, and swapping keeps focus on the window you moved. Each layout orders windows slightly differently:

- **Main + Stack** starts with the main window, then steps down the stack from top to bottom.
- **BSP** visits the left or top side of each split first, then the right or bottom side.
- **Monocle** and **Float** follow the order in which windows were added.
- **Columns** moves from left to right.

In **BSP**, each new window splits the last tile you focused and takes the right or bottom side. The very first split follows the longer side of your screen, and every split after that alternates direction—side by side, then stacked—even if you've resized them. Minimized windows are ignored when choosing a split direction, and restoring one won't flip the orientation of other tiles. You can drag any shared border to resize a split, and closing a window hands its space back to the other half of the split (which may re-orient to preserve the alternating pattern).

To rearrange windows in BSP, use `Mod+Shift+Arrows`:

- If a window fills its entire side, moving it toward the opposite side swaps it with everything over there (for example, with one window on the right and two on the left, moving the right window left gives it the full left side).
- If a window shares its side with others, it swaps with the nearest window in that direction.
- If there's no window in that direction, the focused window breaks out of its split and claims that edge. For instance, moving the top of two stacked windows to the left places them side by side. Press the same shortcut again to claim more of that side until the window fills it.

Each monitor gets its own set of nine workspaces. Launching an app that matches a workspace rule automatically switches to that workspace, and focusing a window on a hidden workspace (from the taskbar or `Alt+Tab`) switches to its workspace as well.

If you unplug a monitor, its windows move to the next connected monitor while keeping their workspace numbers (ordered left to right, then top to bottom, wrapping back to the first monitor). When that monitor is plugged back in, its original windows and layouts return—except for any windows you manually moved in the meantime, which stay where you put them.

## Custom Shortcuts

Open **Settings > Keys** to rebind, clear, or reset any shortcut, or to add shortcuts for your own apps and commands. Each action has a single binding. Default shortcuts automatically follow your chosen `Mod` key, while a custom override stays fixed to the exact keys you recorded. If you record the current default key combo, Aeos clears the override so it follows `Mod` again. You can only record one shortcut at a time—press `Esc` to cancel.

If you already assigned `Mod+Shift+/` to another action before updating, Aeos keeps your existing binding and leaves the shortcut list unbound until you assign it one. You can also open the shortcut list anytime via `Win+X` > **Keyboard shortcuts**.

Custom bindings are stored under `keys.bindings` in `%LOCALAPPDATA%\aeos\settings.json`, keyed by the IDs in the table above. Omitting an ID uses the default shortcut, while setting it to `null` disables the action. Custom apps and commands are saved under `shellActions` using their own IDs.

[Normal and silent upgrades](../INSTALL.md#upgrades) preserve all of your custom shortcuts. A clean installation resets them—along with any custom app or command shortcuts—and switches defaults to whatever modifier you pick during setup.

A few rules apply to custom shortcuts:

- Every shortcut must include `Win`, `Ctrl`, or `Alt`.
- Two actions can't share the same shortcut.
- `Win+L`, `Ctrl+Alt+Delete`, and the recovery shortcut can't be reassigned.
- If a shortcut conflicts with a built-in Windows key, Settings warns you what Windows uses it for and asks before taking it over. The same check runs if you change your `Mod` key or turn on an option under **Settings > Windows** that claims a Windows shortcut.
- If your saved shortcuts file contains invalid entries, the agent falls back to the defaults and **Settings > Keys** explains what went wrong.

Because the agent runs with administrator rights, it never launches apps or commands directly—instead, it hands them off to the shell, which runs them under your normal user account.

## Launcher

These shortcuts only apply while you're typing in the launcher's search box. Standard Windows text-editing shortcuts work as usual.

| Keys | Action |
| --- | --- |
| `Ctrl+N`, `Down` | Select the next result |
| `Ctrl+P`, `Up` | Select the previous result |
| `Ctrl+G`, `Esc` | Close the launcher |
| `Enter` | Open or run the selected result |
| `Ctrl+Shift+Enter` | Run the selected app as administrator |

Select or hover over a supported app to see the **Run as admin** option (Windows handles the elevation prompt). `Ctrl+Shift+Enter` does nothing for unsupported apps, Steam links, calculator results, shell actions, or shell commands.

## Windows Keys

- `Win+L` always stays with Windows so you can lock your PC.
- When `Win` is your modifier, Aeos takes over `Win+Shift+Space` (input language switching) as well as `Win+Minus` and `Win+Plus` (Magnifier). You can still switch input languages with `Win+Space`.
- `Ctrl+Esc` opens the Start menu. When `Win` is your modifier, tapping the Windows key by itself does nothing.
- `Win+Ctrl+Alt+Backspace` is the emergency escape hatch back to Windows. It closes the Aeos shell and turns off shortcuts, tiling, and workspace switching until you [start Aeos again](../INSTALL.md#undoing-changes) or sign back in. If something didn't restore on the first try, you can press it again.

### Without Explorer

Only development builds can replace Explorer's desktop so far. Windows needs that desktop for these shortcuts, so Aeos handles them while it's gone, whichever modifier you use. If you assign one of them to something else, your shortcut comes first.

| Keys | Action |
| --- | --- |
| `Ctrl+Esc`, `Win+S` | Open the launcher |
| `Win+E` | Open File Explorer |
| `Win+R` | Open the Run dialog |
| `Win+Shift+S` | Take a screenshot with Snipping Tool |
| `Win+X` | Toggle the power-user menu |
| `Win+N` | Toggle the notification pop-up |
| `Win+Tab` | Open the workspace overview |
| `Alt+Tab`, `Alt+Shift+Tab` | Open the window switcher |

`Win+V`, `Win+Period`, and `Win+G` don't work without Explorer's desktop, because Windows opens the clipboard history, the emoji panel, and Game Bar through it.

Tapping `Win` by itself does nothing. To open the launcher with it, set `winTap` to `"launcher"` under `keys` in `%LOCALAPPDATA%\aeos\settings.json`. Combinations never count as a tap.

## Optional Keys

These shortcuts are only active if you turn on their corresponding option in the installer or under **Settings > Windows**. Note that `Win+A`, `Win+N`, `Win+X`, and `Win+Tab` only belong to Aeos when `Win` is your modifier—if you use `Alt` or `Ctrl+Alt` instead, Windows keeps them.

| Keys | Action | Group |
| --- | --- | --- |
| `Caps Lock` | Sends `Escape`, or acts as `Ctrl` | Keyboard remaps |
| `Copilot` key | Opens the launcher | Keyboard remaps |
| `Mod` + left-drag | Moves the window under your cursor (floating it if it was tiled; dropping it on another monitor moves it to that monitor's active workspace) | Window behavior |
| `Mod` + right-drag | Resizes the window from the nearest corner (tiled windows stay tiled) | Window behavior |
| `Win+A` | Toggles quick settings (requires the quick settings widget on the bar) | Aeos panels |
| `Win+N` | Toggles the notification pop-up | Aeos panels |
| `Win+X` | Toggles the power-user menu | Aeos panels |
| `Alt+Tab` | Opens the window switcher or cycles to the next window (release `Alt` or click a window to switch) | Aeos panels |
| `Alt+Shift+Tab` | Opens the window switcher or cycles to the previous window | Aeos panels |
| `Esc` (with switcher open) | Closes the window switcher without switching windows | Aeos panels |
| `Win+Tab` | Opens the workspace overview showing all nine workspaces on the focused monitor; click or press `Enter` to switch, or drag a window to move it | Aeos panels |

## How Keys Are Handled

Global shortcuts are captured by the agent's keyboard hook, and its window manager carries out the window and workspace actions. The launcher handles its own search shortcuts directly. If you're browsing the source code, the default bindings live in `agent/crates/aeos-agent-core/src/keys.rs`. You can see every active action and its current shortcut in **Settings > Keys** or by running `aeosctl keys`.

As a safety net, if the shell fails to start three times in a row when you sign in, the agent backs off and leaves all keyboard shortcuts to Windows.

## Troubleshooting

`aeosctl` isn't added to your `PATH`, so run it by its full path in PowerShell—for example, `& "$env:ProgramFiles\aeos\aeosctl.exe" keys`.

- **Custom shortcuts not working:** Check **Settings > Keys** or run `aeosctl keys` to see why a binding was rejected. If the agent can't read or parse `settings.json` during a reload, it keeps using your previous shortcuts and tiling settings. If it can't read the file at startup, it falls back to the defaults.
- **Shortcuts feeling flaky or intermittent:** Run `aeosctl keys diagnose`, trigger the shortcut, and run the command again to compare matched shortcuts against dropped actions. The last 32 actions include queue time, duration, and any errors. Lifetime counters are always tracked, while action history only records in memory once you start diagnostics—run `aeosctl keys stop-diagnostics` to clear it and stop recording.
- **Hotkeys stopped responding:** Open Central Command from the bar and go to **Settings > Keys**. If the agent is running, click **Restart hotkeys** to reinstall its keyboard and mouse hooks, or run `aeosctl keys restart` from a terminal. Run `aeosctl reload` to re-read your modifier, custom shortcuts, and tiling settings from `settings.json`.
- **Checking agent health:** Open `Win+X` > **Agent status** to check the agent and get a status notification—clicking the notification jumps straight to **Settings > Keys**.
- **Agent disconnects or crashes:** If the shell loses its connection to the agent, Aeos tries to reconnect before alerting you and lets you know once it's back. If the agent crashes, Aeos restarts it immediately; if restarting doesn't fix it, Aeos returns you to Windows, and you can [start it again](../INSTALL.md#undoing-changes) without signing out.
