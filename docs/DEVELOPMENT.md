# Development

Where Aeos stands: what is built, what has been checked on Windows, and what still needs testing. The plans themselves are in this folder.

## Status

Phase 9 is in progress. Both DEV installers build locally. The [Windows lint fix](#phase-9-local-checks) still needs a hosted run. Start installed [Windows checks](#needs-testing) with recovery. The [versioned 1.0 beta](#releases) follows this phase.

Aeos targets the waku release in [`WAKU_VERSION`](../WAKU_VERSION). Earlier phase docs describe the work at the time. Use [Keys](KEYS.md), [Windows changes](os-changes.md), and the [upgrade instructions](../README.md#upgrades) for current behavior.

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
| [Phase 7: Sign-In, Hotkeys, and UI Cleanup](phase-7.md) | ✓ Finished | Automatic sign-in is available only in Settings for local accounts with passwords. |
| [Phase 8: Aeos Workspaces and Tiler](phase-8.md) | Built | Installed, most Windows checks outstanding. Windows are placed with `SetWindowPos` alone, without `DeferWindowPos`. The launcher also lists Steam games and Start Menu apps waku hides. |
| [Phase 9: Hardening](phase-9.md) | In progress | Recovery, bug review, upgrades, buttons, motion, notification research, and build-only CI. |
| [After 1.0](os-changes.md#after-10) | Planned | Code injection, shell mode, and research items. |

Each note is also in [DECISIONS.md](DECISIONS.md#phases) with its reason.

The agent's parts are in [os-changes.md](os-changes.md): [agent foundations](os-changes.md#agent-foundations), built with phase 1, the [keyboard hook](os-changes.md#keyboard-hook), built with phase 2, and the mouse hook and optional groups, built with [phase 4](phase-4.md), and the [window manager](os-changes.md#window-manager), built with [phase 8](phase-8.md).

## Releases

After phase 9, build both x64 and ARM64 releases in GitHub Actions.

1. Use the versioned 1.0 beta as the only desktop for a full week, without Explorer's taskbar.
2. Fix the bugs found in that week. Use the release candidate for a second full week.
3. Release 1.0 once every bug found during both weeks is fixed.

After 1.0, use type prefixes for commits and replace the phase docs with one planned-features doc.

## Verified

### Phase 9 Local Checks

- Windows 11 Education x64, build 26300.10253. `tools/dev.sh check` passed with 46 Qt tests and 75 Rust tests. The interactive cloak test stayed skipped. Both x64 and ARM64 DEV installers compiled locally. The workflow passed actionlint.
- After the floating window fix, `tools/dev.sh check` passed with 46 Qt tests and 77 Rust tests. On an isolated Windows 11 x64 desktop, build 26300.10253, raising an already-focused tile produced no reorder event. Asynchronous window moves restored the order of two floats and preserved focus and always-on-top status in the Win32 test. The installed agent still needs testing.
- Offscreen Qt checks with the bundled Iosevka NF font covered Windows rows at 420, 484, and 664 px. The right-click menu, web search, and Widgets labels fit on one line at 484 px. A simulated app service verified Run as admin by click and Ctrl+Shift+Enter, regular Enter, additional Start Menu shortcuts, and unsupported results. No app was elevated.
- GitHub Actions run `49439399242` stopped before packaging on `9dec9b7`. With `core.autocrlf=true`, Qt 6.12.1 wrote an extra carriage return on every line of all 83 QML and JavaScript files sent to stdout. The [lint fix](phase-0.md#lint) passed `tools/dev.sh check` with both LF and CRLF checkouts. An intentional whitespace error still failed lint.
- An isolated Inno Setup wizard read the installed agent's status and saved preferences. It preselected all 28 active options, including both sync switches. It left 13 matching Windows settings without Aeos records unchecked. Advancing without edits requested no Windows changes or removals. A separate test edited choices across groups and checked the apply, restore, and removal lists. Neither test changed Windows.
- Windows PowerShell tests with temporary settings verified a new install, a byte-for-byte normal upgrade, the legacy migration, a clean reset with and without sync, and continued restoration after a simulated package failure.
- Offscreen Qt checks at 100% and 150% scaling with Dustveil and Catppuccin Latte covered button outlines, flat rows, selection, disabled opacity, keyboard focus, Space and Return, repeated reveals, hiding mid-animation, and turning motion off. These checks used the shared controls with a substitute for the waku tooltip.
- In an offscreen list, inserting four rows 45 ms apart and moving the first interrupted their fades. After the motion change all four rows reached full opacity and their expected positions.
- A simulated notification list covered startup, a burst of messages, repeated updates, removal, clearing, Do Not Disturb, and loss and return of access. The queue kept arrival order and did not replay old messages. This tested the shell handler only.

### Earlier Checks

- Phase 8 on Windows 11 Education x64, build 26300.10253, before installation and without admin rights: an ignored Rust test created a window, cloaked it through `IApplicationViewCollection`, saw it cloaked, and showed it again (`cargo test -p aeos-agent --lib -- --ignored cloak`). `tools/dev.sh check` passed with 44 Qt tests and 75 Rust tests. An isolated waku 0.13.4 trial with `--no-tiling` loaded without QML errors, and `wakuc` opened Settings > Keys, Tiling, and Windows, Central Command, the Win+Tab overview, and the Alt+Tab switcher with no errors in the log.
- Phase 8 installed on Windows 11 Education x64, build 26300.10253. The installed agent managed real windows across workspaces 1 to 4 on one monitor. With workspace 4 shown, every window on workspaces 1 to 3 reported `DWMWA_CLOAKED` as cloaked by the shell, so cloaking works from the elevated agent. Removing four Windows virtual desktops with Win+Ctrl+F4 left the agent active and its workspaces intact. An isolated trial listed both Steam games and BCUninstaller in the launcher and kept "Uninstall" shortcuts hidden. The recovery checks and the rest of the [phase 8 checks](#needs-testing) are still outstanding.
- The maintainer confirmed the [Phase 7 installed checks](phase-7.md#done-when) on December 14, 2026. These covered sign-in and recovery, cold-boot hotkeys, launcher navigation, agent status, window focus, swaps, and resizing. The cause of the earlier intermittent shortcuts remains unconfirmed.
- On Windows 11 x64, build 26300, a direct focus test reached the main window and all three Windows Terminal windows in both directions. An isolated resize test covered all four corners with the button released before or during the sizing loop.
- The Phase 7 build passed 30 Qt tests and 45 Rust tests. Both x64 and ARM64 installers compiled. An isolated waku 0.13.4 trial opened Keys, Windows, and the launcher without reported QML errors.
- Offscreen Qt checks covered Ctrl+N/P/G, Ctrl+A, empty results, single results, command prefixes, and agent status messages. Rust tests covered missed releases, focus order, swap directions, local sign-in reversal rules, and the supported edition list.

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

### Phase 9 Review

These findings come from code review, isolated tests, and installed checks. Keep fixes for a separate pass.

| Area and check | Expected | Finding |
| --- | --- | --- |
| Upgrade. Run the x64 installer over an existing installation with Keep my settings. | Setup waits for per-user setup to finish and reports its result. | Windows 11 Education x64, build 26300.10253, December 15, 2026. Setup reported failure. WMI logged a failed query for `Aeos user setup`. PowerShell logged `Get-ScheduledTask` error `0x80070002` before the per-user script exited. After setup closed, both copies of the shell and the agent binaries matched the build. The shell, shortcuts, and window manager responded. The settings file timestamp was unchanged and the uninstaller remained registered. The cause of the failed query is unconfirmed. |
| Recovery. Kill the agent with windows hidden on a saved workspace, then restart it. | Show every journaled window before managing any. | Code review. Startup skips showing handles retained in saved workspace state. A hidden window can stay hidden throughout startup. |
| Recovery. In an isolated fixture, use a valid hidden-window journal and an unreadable Windows changes journal. | Window recovery still runs and reports the other failure. | Code review. Both forms of revert-all load the changes journal before reaching window recovery. A read error stops both. |
| Identity. Simulate a handle reused by a different window class in the same process. | Reject the saved assignment. | Code review. The hidden-window journal checks the class, but saved workspace assignments compare only the process ID and start time. |
| Keys. Add an action named Terminal, Settings, or Workspace 1. | Give the action a distinct ID. | Qt accepted IDs reserved by built-ins. The agent rejects the collision and falls back to defaults. |
| Keys. Clear Close, assign Win+Q to another action, then reset Close. | Refuse the conflict before saving. | Code review. Reset drops the override without checking the restored default. The agent then refuses the duplicate binding. |
| Keys. Record Win+Q for Close with Win as Mod, then switch to Alt. | A recorded shortcut stays literal. | Qt returned an empty override. The action follows Mod as if reset. The existing Qt test expects this behavior. |
| Overview. Focus a window on the second display, then open Win+Tab. | Show the newly focused monitor. | Isolated Qt test. The monitor change handler saw monitor 1 while processing a reply for monitor 2. The current handle updates after the list. |
| Tiling. Enter `^(?!Settings).+` as a title rule. | Reject unsupported syntax before saving. | Qt accepted the lookahead. The agent's Rust regex library rejects it, causing the agent to use default tiling settings. |
| Tiling. Bring an ordinary tile forward on a workspace with a floating window. | The float stays above the tile without taking focus. | A floating window was reported to get buried behind tiles. Running apps brought it back. The agent now checks window order even when focus stays on the same window. Installed verification is pending. |
| Keys. Open an edited shortcut at minimum and default window widths. | All actions fit in view. | Layout review. The buttons start 612 px into a viewport of 484 or 664 px. Clear and Reset can be clipped. |

### Earlier Reports

- Phase 7 reported that shortcuts could fail to change elevated windows. Phase 8 moved window management to the elevated agent. The remaining installed checks include elevated windows.
- Hiding Windows' volume and brightness flyout is not built. No flyout window was found on build 26300.
- The previous agent exited twice with `0xC0000409` during shortcut use. The new hooks pass nested input through to avoid a panic. No crash trace confirmed the cause.
- On December 14, 2026, the installed shell exited after Win+D, while the agent kept running. Windows recorded no crash, and four more Win+D presses didn't repeat it. The installed shell now writes `%LOCALAPPDATA%\aeos\waku.log` to catch the next one.
- Phase 9 review found no Application Error event 1000 for waku or the agent in the last seven days on the x64 test PC. The installed log contained no fatal error, unhandled exception, or access violation markers. The cause remains unknown.

## Needs Testing

### Installed Windows Checks

Coordinate disruptive tests on a restorable desktop. Record the build and architecture for each result. Start on x64. Record ARM64 tests as pending until hardware is available. Both architectures remain release targets.

- Complete the remaining phase 8 checks on the installed agent.
  - Recovery first: `aeosctl revert-all`, `revert-all --offline` with the agent stopped, the recovery hotkey, and uninstall each show every hidden window. Kill the agent during a switch, then check that its restart shows the hidden windows and leaves unrelated windows and reused handles alone.
  - In Safe Mode, run `aeosctl revert-all --offline` from an elevated terminal as the installing account. Check the restored values and remaining journal entries after a normal boot.
  - Every layout with normal and elevated windows: focus and swap order at both ends, resizing, closing, Mod+F from a tile, a float, and monocle, and floats from rules, keys, and title-bar and Mod drags.
  - With overlapping floats, click an already-focused tile with Focus follows the mouse on and off. Repeat after opening or restoring a window and switching workspaces. Check that floats stay above ordinary tiles, keep their order, and leave focus on the tile.
  - Two monitors with different scaling: switching, sending, dragging between monitors, unplugging and reconnecting a display, sleep and resume, and lock and unlock. The bar, Alt+Tab, and Win+Tab agree after each.
  - Assignments and layouts after an agent restart and a reboot. An app with a workspace rule opening on that workspace.
  - An upgrade from phase 7 with each retired layout and with existing rules. Custom shortcuts: record, clear, reset, each modifier, a Windows shortcut override, a protected shortcut, an optional panel conflict, invalid settings in the file, and app and command shortcuts running unelevated.
- Test a new install, the font page, upgrade, uninstall, and reboot on each available architecture.
- Upgrade after editing preferences in the shell. Verify Keep my settings and silent upgrades skip the options, including when the old agent is unavailable. Compare the settings file and Windows changes before and after.
- Try Clean installation with empty, partial, and full groups. Check the notice, modifier, font, both sync settings, Back, Cancel, and an unavailable agent. Verify unchecked options restore only recorded changes, unchanged removals stay untouched, and new removals ask first. Verify preferences reset and tasks, notes, and timer data survive.
- Check standalone buttons, bar widgets, and list rows in the installed shell. Try keyboard and mouse, light and dark themes, minimum window sizes, mixed scaling, quick page changes, list edits, and consecutive toasts with motion on and off.
- Run the [notification checks](phase-9.md#notifications) with real Windows notifications, multiple bars, and Mod+Shift+N.
- Try Run as admin by click and Ctrl+Shift+Enter with a desktop shortcut and a supported Store app. Check both accepting and canceling the Windows prompt, then verify that Enter still launches normally.

### Hosted Build

- Verify that [Windows build](../.github/workflows/build.yml) passes and the `aeos-dev` artifact contains both installers.

### Earlier Windows Checks

- Phase 6 with the installed agent: each Theme Sync change on and off, apps that reset their own border after 600 ms or on resize, switching between a dark and a light theme, Start and Settings picking up the accent, the focus border over an admin window, the wallpaper on every virtual desktop, the lock screen and its revert, a setting changed in Windows being left alone, uninstall's keep choices, and reboot persistence. Spotlight restore on a PC that uses Spotlight, desktops that already show different images, and ARM64.
- Phase 5 with the installed agent on a clean install: apply and revert each change, removals, the removal confirmation in Settings and the installer, uninstall's keep choices, revert-all, and reboot persistence. Each per-user ads and privacy value against Windows' own toggle. Whether the policies work on Home and Pro. Recall on a PC that has it, Edge's managed notice, Win+W with Widgets off, Copilot removed and registered again, the Store page when Windows no longer holds a removed app, OneDrive's startup entry and uninstall, and the readable tiling layout names on the bar.
- Repeated physical Win+2 and Win+1 presses with Win held across desktop switches, automatic restart after a real crash, and recovery staying active after a process restart until the next sign-in.
- Upgrade from phase 3.5 and apply a wallpaper manually.
- Real keyboard and clipboard use, timer audio, sleep and resume, multiple monitors, and display scaling.
- A lone Win tap and Ctrl+Esc.
- The crash guard.
- The popups on the installed shell: quick settings, the clock popup, the tray chevron, the OSD, and the launcher's actions and run commands.
- Phase 4 with the installed agent: each optional change turned off again, the groups in Settings, and the uninstall questions.
- With Alt or Ctrl+Alt as the modifier, Win+A, Win+N, Win+X, and Win+Tab stay with Windows.
- Full-day use.
