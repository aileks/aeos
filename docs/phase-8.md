# Phase 8: Aeos Workspaces and Tiler

Status: built. [Phase 9](phase-9.md) takes over the outstanding [Windows checks](DEVELOPMENT.md#needs-testing), starting with recovery.

## Goal

The agent manages workspaces and tiling independently of Windows virtual desktops and waku's tiler. Settings lets you edit tiling rules, customize shortcuts, and search Keys and Windows by category.

## Scope

This scope describes the intended behavior. The [known issues](KNOWN_ISSUES.md) list covers gaps in recovery, shortcut handling, rule validation, and the overview.

### Workspaces and Tiling

- Run waku with `--no-tiling`. Remove the code in `shell.qml` that configures and enables `S.Tiling`. The agent alone places windows.
- Each monitor has workspaces 1 to 9. Mod+1-9 switches the focused window's monitor. If no window has focus, use the monitor under the pointer. Hide empty workspaces on the bar except the active one.
- Start on workspace 1 on every monitor at each new sign-in. Restarting the agent during the same sign-in keeps the active workspaces. Both keep saved layouts.
- Mod+Shift+1-9 sends the focused window to that workspace on the same monitor. Stay on the source workspace. When a new window opens on a workspace assigned by a rule, follow it there.
- Each workspace keeps its own layout. Choose from main and stack, BSP, monocle, and columns. Monocle gives the focused tile the work area and leaves the bar visible.
- Mod+F toggles fullscreen for the focused window. Cover the bar on that monitor. Keep the workspace layout unchanged. On exit restore the window's tiled slot or floating bounds.
- Mod+J/K cycles tiled windows. Mod+Shift+J/K swaps adjacent slots in the same order. Both wrap. Focus stays on the moved window. Keep the main window first, then the stack from top to bottom. Use left to right for columns, tree order for BSP, and the tile list for monocle. Keep Mod+arrows directional and leave Win+L with Windows.
- **Managed floating windows stay above ordinary tiled windows on their workspace.** This covers float rules, shortcuts, and dragging. The [window manager](os-changes.md#window-manager) checks window order even when focus stays on the same window.
- **Admin windows are tiled too.** The agent runs elevated, so it can move, resize, and close elevated windows, which waku can't.
- Both bar widgets read the agent. Workspace clicks and scrolling act on that bar's monitor. The layout widget shows and cycles the active workspace's layout on the same monitor.
- Replace `S.VirtualDesktops` in the optional Alt+Tab switcher and Win+Tab overview. Alt+Tab keeps recent windows across workspaces in focus order. Selecting one activates its workspace and focuses it. Win+Tab keeps keyboard selection and drag to move. Show empty destinations in the overview.
- Leave existing Windows virtual desktops and wallpaper recovery alone. Aeos never creates, switches, or deletes Windows desktops to manage its workspaces.
- If a monitor disconnects, move its windows to the same workspace numbers on a remaining monitor. Leave them there when it reconnects. Check the display list and work areas again after sleep or unlock.

### Custom Hotkeys

- Settings > Keys offers one editable shortcut per action. Add, change, clear, or reset it. The optional Windows panel shortcuts in [KEYS.md](KEYS.md) stay separate in Settings > Windows.
- Only defaults follow Mod. A recorded Win+E stays Win+E after changing Mod to Alt. Resetting an action restores its default with the current modifier.
- A binding runs a built-in action (focus, workspaces, the launcher, and so on), launches an app, or runs a command line.
- Record the combination without firing its action. Reject duplicates, Win+Ctrl+Alt+Backspace, Win+L, and Ctrl+Alt+Del. Recovery stays active during recording.
- Before replacing a Windows shortcut, name the action it will replace and ask for confirmation. For example, "Win+E opens File Explorer. Replace this shortcut?" Cancel keeps the old binding.

### Settings Redesign

- **Settings > Tiling** has its own page for the default layout, gap, main area ratio, and rules. Add, edit, or remove float, ignore, and workspace rules by process, window class, or title. Preserve the existing Central Command float rule.
- **Keys and Windows** each offer categories and search. Selecting a category shows its controls. Search across the whole page and show the category with each match. Clearing the search returns to the selected category.
- **Settings > Keys** groups actions under Windows, Workspaces, Aeos Panels, and Apps and Commands. Search by action or shortcut. Show the default beside an edited shortcut. Keep agent status, Restart hotkeys, the modifier, and recovery visible.
- **Settings > Windows** uses the existing groups as categories. Label the ungrouped installation changes Required. Search by setting or group name. Preserve group controls, removal confirmations, and the separate sign-in prompt.

### Launcher Additions

- The launcher lists Steam games from the `.url` shortcuts Steam puts in the Start Menu, and opens them through their `steam://rungameid/` link. waku's app list reads only `.lnk` shortcuts.
- The launcher lists Start Menu apps waku hides because "uninstall" is in the middle of their name, such as BCUninstaller. Names that start with "Uninstall" stay hidden. These apps show a generic icon.
- The main and stack layout is labeled Default. Its setting value stays `mainStack`.

## APIs Used

- `SetWinEventHook` reports window events. `SetWindowPos` with `SWP_ASYNCWINDOWPOS` places windows one at a time. `DeferWindowPos` was planned but not used: it moves a batch all or nothing and waits for each window's thread, so one hung or refusing app would block every move. See [Windows Changes](os-changes.md#window-manager).
- Handle display changes, sleep and resume, and session lock and unlock through `WM_DISPLAYCHANGE`, `WM_DEVICECHANGE`, `WM_POWERBROADCAST`, and session notifications.
- Cloaking goes through the undocumented `IApplicationViewCollection` COM interface. Cloaking and restoring a test window was verified on build 26300.10253 from an unelevated process, and the installed elevated agent cloaked workspace windows on the same build. The build and the failure behavior are in [Windows Changes](os-changes.md#window-manager).
- Prior art: GlazeWM's [window_listener.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/window_listener.rs), [com.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/com.rs) and [platform_sync.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm/src/commands/general/platform_sync.rs); komorebi's [winevent_listener.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/winevent_listener.rs), [com](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/com), [cloaked.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/cloaked.rs) and [monitor_reconciliator](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/monitor_reconciliator) (read only).

## Design Notes

### Recovery

- Record each window before hiding it. Skip windows already cloaked by another owner. Check that a saved handle still belongs to the same window before restoring it. Keep failed restores in the journal for retry.
- Startup attempts to show every journaled window before resuming saved workspaces. Windows on inactive workspaces can be hidden again. A recovered window's saved assignment must match its process ID, process start time, and class.
- Normal exit, uninstall, `aeosctl revert-all`, and the recovery hotkey request window recovery. The hotkey stops tiling and workspace switching for this sign-in. `aeosctl windows restore` gathers windows and pauses switching until the agent restarts. See [window management](os-changes.md#window-manager) for failure cases.

### State and Settings

- Keep the layout calculations and workspace operations in `aeos-agent-core`. The Windows agent tracks live windows and applies the results. The shell reads a snapshot through `aeosctl` at startup and after a `wakuc call aeos` notification.
- Keep `tiling.layout`, `gap`, `ratio`, and `rules` in place. Use the shipped defaults for missing settings (main and stack, 8 px, and 0.5). Normal and silent upgrades preserve overrides. [Clean installation](phase-9.md#installer-upgrades) resets the default layout, rules, and custom shortcuts. Keep per-workspace layout choices separate from the default.
- Accept the old values `mainStackTop`, `centerMain`, `rows`, and `grid`. Use main and stack and show a notice naming the saved layout. Keep the saved value until the user edits the default layout, even when saving other tiling settings.
- Store only overrides in `keys.bindings`, keyed by built-in action or shell action ID. Each value is one literal combination or `null` to disable a default. Reset removes the entry. Missing entries inherit the agent's defaults. Keep each workspace number and direction independently editable.
- Recheck conflicts when editing a binding, changing Mod, or enabling a panel shortcut. Resolve defaults first. Refuse conflicting edits and name both actions. Never silently replace another Aeos binding.
- The agent accepts only known built-in actions and valid shell action IDs. Reject invalid overrides as a whole, use the defaults, and show the error in Settings. Keep app targets and command lines in `shellActions`, keyed by ID and read only by the shell.
- For a shell action the agent sends `wakuc call aeos runBinding <id>`. The shell looks up the ID and launches through waku or uses `S.Shell.command` as the launcher's `>` prefix does. A missing ID runs nothing.

## Done When

- Verify recovery first. Kill the agent mid-switch and restart it. Check the hotkey, revert-all, and uninstall. Every window Aeos hid returns. Unrelated windows and reused handles stay untouched.
- On two monitors, compare the bar, Alt+Tab, and Win+Tab after switching, moving, dragging, restarting Aeos, unplugging a display, waking, and unlocking. Check that window assignments and layouts survive a normal restart.
- Test every layout with normal and elevated windows. Check focus and swap order at both ends, resizing, closing, and floats created by rules, keys, and dragging. Toggle fullscreen from a tile, a float, and monocle. Check the bar and restored bounds.
- Upgrade each retired layout. Save a gap change and check that the old layout value survives. Edit each kind of rule, restart, and verify placement. Sending a window keeps the source workspace active. Opening an assigned app follows it.
- Find controls by category and search on both pages. Clear the search and check that the previous category returns. Check group actions and confirmations from search results.
- Add, change, clear, and reset shortcuts. Switch through all three modifiers. Only defaults should follow Mod. Test optional panel conflicts, protected keys, warning cancellation, and invalid settings. Verify that app and command bindings run without elevation.
- Update [KEYS.md](KEYS.md) and the README disclaimer when the behavior ships. Build both installers and pass `tools/dev.sh check`.

## Decisions at Phase Start

- Keep one phase. Verify cloaking and recovery first, then build the tiler, connect the shell, and add custom hotkeys and Settings.
- Keep four layouts and preserve old settings on upgrade. Fullscreen works independently of the layout. A scratchpad is out of scope permanently.
- Give Tiling its own page. Add categories and search to Keys and Windows.
- Keep one literal custom shortcut per action. Allow Windows shortcut overrides after a warning naming the Windows action. Protect recovery, Win+L, and Ctrl+Alt+Del.
