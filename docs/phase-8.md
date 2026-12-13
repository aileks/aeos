# Phase 8: Aeos Workspaces and Tiler

Status: planned. See [development](../DEVELOPMENT.md).

## Goal

The agent owns workspaces and tiling, so Aeos no longer depends on Windows' virtual desktops or waku's tiler.

## Scope

- waku runs with `--no-tiling`, and the agent tiles windows.
- Each monitor has its own fixed set of workspaces, 1 to 9, matching Mod+1-9. Empty workspaces hide in the bar.
- **Layouts:** BSP, main and stack, monocle, and columns. Each workspace keeps its own layout.
- **App rules:** an app opens on its assigned workspace. The existing float and ignore rules carry over.
- **Floating windows stay above tiled ones.** The agent knows every floating window, including ones floated by a rule or a title-bar drag, and replaces phase 4's partial fix.
- **Admin windows are tiled too.** The agent runs elevated, so it can move, resize, and close elevated windows, which waku can't.
- The bar's workspaces widget reads the agent instead of `S.Workspaces`. Windows' virtual desktops are no longer used.
- Monitors being added and removed, sleep and resume, and session lock and unlock are handled (`WM_DISPLAYCHANGE`, `WM_DEVICECHANGE`, `WM_POWERBROADCAST`, `WTS_SESSION_LOCK`).

## APIs Used

- `SetWinEventHook` reports window events. `SetWindowPos` and `DeferWindowPos` place windows.
- Windows on other workspaces are hidden by cloaking them through the undocumented `IApplicationViewCollection` COM interface. It is listed with the Windows build it was verified on.
- Prior art: GlazeWM's [window_listener.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/window_listener.rs), [com.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/com.rs) and [platform_sync.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm/src/commands/general/platform_sync.rs); komorebi's [winevent_listener.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/winevent_listener.rs), [com](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/com), [cloaked.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/cloaked.rs) and [monitor_reconciliator](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/monitor_reconciliator) (read only).

## Design Notes

- The journal records which windows the agent has cloaked, so the next start can uncloak them if the agent was killed. A cloaked window can't be told apart from one on another virtual desktop, so nothing else would bring it back.
- Revert-all and the recovery hotkey uncloak every recorded window.
- Workspace state lives in the agent. The shell reads it through `aeosctl` and gets updates through `wakuc call aeos`.

## Done When

- Daily use works without virtual desktops. Switching, moving windows, rules, and layouts survive a restart of Aeos.
- A killed agent leaves no window hidden after the next start.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled: cloaking hides windows. Each monitor has workspaces 1 to 9. The layouts are BSP, main and stack, monocle, and columns.
- Still to settle: how the existing tiler settings (layout, gap, ratio, and rules) carry over.
