# Phase 4: Keys, Mouse, and Windows Panels

Status: finished, except hiding Windows' volume and brightness flyout.

## Goal

Finish the agent's input handling and replace Windows' own panels with Aeos's. Every change is optional and starts unchecked on a new install.

## Scope

New tiler bindings for every install, and four optional groups. In the installer, each group is a checkbox with a checkbox for each of its changes under it. Settings > Windows has a toggle for each change.

### Tiler Bindings

These are default bindings. [Settings > Keys](KEYS.md#custom-shortcuts) can change or clear them.

- Mod+Shift+Space floats or tiles the focused window.
- Mod+[ and Mod+] cycle the layouts on the active workspace, forward and backward.
- Mod+Minus and Mod+Equals shrink and grow the main area.
- Mod+J and Mod+K focus the next and previous tiled window. Mod+arrows focus by direction.
- [Phase 7](phase-7.md) added Mod+Shift+J/K for swaps in main and stack. [Phase 8](phase-8.md#workspaces-and-tiling) extended swaps to every layout.
- With Win as the modifier, these take Win+Shift+Space (input language switch), Win+Minus and Win+Plus (Magnifier) from Windows.

### Keyboard Remaps

- Caps Lock becomes Escape or Ctrl. This is one setting with two choices. The installer's checkbox picks Escape.
- The Copilot key opens the launcher. The key sends Win+Shift+F23.
- The hook remaps keys live. No reboot.

### Mouse and Pointer

- Focus follows the mouse (Windows' "X-Mouse"). The window under the pointer gets focus but isn't raised.
- Mouse acceleration off.
- No Sticky Keys or Filter Keys prompts.

### Window Behavior

- Mod+left-drag moves the window under the pointer and floats it if tiled. Mod+right-drag resizes from the nearest corner and keeps a tiled window tiled. Both follow the configured modifier.
- Aero Shake off.
- No maximizing or arranging when a window is dragged to a screen edge.
- Windows' own Alt+Tab shows windows only, without Edge tabs. This matters only while the Aeos switcher is off.

### Aeos Panels

- Beta 2 adds optional [notification pop-ups](os-changes.md#notification-pop-ups) for all key modifiers.
- With Win as the keys modifier, Win+A opens quick settings and Win+N the notification popup. With Alt or Ctrl+Alt as the modifier, Windows keeps Win+A, Win+N, Win+X, and Win+Tab. The launcher stays on Mod+D, so Win+S stays with Windows.
- Win+X opens a new power-user menu. It holds:
  - Windows tools include Admin Terminal, Task Manager, Device Manager, Disk Management, Event Viewer, Computer Management, Network Connections, System, Installed apps, and Run.
  - Aeos tools include reload, agent status, revert all, and Settings. Agent status shows a notification with the agent's state and any error. Click it to open Settings > Keys.
  - Revert all requires a second click. The menu shows progress, closes on success, and displays recovery errors so you can retry or dismiss it.
  - Buttons for the Windows Settings pages for startup apps, Windows Update, power, and default apps.
  - Power actions stay in the power menu.
- Alt+Tab opens a new window switcher. Windows are listed most recently used first, across all workspaces, as a row of live thumbnails with each app's icon and title. Hold Alt and press Tab or Shift+Tab to move. Release Alt to switch, or press Esc to cancel.
- Win+Tab shows the focused monitor's nine workspaces. Click a window or use the arrows and Enter to focus it. Click an empty workspace to switch to it. Drag a thumbnail to move that window. Esc closes the overview. See the [second monitor finding](KNOWN_ISSUES.md#workspaces-and-tiling).
- Planned, not built yet: Windows' volume and brightness flyout is hidden, so only Aeos's OSD shows. No flyout window was found on build 26300.
- Windows 11 shows the full classic right-click menu.

## APIs Used

- One `WH_KEYBOARD_LL` hook already handles the bindings ([Keyboard Hook](os-changes.md#keyboard-hook)). This phase adds a `WH_MOUSE_LL` hook on the same thread for Super+drag. Remaps use `SendInput`.
- Pointer settings use [SystemParametersInfoW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow): `SPI_SETACTIVEWINDOWTRACKING` for focus follows mouse, `SPI_SETMOUSE` for acceleration, and the Sticky Keys and Filter Keys flags.
- Super+drag moves windows with `SetWindowPos`. For resize, the agent posts `WM_SYSCOMMAND` with `SC_SIZE` and the corner. When the right button comes up, the agent posts `WM_LBUTTONUP` to the same window. This ends the native border drag even if the release was queued before Windows started resizing.
- The flyout would be hidden with `FindWindowW` and `ShowWindow`. This is a window trick with no setting behind it, so it is listed with the Windows build it was verified on.
- The classic context menu is a registry value.
- The switcher and overview use waku's live window previews ([WindowThumbnail](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#live-window-previews-windowthumbnail)) and the agent's `WorkspaceState`. The switcher combines managed windows with waku's taskbar list.
- Prior art for the hooks: GlazeWM's [keyboard_hook.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/keyboard_hook.rs) and [win-hotkeys](https://github.com/iholston/win-hotkeys). For an Alt+Tab window list, see komorebi's [windows_api.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/windows_api.rs) (read only).

## Design Notes

- The hook callback only matches the key and queues the action, as it does now. Each decision stays far below `LowLevelHooksTimeout`.
- The panels group adds bindings for keys Windows owns. Disabling a panel shortcut returns the key to Windows.
- The journal records remaps, Mod+drag, and optional panel keys even when only the hook changes. A [clean installation](phase-9.md#installer-upgrades) can restore these options without resetting unrelated Windows settings.
- `aeosctl apply --group <group>` and `revert --group <group>` act on `pointer`, `window-behavior`, `remaps`, or `panels`. A matching Windows value can appear as applied in `aeosctl status` without an Aeos record. Setup preselects only recorded, applied changes.
- Super+drag moves windows from a separate thread that keeps only the latest pointer position, so a hung window can't stall the hook.
- Phase 4 could raise only windows floated through the agent. The [window manager](os-changes.md#window-manager) now tracks floats from rules and title-bar drags too. Their stacking order still needs installed testing.
- While the switcher is open, the hook sends Tab, Shift+Tab, Esc and the Alt release to the shell instead of Windows.

## Done When

- Apply and restore each group and each change separately. Verify that restoration returns Windows to its previous behavior.
- Every new binding works, including over an admin window.
- The recovery hotkey still returns every key to Windows.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled: every change is opt-in, in four groups with single toggles in Settings. Caps Lock offers Escape or Ctrl, and the installer picks Escape. Focus follows the mouse without raising. Super+drag uses the keys modifier. A move floats a tiled window, and a resize keeps it tiled. Win+X holds admin tools, Aeos tools, and Settings shortcuts. Alt+Tab lists recent windows across all workspaces as live thumbnails, held and released like Windows' own. Win+Tab shows every workspace and moves windows by drag.
- Settled: the tiler bindings above. Aeos takes Win+Shift+Space, Win+Minus and Win+Plus. Focus next and previous use Mod+J and Mod+K, and the layout keys use Mod+[ and Mod+], so Win+N stays with the notification popup and Win+P with Windows' projection menu.
- Aeos will not have a scratchpad, including after the agent takes over tiling.
