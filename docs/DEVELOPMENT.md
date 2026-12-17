# Development

Where Aeos stands: what is built, what has been checked on Windows, and what still needs testing. The plans themselves are in this folder.

## Status

Phase 9 is finished. Aeos is now [in beta](#releases). The open [Windows checks](#needs-testing) and [known issues](KNOWN_ISSUES.md) are part of the beta week. Start with recovery.

Aeos targets the waku release in [`installer/WAKU_VERSION`](../installer/WAKU_VERSION). Earlier phase docs describe the work at the time. Use [Keys](KEYS.md), [Windows changes](os-changes.md), and the [upgrade instructions](../README.md#upgrades) for current behavior.

## Phases

| Phase | State | Notes |
| --- | --- | --- |
| [Phase 0: Structure and Docs](phase-0.md) | ✓ Finished | |
| [Phase 1: Daily Driver](phase-1.md) | ✓ Finished | Beta 2 adds optional Aeos notification pop-ups. Installed delivery checks are pending. |
| [Phase 2: Polish](phase-2.md) | ✓ Finished | Phase 3 moved the settings window into Central Command. |
| [Phase 3: Extras](phase-3.md) | ✓ Finished | Phase 6 replaced the wallpaper remembered per theme with a bundled wallpaper per theme. |
| [Phase 3.5: Shell Polish](phase-3.5.md) | ✓ Finished | |
| [Phase 4: Keys, Mouse, and Windows Panels](phase-4.md) | ✓ Finished | Hiding Windows' volume and brightness flyout is not built. |
| [Phase 5: Debloat and Privacy](phase-5.md) | ✓ Finished | |
| [Phase 6: Theme Sync, Focus Border, and Wallpapers](phase-6.md) | ✓ Finished | Square corners and themed title bars moved here from code injection. Hiding title bars still waits for injection. |
| [Phase 7: Sign-In, Hotkeys, and UI Cleanup](phase-7.md) | ✓ Finished | Automatic sign-in is available only in Settings for local accounts with passwords. |
| [Phase 8: Aeos Workspaces and Tiler](phase-8.md) | Built | Installed, most Windows checks outstanding. Windows are placed with `SetWindowPos` alone, without `DeferWindowPos`. The launcher also lists Steam games and Start Menu apps waku hides. |
| [Phase 9: Hardening](phase-9.md) | ✓ Finished | Installed checks and known issues moved to the beta week. |
| [After 1.0](os-changes.md#after-10) | Planned | Code injection, shell mode, and research items. |

Each note is also in [DECISIONS.md](DECISIONS.md#phases) with its reason.

The agent's parts are in [os-changes.md](os-changes.md): [agent foundations](os-changes.md#agent-foundations), built with phase 1, the [keyboard hook](os-changes.md#keyboard-hook), built with phase 2, and the mouse hook and optional groups, built with [phase 4](phase-4.md), and the [window manager](os-changes.md#window-manager), built with [phase 8](phase-8.md).

## Releases

Aeos follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html). See the [versioning rules](../AGENTS.md#versioning). GitHub Actions builds both x64 and ARM64 releases.

To cut a new version:

1. Set the version in the `[workspace.package]` table of `agent/Cargo.toml`, then run `cargo update --workspace` in `agent/`.
2. Rename `docs/release-notes/unreleased.md` to `docs/release-notes/<version>.md` and check it against the changes since the previous release. Run `tools/dev.sh check` and commit.
3. Push the commit to main. Tag it with `git tag -m "release beta <number>" v<version>` and push the tag. Use `release rc` for the RC and `release <version>` for a final release.
4. Wait for [Windows build](../.github/workflows/build.yml) to create the draft release with both installers. Its title is "Aeos Beta <number>", "Aeos RC", or "Aeos <version>" for a final release. Check it, then publish it.

Count the published `v1.0.0-beta` as Beta 1. Use `v1.0.0-beta.2`, then `v1.0.0-beta.3`, and so on. Each tag and release is permanent. Retry a failed upload on the original workflow run to add missing installers to its draft.

The road to 1.0:

1. Use `1.0.0-beta` as the only desktop for a full week, without Explorer's taskbar. Run the open [Windows checks](#needs-testing) during this week and confirm the [known issues](KNOWN_ISSUES.md).
2. Fix the bugs found in that week.
3. Add automatic updates. Not planned yet.
4. Publish a single `1.0.0-rc` on GitHub. Record every issue reported by the maintainer or testers in [KNOWN_ISSUES.md](KNOWN_ISSUES.md) with reproduction steps. Log verified fixes in the draft release notes and remove them from the issue list.
5. The maintainer fixes and tests on local branches. Push fixes to main only after they pass local testing. Release `1.0.0` when a local build passes verification for every reported bug.

Use type prefixes for commits now. For bugs, use `fix:` followed by the exact bug fixed. See the [commit rules](../AGENTS.md#git).

After 1.0, replace the phase docs with one planned-features doc.

## Verified

### Beta 2 Local Checks

- The workspace fix passed `tools/dev.sh check` and the x64 DEV installer built locally. Rust tests covered two monitors, a new sign-in, a restart in the same session with empty workspaces, saved layouts, and older workspace files. The maintainer reported that the issue was resolved. The agent running on the local test PC still predated the fix, so a reboot with the updated agent remains unchecked here.
- In an isolated waku trial, closing Central Command with the title bar button and clicking Tasks reopened it on the first try.
- After a reboot on the x64 DEV desktop, Windows reported a work area starting at 0 px under a 30 px bar. The ChatGPT tile started at 8 px. A read-only test of the new agent code detected the bar and calculated 38 px. The maintainer confirmed that tiles cleared the bar after installing the updated DEV build and rebooting.
- Installer recovery passed `tools/dev.sh check`, and the x64 DEV installer built locally. Windows PowerShell tests simulated failed sign-in and banner restoration, missing and damaged receipts, and rollback before receipt creation. Clean installation logged four simulated restore failures, including when a later step failed. Installed verification is pending.
- `tools/dev.sh check` passed with 47 Qt tests, 82 Rust tests, and the installer checks. The interactive cloak test stayed skipped. Both release installers built locally. Actionlint passed. Local workflow checks with simulated GitHub responses covered missing notes, a mismatched tag, a new draft, an interrupted upload, and a published release.
- On Windows 11 x64 build 26300.10253, a Windows PowerShell test toast with `SuppressPopup` set reached an isolated waku 0.13.4 trial. The trial supplied the test sender ID to Aeos. The pop-up became visible, timed out, and left the message in Windows history. This exercised the feed and shell. On December 15, 2026, a real Signal message showed an Aeos pop-up on the installed DEV build.
- A separate test used temporary registry keys and a temporary journal to check banner suppression, new senders, disabled senders, manual edits, and restoration after reopening the journal.

### Phase 9 Local Checks

- Beta 1 already included fixes for hidden windows after an agent restart, recovery with a damaged Windows changes journal, floating window order, and false upgrade failures after transient task queries. Installed checks remain under Needs Testing.
- Windows 11 Education x64, build 26300.10253. `tools/dev.sh check` passed with 46 Qt tests and 75 Rust tests. The interactive cloak test stayed skipped. Both x64 and ARM64 DEV installers compiled locally. The workflow passed actionlint.
- After the floating window fix, `tools/dev.sh check` passed with 46 Qt tests and 77 Rust tests. On an isolated Windows 11 x64 desktop, build 26300.10253, raising an already-focused tile produced no reorder event. Asynchronous window moves restored the order of two floats and preserved focus and always-on-top status in the Win32 test. The installed agent still needs testing.
- After the recovery and installer fixes, `tools/dev.sh check` passed on Windows 11 Education x64 build 26300.10253 with 46 Qt tests, 80 Rust tests, and simulated Task Scheduler queries. Both DEV installers built locally. Installed recovery and upgrade checks are pending.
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
- Phase 4 installed on Windows 11 x64 as an upgrade, with all four groups picked in the installer. `aeosctl revert-all` and the recovery hotkey worked. The tiler bindings, Caps Lock, the Copilot key, Mod+drag, Win+A, Win+N, Win+X, Win+Tab, Alt+Tab with Shift+Tab and Esc, the full right-click menu, focus follows the mouse, and the pointer and Sticky Keys and Filter Keys changes worked. Over an admin window, focus keys worked; see [Known Issues](KNOWN_ISSUES.md#shortcuts).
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

Bugs, review findings, and earlier unexplained reports are in [KNOWN_ISSUES.md](KNOWN_ISSUES.md).

## Needs Testing

### Installed Windows Checks

Coordinate disruptive tests on a restorable desktop. Record the build and architecture for each result. Start on x64. Record ARM64 tests as pending until hardware is available. Both architectures remain release targets.

- Complete the remaining phase 8 checks on the installed agent.
  - Start with recovery. Check that `aeosctl revert-all`, `revert-all --offline` with the agent stopped, the recovery hotkey, and uninstall each show every hidden window. Kill the agent during a switch. Confirm startup restores journaled windows before resuming saved workspaces and leaves unrelated windows and reused handles alone. With a valid hidden-window journal and an unreadable Windows changes journal, verify that live and offline recovery still show the windows and report the settings error.
  - In Safe Mode, run `aeosctl revert-all --offline` from an elevated terminal as the installing account. Check the restored values and remaining journal entries after a normal boot.
  - Every layout with normal and elevated windows: focus and swap order at both ends, resizing, closing, Mod+F from a tile, a float, and monocle, and floats from rules, keys, and title-bar and Mod drags.
  - With overlapping floats, click an already-focused tile with Focus follows the mouse on and off. Repeat after opening or restoring a window and switching workspaces. Check that floats stay above ordinary tiles, keep their order, and leave focus on the tile.
  - Two monitors with different scaling: switching, sending, dragging between monitors, unplugging and reconnecting a display, sleep and resume, and lock and unlock. The bar, Alt+Tab, and Win+Tab agree after each.
  - Select a different workspace on each monitor. Restart the agent and check that the selections stay. Reboot and check that every monitor starts on workspace 1 with its saved layouts. Check the gap below the bar and open an app with a workspace rule to verify it still switches to the assigned workspace.
  - An upgrade from phase 7 with each retired layout and with existing rules. Custom shortcuts: record, clear, reset, each modifier, a Windows shortcut override, a protected shortcut, an optional panel conflict, invalid settings in the file, and app and command shortcuts running unelevated.
- Test a new install, the font page, upgrade, uninstall, and reboot on each available architecture.
  - Verify that a transient Task Scheduler query failure during Keep my settings no longer causes a false upgrade failure.
  - On a restorable desktop with a disposable local account, keep the other sign-in settings and simulate a failed automatic sign-in reversal. Verify that removal stops with the agent and remaining journals intact. Repeat with the receipt backed up and removed. Restore the matching receipt and retry uninstall.
- Upgrade after editing preferences in the shell. Verify Keep my settings and silent upgrades skip the options, including when the old agent is unavailable. Compare the settings file and Windows changes before and after.
- Try Clean installation with empty, partial, and full groups. Check the notice, modifier, font, both sync settings, Back, Cancel, and an unavailable agent. Verify unchecked options restore only recorded changes, unchanged removals stay untouched, and new removals ask first. Verify preferences reset and tasks, notes, and timer data survive.
- Check standalone buttons, bar widgets, and list rows in the installed shell. Try keyboard and mouse, light and dark themes, minimum window sizes, mixed scaling, quick page changes, list edits, and consecutive toasts with motion on and off.
- Close Central Command with the title bar button and reopen it from Tasks. Check that a new notification with a display time before startup still shows a pop-up.
- Run the [notification checks](phase-9.md#notifications) with Signal, another desktop app, a packaged app, multiple bars, and Mod+Shift+N. Verify opt-in, new senders, access loss, shell failure, and exact restoration after disable and uninstall. Check upgrades from Beta 1. Missing or duplicate pop-ups block release.
- Try Run as admin by click and Ctrl+Shift+Enter with a desktop shortcut and a supported Store app. Check both accepting and canceling the Windows prompt, then verify that Enter still launches normally.

### Hosted Build

- Verify that [Windows build](../.github/workflows/build.yml) passes for the `v1.0.0-beta.2` tag and creates a new draft prerelease with both installers, each showing "Aeos Beta 2" and the icon.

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
