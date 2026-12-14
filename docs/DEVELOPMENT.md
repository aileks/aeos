# Development

Where Aeos stands: what is built, what has been checked on Windows, and what still needs testing. The plans themselves are in this folder.

## Status

Development build. Phases 0 through 6 are finished, along with the agent and its keyboard and mouse hooks. Phases 5 and 6 still need more testing on Windows; see [Needs Testing](#needs-testing). Phases 7 through 9 lead to 1.0. Aeos targets the waku release in [`WAKU_VERSION`](../WAKU_VERSION).

## Phases

| Phase | State | Notes |
| --- | --- | --- |
| [Phase 0: Structure and Docs](phase-0.md) | ✓ Finished | |
| [Phase 1: Daily Driver](phase-1.md) | ✓ Finished | Windows notification banners stay on until Aeos's notification delivery is verified. |
| [Phase 2: Polish](phase-2.md) | ✓ Finished | Phase 3 moved the settings window into Central Command. |
| [Phase 3: Extras](phase-3.md) | ✓ Finished | Phase 6 replaced the wallpaper remembered per theme with a bundled wallpaper per theme. |
| [Phase 3.5: Shell Polish](phase-3.5.md) | ✓ Finished | |
| [Phase 4: Keys, Mouse, and Windows Panels](phase-4.md) | ✓ Finished | Hiding Windows' volume and brightness flyout is not built. |
| [Phase 5: Debloat and Privacy](phase-5.md) | ✓ Finished | |
| [Phase 6: Theme Sync, Focus Border, and Wallpapers](phase-6.md) | ✓ Finished | Square corners and themed title bars moved here from code injection. Hiding title bars still waits for injection. |
| [Phase 7: Sign-In, Hotkeys, and UI Cleanup](phase-7.md) | In progress | Cold-boot reliability, window swaps, and sign-in need installed tests. |
| [Phase 8: Aeos Workspaces and Tiler](phase-8.md) | Planned | |
| [Phase 9: Hardening](phase-9.md) | Planned | Ends with the 1.0 release. |
| [After 1.0](os-changes.md#after-10) | Planned | Code injection, shell mode, and research items. |

Each note is also in [DECISIONS.md](DECISIONS.md#phases) with its reason.

The agent's parts are in [os-changes.md](os-changes.md): [agent foundations](os-changes.md#agent-foundations), built with phase 1, the [keyboard hook](os-changes.md#keyboard-hook), built with phase 2, and the mouse hook and optional groups, built with [phase 4](phase-4.md).

## Verified

- On an isolated Windows 11 desktop, a test window left its native sizing loop when the button release was queued before resizing started and when it arrived during the drag.
- On Windows 11 x64, waku reported successful focus changes while skipping windows in a stack of three Windows Terminal windows. A direct Windows API test reached the main window and each terminal in both directions. The updated agent still needs an installed test.
- Phase 7 on Windows 11 x64, build 26300. An isolated waku 0.13.4 trial opened Keys, Windows, and the launcher without reported QML errors. The trial stopped. Offscreen Qt checks covered Ctrl+N/P/G, Ctrl+A, empty results, single results, command prefixes, and agent status messages. Rust tests covered missed releases, swap directions, local sign-in reversal rules, and the supported edition list. Both installers compiled. No sign-in changes were applied.

- Phase 6 installed as an upgrade on Windows 11 Education x64 (build 26300). Claude, an Electron app, reset its own border about 20 ms after each focus change. After the agent set the border again, Claude and Character Map kept the theme's focus color within 200 ms of gaining focus.
- Phase 6 on Windows 11 Education x64 (build 26300), before installation: from an unelevated process, the border, title bar, title text, and corner DWM attributes changed another program's window and reset. The installer build downloaded the nine theme wallpapers with matching hashes. An isolated trial started without QML errors.
- Phase 5 installed as an upgrade on Windows 11 Education x64 (build 26300), which an earlier debloat tool had already changed. The 16 recorded Phase 4 changes survived. Click to Do, the setup reminders, and lock-screen tips applied and reverted to their exact original values, including missing ones. Paint AI, web results in Search, and activity history went into `changes-machine.json` and reverted the same way. The first change for all accounts made a restore point. Group apply and revert reported each change as done or skipped, and `apply widgets-app` without `--confirm-removal` and `apply recall` on a PC without Recall were refused. With `--confirm-removal`, Remove Widgets took the Windows Web Experience Pack away for this account in about a second, and reverting registered the same version (526.28801.60.0) again. An existing policy greys out the lock-screen tips checkbox in Windows Settings here, so Windows' own toggle couldn't confirm that value.
- Phase 5 on Windows 11 Education x64 (build 26300), before installation: the agent's status read every new change. It found no Recall, Edge, OneDrive, or Copilot app, and marked those changes unavailable. The x64 and ARM64 installers compiled with a checkbox per change. An isolated trial showed the launcher's search text in full.
- In an isolated waku 0.13.4 trial, the dropdown and Home both showed humidity and wind. Home rendered all five daily forecasts with sample dates crossing New Year's Day. Qt previews covered the single-column and two-column card widths.
- On Windows 11 x64, the updated installer preserved settings byte for byte and set three agent retries one minute apart. The installed `aeosctl keys restart` replaced the hooks without changing the agent process. Rust tests cover nested input, held Win and missed releases, hook installation failures, recovery, and a stalled child process.
- An isolated waku 0.13.4 trial opened and closed the weather popup with sample conditions, opened Weather settings, and kept the Home card. The power-user menu showed live agent status. Simulated missed checks produced one alert and a successful check produced one recovery notice. The alert destination opened Settings > Keys.
- Phase 4 installed on Windows 11 x64 as an upgrade, with all four groups picked in the installer. `aeosctl revert-all` and the recovery hotkey worked. The tiler bindings, Caps Lock, the Copilot key, Mod+drag, Win+A, Win+N, Win+X, Win+Tab, Alt+Tab with Shift+Tab and Esc, the full right-click menu, focus follows the mouse, and the pointer and Sticky Keys and Filter Keys changes worked. Over an admin window, focus keys worked; see Known Issues.
- Phase 4 on Windows 11 x64 (build 26300) with waku 0.13.4, in isolated trials. `wakuc` opened the power-user menu and Settings > Windows. The Alt+Tab switcher opened with live thumbnails, icons, and titles of 4 windows, stepped, and closed on cancel. The Win+Tab overview opened with live thumbnails, took keyboard focus, accepted arrow keys, and closed on Esc. Dragging a window from another workspace moved it without Windows' workspace slide. The agent read every new setting through its pipe. `aeosctl` rejected a change name together with `--group`, and unknown groups.
- The new bar defaults in an isolated trial on Windows 11 x64: media right of the workspaces and cut at 180 px, the window title in the center, and no running apps. The weather widget stayed hidden without a location, showed the temperature with one, and `toggle home` opened Central Command on Home.
- Phase 3.5 on Windows 11 x64 with waku 0.13.4. An isolated trial scrolled through 20 sample notifications, showed the empty state, and opened the popup with the bell hidden. The agent's `wakuc` command toggled the popup. Qt clicks on sample messages separated dismiss from open.
- Popup and page transitions ran with motion on and opened immediately with it off. Changing formats during a task edit preserved February 29, 2028, at 14:30. Format and motion preferences survived a reload. Qt tests cover US, UK, Canadian French, Taiwanese Chinese, and Egyptian Arabic formats.
- Phase 3 on Windows 11 x64 with waku 0.13.4. Isolated trials opened Central Command, rendered wide and narrow layouts, saved tasks and notes, and recovered an expired timer into a long break with a toast after restart. Corrupt files blocked writes.
- The due-date picker selected February 29, 2028, displayed it as 29/02/2028, reopened on the correct month, and cleared it. A sample city search and forecast worked. The gallery listed local images with lock-screen sync off. The agent refused the current background in a read-only recovery check.
- On x64, the Phase 2 agent reported its active bindings, recovery chord, and recorded changes. `aeosctl revert-all --help` and the recovery chord unit test passed. `wakuc` opened and closed Settings and the launcher.
- The bar and overlays have run on Windows 11 x64.
- The installers have compiled for x64 and ARM64.
- An upgrade from the first version has run on x64. It kept the settings and Windows changes, removed `keys.conf` and `wakukeys`, and started the agent's keyboard hook.

## Known Issues

- Shortcuts can work intermittently after a cold boot. Restarting the agent did not resolve the reported issue. A reinstall helped. Phase 7 clears stale shortcuts after missed releases, but the cause on this PC is unconfirmed.

- Only windows that Aeos floats, through Mod+drag and Mod+Shift+Space, stay above tiled windows. Windows that waku floats on its own, through float rules or a title-bar drag, can still end up behind tiled windows. Phase 8 covers them.
- In admin windows, focus keys work, but keys that change the window itself (close, move, float, and resize) don't. waku runs without admin rights, and Windows stops it from moving or closing an elevated window. Phase 8 moves this to the agent.
- Hiding Windows' volume and brightness flyout is not built. No flyout window was found on build 26300.
- The previous agent exited twice with `0xC0000409` during shortcut use. The new hooks pass nested input through to avoid a panic. No crash trace confirmed the cause.

## Needs Testing

- [Phase 7 installed checks](phase-7.md#done-when), including three cold boots, swaps between main and stack, and sign-in recovery on a disposable local account. Check [hotkey diagnostics](KEYS.md#troubleshooting) during a failing session. Home has no verified skip method.

- Phase 6 with the installed agent: each Theme Sync change on and off, apps that reset their own border after 600 ms or on resize, switching between a dark and a light theme, Start and Settings picking up the accent, the focus border over an admin window, the wallpaper on every virtual desktop, the lock screen and its revert, a setting changed in Windows being left alone, uninstall's keep choices, and reboot persistence. Spotlight restore on a PC that uses Spotlight, desktops that already show different images, and ARM64.
- Phase 5 with the installed agent on a clean install: apply and revert each change, removals, the removal confirmation in Settings and the installer, uninstall's keep choices, revert-all, and reboot persistence. Each per-user ads and privacy value against Windows' own toggle. Whether the policies work on Home and Pro. Recall on a PC that has it, Edge's managed notice, Win+W with Widgets off, Copilot removed and registered again, the Store page when Windows no longer holds a removed app, OneDrive's startup entry and uninstall, and the readable tiling layout names on the bar.
- Repeated physical Win+2 and Win+1 presses with Win held across desktop switches, automatic restart after a real crash, and recovery staying active after a process restart until the next sign-in.
- Live revert-all, the Phase 3.5 upgrade, manual wallpaper apply, recovery, and uninstall on a restorable desktop.
- Mod+Shift+N with the installed agent, multiple bars, and opening, dismissing, and clearing real Windows notifications.
- Real keyboard and clipboard use, timer audio, sleep and resume, multiple monitors, and display scaling.
- A new installation, including the font page.
- A lone Win tap and Ctrl+Esc.
- The crash guard.
- The popups on the installed shell: quick settings, the clock popup, the tray chevron, the OSD, and the launcher's actions and run commands.
- An installation on ARM64.
- Phase 4 with the installed agent: each optional change turned off again, the groups in Settings, and the uninstall questions.
- With Alt or Ctrl+Alt as the modifier, Win+A, Win+N, Win+X, and Win+Tab stay with Windows.
- Try short and long Mod+right-drags on tiled and floating windows. Resizing should stop on release without another click. Check that tiled windows stay tiled and watch for the pointer jumping to the corner.
- Windows floated with Mod+drag or Mod+Shift+Space staying above tiled windows that take the focus.
- Alt+Tab to a window on another workspace.
- Full-day use.
