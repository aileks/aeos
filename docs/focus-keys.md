# Focus Keys

Status: research only. The [current bindings](KEYS.md#bindings) keep directional focus on the arrows and leave Win+L with Windows. The ideas below are outside phase 9.

## Goal

- In `mainStack`, the default layout, Mod+J and Mod+K focus the next and previous window in the stack order, as in dwm.
- In the other layouts, Mod+H/J/K/L focus by direction.
- With Win as the modifier, Win+L focuses right instead of locking the PC.

## What Aeos Does Now

- The [agent's window manager](os-changes.md#window-manager) handles Mod+arrows directly. Mod+J/K follows each layout's tile order and wraps. Mod+Shift+J/K swaps in that same order.
- Mod+H and Mod+L have no default binding. The agent rejects custom shortcuts that take Win+L.

## Earlier waku Research

These observations predate the [phase 8 tiler](phase-8.md#workspaces-and-tiling). Aeos now starts waku with `--no-tiling`.

From the [tiling design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/design.md) and `tiling_engine.cpp` at the pinned tag:

- `focus left|right|up|down` picks the nearest tiled window by slot center, with the sideways offset counting double. It doesn't wrap. In `mainStack`, the main window fills the left half, so "down" and "up" from it find nothing, and "down" in the stack never reaches the main window. That is why J/K feel wrong in this layout.
- `focus next|previous` follow the stack order and wrap at both ends (`TilingEngine::focusStep`). With no tiled window focused, next picks the first window and previous the last.
- `wakuc tile status` reports the layout in force for the focused window's workspace, for example `layout=mainStack`. The layouts are `mainStack`, `mainStackTop`, `columns`, `rows`, `bsp`, `grid`, and `centerMain`.
- In QML, `S.Tiling.currentLayout` holds the same layout name and has a change signal. `S.Tiling.focusNext()` and `S.Tiling.focusPrevious()` exist, but there is no directional focus method.
- One `wakuc tile status` call took about 55 ms from Git Bash on this PC.

## Layout-Aware J and K

The agent already knows the focused monitor, active workspace, layout, and tile order. It could select a direction or step through the order without asking waku or passing the layout through the shell.

The open design question is how directional J/K would affect swaps. Currently, moving focus and swapping use the same order in every layout.

Mod+H and Mod+L would be directional in `mainStack`, so they move between the main window and the stack. Mod+arrows keep working in every layout.

## Taking Win+L

- A low-level keyboard hook can't block Win+L. Windows handles the shortcut itself ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/1286619/blocking-windows-hotkeys-in-an-application)). GlazeWM's README says LWin+L is reserved by the OS ([summary of it](https://k88936.github.io/blogs/learning/a-tiled-windows-manager-on-windows.html)).
- The only method found is the per-user policy value `DisableLockWorkstation` = 1 under `HKCU\Software\Microsoft\Windows\CurrentVersion\Policies\System` ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/1306201/i-want-to-disable-windows-l-key-on-windows10-ltsc)). Microsoft lists it as the "Remove Lock Computer" policy (`DisableLockComputer` in [ADMX_CtrlAltDel](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-ctrlaltdel)).
- The value turns off every way to lock, not only Win+L: Ctrl+Alt+Del's Lock and Start's Lock go too. One report says there is then no way to lock the PC.
- To lock anyway, Jwno's cookbook clears the value, calls `LockWorkStation`, then sets it again ([Jwno](https://agent-kilo.github.io/jwno/cookbook/bind-win-l-to-something-else.html)). Its caveat is that the screen never locks automatically, even after waking from sleep.
- So the change has a security cost. It must be optional, start unchecked, and warn about the lost automatic lock.

### Possible Design

- An optional change in the Aeos panels group, for example `win-l-key`, recorded in the journal like the other Windows keys. It takes effect only with Win as the modifier. With Alt or Ctrl+Alt, Aeos doesn't need it.
- While it is on, the agent writes `DisableLockWorkstation` and binds Win+L to focus right.
- A proposed replacement lock command would need a dedicated shortcut and a power menu entry. It would need to restore the policy reliably after unlocking.
- Revert-all, uninstall, and the recovery hotkey give Win+L back. If the agent stops while the value is set, Win+L and locking stay off until revert or a restart of the agent. That needs a clear note in the README disclaimer.
- [Phase 7](phase-7.md) changes the lock screen too. The two have to be checked together.

## Open Questions

- How should directional focus work in monocle, where all tiled windows share one frame?
- Does `DisableLockWorkstation` take effect at once on build 26300, or only after signing in again?
- With the value set, does the agent's hook see Win+L as an ordinary key?
- Which automatic locks does the value stop: idle lock, lock on resume, Dynamic Lock, and screen saver lock?
- Can the agent clear the value, lock, and set it again before the lock screen reads it?
- Which key locks the PC in Aeos?

## Sources

- waku [tiling design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/design.md) and [wakuc](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md) at v0.13.4, and `waku_services.qmltypes` from the same release.
- The Win+L pages above were read through search result summaries only. Read them in full before building.
