# Focus Keys

Status: research only. Nothing here is built. Notes for two key changes: Mod+J and Mod+K follow the stack order in the main and stack layout, and Aeos takes Win+L from Windows so Mod+H/J/K/L work in every layout with Win as the modifier.

## Goal

- In `mainStack`, the default layout, Mod+J and Mod+K focus the next and previous window in the stack order, as in dwm.
- In the other layouts, Mod+H/J/K/L stay directional.
- With Win as the modifier, Win+L focuses right instead of locking the PC.

## What Aeos Does Now

- Mod+H/J/K/L and Mod+arrows run `wakuc tile focus left|down|up|right` ([KEYS.md](KEYS.md)). Mod+] and Mod+[ run `wakuc tile focus next|previous`.
- With Win as the modifier, the agent leaves Win+L to Windows, which locks the PC. KEYS.md tells you to use Mod+Right. The rule is in `agent/crates/aeos-agent-core/src/keys.rs`, where `action()` returns nothing for Win+L.
- With Alt or Ctrl+Alt as the modifier, Mod+L already focuses right.

## waku's Tiler

From the [tiling design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/design.md) and `tiling_engine.cpp` at the pinned tag:

- `focus left|right|up|down` picks the nearest tiled window by slot center, with the sideways offset counting double. It doesn't wrap. In `mainStack`, the main window fills the left half, so "down" and "up" from it find nothing, and "down" in the stack never reaches the main window. That is why J/K feel wrong in this layout.
- `focus next|previous` follow the stack order and wrap at both ends (`TilingEngine::focusStep`). With no tiled window focused, next picks the first window and previous the last.
- `wakuc tile status` reports the layout in force for the focused window's workspace, for example `layout=mainStack`. The layouts are `mainStack`, `mainStackTop`, `columns`, `rows`, `bsp`, `grid`, and `centerMain`.
- In QML, `S.Tiling.currentLayout` holds the same layout name and has a change signal. `S.Tiling.focusNext()` and `S.Tiling.focusPrevious()` exist, but there is no directional focus method.
- One `wakuc tile status` call took about 55 ms from Git Bash on this PC.

## Layout-Aware J and K

The agent's hook picks the action, and a worker thread runs it as a `wakuc` command. The hook can't block on a reply, so the choice by layout happens on the worker thread or in the shell.

1. **The agent asks first.** The worker runs `wakuc tile status`, reads `layout=`, then runs `tile focus next|previous` or `tile focus down|up`. No new request or shell code. Two calls per key press, about 100 ms in total. The parsing depends on waku's status text, which can change between releases.
2. **The shell decides.** A new IPC function, for example `wakuc call aeos focusStack next`, calls `S.Tiling.focusNext()` in `mainStack`. Other layouts need directional focus, which QML doesn't offer, so the shell would have to run `wakuc` itself. One call in `mainStack`, more elsewhere.
3. **The shell tells the agent the layout.** The shell sends `S.Tiling.currentLayout` to the agent whenever it changes, like `aeosctl keys reload` for the modifier. The agent then picks the command with no extra call. This needs a new request, and the agent's copy can be stale for a moment after a workspace switch.

Option 1 is the simplest and needs no new request. Measure the delay on a real key press before choosing option 3.

Mod+H and Mod+L stay directional in `mainStack`, so they move between the main window and the stack. Mod+] and Mod+[ keep working in every layout.

## Taking Win+L

- A low-level keyboard hook can't block Win+L. Windows handles the shortcut itself ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/1286619/blocking-windows-hotkeys-in-an-application)). GlazeWM's README says LWin+L is reserved by the OS ([summary of it](https://k88936.github.io/blogs/learning/a-tiled-windows-manager-on-windows.html)).
- The only method found is the per-user policy value `DisableLockWorkstation` = 1 under `HKCU\Software\Microsoft\Windows\CurrentVersion\Policies\System` ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/1306201/i-want-to-disable-windows-l-key-on-windows10-ltsc)). Microsoft lists it as the "Remove Lock Computer" policy (`DisableLockComputer` in [ADMX_CtrlAltDel](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-ctrlaltdel)).
- The value turns off every way to lock, not only Win+L: Ctrl+Alt+Del's Lock and Start's Lock go too. One report says there is then no way to lock the PC.
- To lock anyway, Jwno's cookbook clears the value, calls `LockWorkStation`, then sets it again ([Jwno](https://agent-kilo.github.io/jwno/cookbook/bind-win-l-to-something-else.html)). Its caveat is that the screen never locks automatically, even after waking from sleep.
- So the change has a security cost. It must be optional, start unchecked, and warn about the lost automatic lock.

### Possible Design

- An optional change in the Aeos panels group, for example `win-l-key`, recorded in the journal like the other Windows keys. It takes effect only with Win as the modifier. With Alt or Ctrl+Alt, Aeos doesn't need it.
- While it is on, the agent writes `DisableLockWorkstation` and binds Win+L to focus right.
- Aeos offers its own lock: a Lock entry in the power menu and a key, for example Mod+Shift+L, which is now "move right". The agent clears the value, calls `LockWorkStation`, and sets the value again on `WTS_SESSION_UNLOCK`.
- Revert-all, uninstall, and the recovery hotkey give Win+L back. If the agent stops while the value is set, Win+L and locking stay off until revert or a restart of the agent. That needs a clear note in the README disclaimer.
- [Phase 7](phase-7.md) changes the lock screen too. The two have to be checked together.

## Open Questions

- Should `mainStackTop` and `centerMain` also use the stack order for J and K?
- Does `DisableLockWorkstation` take effect at once on build 26300, or only after signing in again?
- With the value set, does the agent's hook see Win+L as an ordinary key?
- Which automatic locks does the value stop: idle lock, lock on resume, Dynamic Lock, and screen saver lock?
- Can the agent clear the value, lock, and set it again before the lock screen reads it?
- Which key locks the PC in Aeos?

## Sources

- waku [tiling design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/design.md) and [wakuc](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md) at v0.13.4, and `waku_services.qmltypes` from the same release.
- The Win+L pages above were read through search result summaries only. Read them in full before building.
