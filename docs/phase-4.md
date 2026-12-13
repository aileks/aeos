# Phase 4: Keys, Mouse, and Windows Panels

Status: planned. See [development](../DEVELOPMENT.md).

## Goal

Finish the agent's input handling and replace Windows' own panels with Aeos's. Every change is optional and starts unchecked.

## Scope

Four groups. Each is one checkbox in the installer. Settings > Windows has a toggle for each change inside the group.

### Keyboard Remaps

- Caps Lock becomes Escape or Ctrl. This is one setting with two choices.
- The Copilot key opens the launcher. The key sends Win+Shift+F23.
- The hook remaps keys live. No reboot.

### Mouse and Pointer

- Focus follows the mouse (Windows' "X-Mouse").
- Mouse acceleration off.
- No Sticky Keys or Filter Keys prompts.

### Window Behavior

- Super+left-drag moves a window, and Super+right-drag resizes it, from anywhere in the window. Super+dragging a tiled window floats it, the way waku already treats a mouse move.
- Aero Shake off.
- No maximizing or arranging when a window is dragged to a screen edge.
- Windows' own Alt+Tab shows windows only, without Edge tabs. This matters only while the Aeos switcher is off.

### Aeos Panels

- Win+A opens quick settings, Win+N the notification popup, and Win+S the launcher.
- Win+X opens a new power-user menu. It holds:
  - Windows' admin tools: Terminal (admin), Task Manager, Device Manager, Disk Management, Event Viewer, Computer Management, Network Connections, System, Installed apps, and Run.
  - Aeos tools: reload the shell, agent status, revert all, and Settings.
  - Buttons for the Windows Settings pages for startup apps, Windows Update, power, and default apps.
  - Power actions stay in the power menu.
- Alt+Tab opens a new window switcher. Windows are listed most recently used first, across all workspaces.
- Win+Tab opens a new overview: a grid of every workspace with live thumbnails of its windows.
- Windows' volume and brightness flyout is hidden, so only Aeos's OSD shows.
- Windows 11 shows the full classic right-click menu.

## APIs Used

- One `WH_KEYBOARD_LL` hook already handles the bindings ([Keyboard Hook](os-changes.md#keyboard-hook)). This phase adds a `WH_MOUSE_LL` hook on the same thread for Super+drag. Remaps use `SendInput`.
- Pointer settings use [SystemParametersInfoW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow): `SPI_SETACTIVEWINDOWTRACKING` for focus follows mouse, `SPI_SETMOUSE` for acceleration, and the Sticky Keys and Filter Keys flags.
- Super+drag moves and resizes windows with `SetWindowPos`.
- The flyout is hidden with `FindWindowW` and `ShowWindow`. This is a window trick with no setting behind it, so it is listed with the Windows build it was verified on.
- The classic context menu is a registry value.
- The switcher and overview use waku's live window previews ([WindowThumbnail](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#live-window-previews-windowthumbnail)) and `S.TaskbarModel`.
- Prior art for the hooks: GlazeWM's [keyboard_hook.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/keyboard_hook.rs) and [win-hotkeys](https://github.com/iholston/win-hotkeys). For an Alt+Tab window list, see komorebi's [windows_api.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/windows_api.rs) (read only).

## Design Notes

- The hook callback only matches the key and queues the action, as it does now. Each decision stays far below `LowLevelHooksTimeout`.
- The panels group adds bindings for keys Windows owns. They go into the agent's binding table only while the group is on. Off returns each key to Windows.
- Every change goes through the agent's catalog and journal, like the existing changes.
- Update [KEYS.md](KEYS.md) with the new bindings when this phase lands.

## Done When

- Each group, and each change in it, turns on and off on its own. Off restores Windows' own behavior.
- Every new binding works, including over an admin window.
- The recovery hotkey still returns every key to Windows.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled: every change is opt-in, in four groups with single toggles in Settings. Caps Lock offers Escape or Ctrl. Super+drag floats tiled windows. Win+X holds admin tools, Aeos tools, and Settings shortcuts. Alt+Tab lists recent windows across all workspaces. Win+Tab shows every workspace.
- Still to settle: the rest of the key map, such as scratchpad and layout keys.
