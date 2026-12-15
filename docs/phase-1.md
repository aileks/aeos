# Phase 1: Daily Driver

Status: finished. Windows notification banners stay on until Aeos's notification delivery is verified. See [development](DEVELOPMENT.md) for Windows checks.

## Goal

aeos replaces the Windows taskbar for everyday use. It is installed by its own installer, starts at sign-in, hides the Windows taskbar, reserves its bar space and drives waku's tiler from the keyboard.

## Scope

### Foundations

Build these first; every widget below uses them.

- **`Aeos.Ui`**: shared building blocks.
  - A bar segment: optional icon glyph (Segoe Fluent Icons), text, hover and pressed states, and a tooltip through waku's `Tooltip`.
  - A popup wrapper over `waku.PopupWindow`. `theme.qml` already styles its surface.
  - The "Not implemented yet" placeholder. A planned widget id renders it until the widget exists. A click shows the notice.
- **`Aeos.Settings`**: the settings model.
  - Defaults: a JSON file committed in the repo.
  - Overrides live in `%LOCALAPPDATA%\aeos\settings.json`. Read and write sparse JSON with `S.FileView` so absent keys stay absent. Objects merge and arrays replace defaults. Invalid overrides leave the last valid settings active. Reset removes the file.
  - Merging defaults and overrides is a pure `.js` function with unit tests. Reset deletes the overrides file.
  - The installer writes the keys modifier here.
- **A bar built from settings.** Each bar section is a list of widget ids in settings. A small registry maps ids to Components. Ids turned off are skipped; planned ids show the placeholder. Phase 0's direct placement in `shell.qml` moves into the defaults JSON.
- **The aeos agent** ([agent foundations](os-changes.md#agent-foundations)): the elevated Rust helper (`aeos-agent`, with `aeosctl` as its client) that applies and reverts every Windows change, with an `IpcHandler { target: "aeos" }` in `shell.qml` for its calls into the shell.

### Bar

Layout from [DECISIONS.md](DECISIONS.md#bar). waku's built-in widgets are the reference for each data source; aeos writes its own widgets and does not import `waku.widgets`.

| Widget | Data source | waku reference |
| --- | --- | --- |
| Launcher button | opens the launcher overlay | |
| Workspaces | `S.Workspaces` (phase 0) | [Workspaces.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/workspaces/qml/Workspaces.qml) |
| Running apps | `S.TaskbarModel`, after `S.TaskbarService.attach`; grouped, `monitorExclusive`, current desktop only | [Taskbar.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/taskbar/qml/Taskbar.qml) |
| Tray | `S.Systray` (`icons`, `click`, `doubleClick`); works only while the Windows taskbar is hidden | [Tray.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tray/qml/Tray.qml), [building: Tray](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/building.md#tray) |
| Volume + popup | `S.AudioOutput.defaultDevice` (`volume`, `muted`), wheel to change | [Volume.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/audio/qml/Volume.qml) |
| Network + popup | `S.Network.kind` picks the Ethernet, Wi-Fi strength or disconnected icon. The popup shows status and IP address. Its Wi-Fi list (toggle, scan, saved and discovered networks, connect, disconnect, forget) starts closed on Ethernet and scans only when opened | [Wifi.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/network/qml/Wifi.qml), [QML reference: Network](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/QML-reference.md#modules) |
| Bluetooth + popup | `S.Bluetooth`: radio, devices, connect, pair, forget | [Bluetooth.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/bluetooth/qml/Bluetooth.qml) |
| Battery | `S.Battery`, hidden when `available` is false | [Battery.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/system_stats/qml/Battery.qml) |
| Clock | phase 0's `BarClock` | |
| Notification bell | `S.Notifications.unread`, opens the notification center | [Notifications.qml](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/notifications/qml/Notifications.qml) |
| Power button | opens the power menu | |

Notes:

- Windows may ask for location permission before it allows Wi-Fi scans ([QML reference](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/QML-reference.md#modules)). Connection failures arrive as `wifiConnectionFailed(ssid, reason)`.
- Clickable items keep a few pixels of slack if a bar window ever gets a `mask` ([shells.md: masks](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#input-regions-mask)).

### Overlays

The launcher and power menu are named `PanelWindow` overlays with `layer: WlrLayer.Overlay`, `keyboardFocus: WlrKeyboardFocus.OnDemand`, `dismissOnEscape`, `dismissOnBlur`, and `visible: false`. Toggle them with `wakuc surface toggle <name>`. See waku's [launcher example](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/examples/launcher/shell.qml) and [window properties](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md#input-masks).

- **Launcher**: installed apps only. `S.AppsService.search` and `launch`, ranked by waku's frecency.
- **Power menu**: lock, sleep, hibernate, sign out, restart, shut down through `S.ControlCenter.requestAction(id)`. Lock, sleep and hibernate run at once. Sign out, restart and shut down run only after a second call with the same id; the first call sets `pendingAction`, and `cancelAction()` clears it ([control_center_service.h](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/control_center/qml/control_center_service.h)).
- **Notification center** uses `S.Notifications.items`, `dismiss`, `activate`, and `clear`. [Phase 3.5](phase-3.5.md#notifications) moves it to a scrollable bar popup. Use `wakuc call aeos toggle notifications`.
- **Toasts**: aeos draws a toast for each new notification, but only while Windows banners are off and Do Not Disturb is off. The agent reports the banner state and the Windows display duration.

### Windows and Keys

- **Tiler**: `shell.qml` sets `S.Tiling.layout`, `gap`, `ratio` and `rules` (each `{ process | class | title, action: "float" | "ignore" }`) ([tiling design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/design.md), [wakuc: window tiling](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#window-tiling)).
- **`keys.conf`**: aeos generates it from settings, with the i3/Sway-style defaults (Super is the Win key; table in [KEYS.md](KEYS.md)). Replaced by the agent's [keyboard hook](os-changes.md#keyboard-hook) in phase 2, which retired `keys.conf` and `wakukeys`. It covers `wakuc tile ...`, `wakuc desktop goto|move N`, `waku:reload`, and `waku:surface toggle` for each overlay. Keys Windows won't give up stay unbound until the agent's keyboard hook takes over all bindings in phase 2. `wakukeys` watches the file and reloads it. Syntax: [wakukeys](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakukeys.md), [keymap design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/keymap/design.md#syntax), [sample keys.conf](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/examples/config/keys.conf).
- Add the generated `keys.conf` to `.gitignore` so a development clone doesn't commit it.
- Keep waku's default auto-hide on maximize and leave the exclusion list empty.

### Installer

An Inno Setup `.exe` ([Inno Setup help](https://jrsoftware.org/ishelp/)), running as admin because it installs the elevated agent. Scope and reasons are in [DECISIONS.md](DECISIONS.md#installer). Steps:

1. Install the bundled waku MSIX for `WAKU_VERSION` (`Add-AppxPackage`). Stop if a different version is already installed ([Installation](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/Installation.md)).
2. Install Iosevka NF for the current user if missing.
3. Copy the shell to `%LOCALAPPDATA%\Programs\aeos`.
4. Install the agent to `%ProgramFiles%\aeos` and register its sign-in task ([Windows changes: the agent](os-changes.md#the-agent)). Installs and upgrades both set three retries a minute apart if it crashes. Normal upgrades leave settings untouched unless they contain the obsolete `keys.unavailable` field. [Phase 9](phase-9.md#installer-upgrades) adds an optional clean installation.
5. Ask for the keys modifier (default Win) and write it to the settings overrides.
6. Run `wakuc --config-home <install dir> startup enable` ([wakuc: startup](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#startup)).
7. Have the agent apply these Windows changes and record the old values:
   - leave notification banners on until listener delivery is verified;
   - Snap Layouts and Snap Assist off (waku's tiler does not suppress Snap; a mouse snap floats the window, see [wakuc: window tiling](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#window-tiling));
   - window animations off;
   - free the Win-key combinations the bindings use.
8. Offer the optional [Windows changes](os-changes.md#changes-by-phase) from phases 4 through 7 as unchecked groups. Automatic sign-in requires a separate step in Settings.

Uninstall runs `wakuc startup disable`, asks per group which Windows changes to keep, has the agent revert the rest, and removes the agent and its task. It always reverses automatic sign-in set up by Aeos. It keeps `%LOCALAPPDATA%\aeos` unless you ask to remove it.

Exactly how each Windows setting is applied (registry value, system call, Explorer restart) is checked on a real Windows machine before the installer ships.

### Tests

Unit tests for the pure logic in this phase: settings merge, the widget id registry, `keys.conf` generation. They run locally. The agent gets `cargo test` unit tests for `aeos-agent-core` (change catalog, journal).

## Risks

- **Notification banners off vs the listener.** waku reads notifications through Windows' notification listener ([architecture: threads](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md#threading)). Check that the chosen way of hiding banners (per-app banner setting, or Do Not Disturb) still delivers notifications to it. If not, keep Windows banners until a way is found.
- **Win-key combinations.** Some Win shortcuts are owned by Windows, and freeing them may need an Explorer restart. Win+L cannot be freed without turning off locking. `wakukeys status | Out-String` shows conflicts.

## Done When

- A full day of use with the Windows taskbar hidden.
- The installer installs, and the uninstaller removes everything and restores the Windows settings you chose not to keep.
- The agent applies, reports and reverts every phase 1 Windows change.
- `tools/lint.sh` and the unit tests pass.
- `wakukeys status | Out-String` shows no conflicts.

## Decisions at Phase Start

- Keep the documented bindings. Modifier+Shift+N opens notifications, Modifier+Shift+E opens power and Modifier+Shift+R reloads. Leave Win+L to Windows. Put unavailable combinations in `keys.unavailable`, for example `["win + d"]`. In a clone, call `wakuc --config-home $PWD.Path call aeos generateKeys` to generate keys explicitly.
- Use waku's mainStack layout, an 8 px gap, and a 0.5 ratio. Phase 3 adds a default float rule for Central Command.
- Use the Windows notification duration. Show toasts under the top right of the primary bar only after verifying banner suppression.
- Run `tools/test.py` with PySide6 and `tools/lint.sh` with Git Bash.
