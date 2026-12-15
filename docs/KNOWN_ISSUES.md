# Known Issues

Bugs and gaps found in Aeos, with how to reproduce them and the evidence. Record new findings here and keep fixes for a separate pass. Say whether each finding comes from code review, an isolated test, or an installed check. [DEVELOPMENT.md](DEVELOPMENT.md) tracks what has been verified and what still needs testing.

## Beta

Found while using the beta.

| Area and check | Expected | Finding |
| --- | --- | --- |
| App notifications. Turn off Signal banners while keeping notification history on and receive a message. | Aeos can replace the Windows banner when enabled. | Installed 1.0.0-beta on Windows 11 x64. Agent status displayed an Aeos alert, but Signal did not. The installed agent returned `bannersDisabled: false` even with Signal's `ShowBanner` set to zero. Code review confirmed the constant and the missing opt-in. Beta 2 adds the option. The [isolated trial](DEVELOPMENT.md#beta-2-local-checks) passed. Installed Signal delivery is pending. |
| Theme Sync. With themed title bars and the focus border on, open Notepad and Task Manager. | Apps that draw tabs or a search box in their title bar look the same as without Aeos, apart from the border color. | Installed beta on Windows 11 x64, December 15, 2026, with Dustveil. Started after Theme Sync was turned on. Screenshots show a solid `#171717` band, the theme's `bar` color, across the top of each window behind Notepad's tabs and Task Manager's search box. The rest of each window keeps the app's own colors (`#202020` to `#2c2c2c`), so the top strip doesn't match. The `#d6c99a` focus border runs along the top edge, and in Task Manager also down the left edge. The likely cause is `DWMWA_CAPTION_COLOR` painting over apps that draw their own content in the title bar. Not confirmed. |
| Window order. With Focus follows mouse enabled, open the power-user menu with Win+X, then hover over an app window so it takes focus. | All open Aeos windows and overlays stay above app windows after losing focus. | Maintainer report. The power-user menu stays open behind other windows. Press Win+X once to close it and again to reopen it on top. |

## Phase 9 Review

These findings come from code review, isolated tests, and installed checks.

| Area and check | Expected | Finding |
| --- | --- | --- |
| Upgrade. Run the x64 installer over an existing installation with Keep my settings. | Setup waits for per-user setup to finish and reports its result. | Windows 11 Education x64, build 26300.10253, December 15, 2026. Setup reported failure. WMI logged a failed query for `Aeos user setup`. PowerShell logged `Get-ScheduledTask` error `0x80070002` before the per-user script exited. The installation log reported a file-not-found error. After setup closed, both copies of the shell and the agent binaries matched the build. The shell, shortcuts, and window manager responded. The settings file timestamp was unchanged and the uninstaller remained registered. The cause of the failed query is unconfirmed. Setup now retries failed queries and reads the result after the new run finishes. Isolated tests passed. Installed verification is pending. |
| Recovery. Kill the agent with windows hidden on a saved workspace, then restart it. | Show every journaled window before resuming saved workspaces. | Code review found that startup skipped windows retained in saved workspace state. Startup now attempts to show every journaled window before applying the saved workspaces. Installed verification is pending. |
| Recovery. In an isolated fixture, use a valid hidden-window journal and an unreadable Windows changes journal. | Window recovery still runs and reports the other failure. | Code review found that a read error blocked revert-all, `aeosctl windows restore`, workspace commands, and Settings > Keys. Live and offline revert-all now attempt window recovery first. Window and key commands work independently of the Windows changes journal. Settings > Keys reports when the agent cannot load optional hotkey changes. Isolated tests covered unreadable journals and combined recovery errors. Installed verification is pending. |
| Identity. Simulate a handle reused by a different window class in the same process. | Reject the saved assignment. | Startup checks the class when the hidden-window journal has an entry. The isolated test rejected a class mismatch for the same process. Saved assignments outside that journal still compare only the process ID and start time. |
| Keys. Add an action named Terminal, Settings, or Workspace 1. | Give the action a distinct ID. | Qt accepted IDs reserved by built-ins. The agent rejects the collision and falls back to defaults. |
| Keys. Clear Close, assign Win+Q to another action, then reset Close. | Refuse the conflict before saving. | Code review. Reset drops the override without checking the restored default. The agent then refuses the duplicate binding. |
| Keys. Record Win+Q for Close with Win as Mod, then switch to Alt. | A recorded shortcut stays literal. | Qt returned an empty override. The action follows Mod as if reset. The existing Qt test expects this behavior. |
| Overview. Focus a window on the second display, then open Win+Tab. | Show the newly focused monitor. | Isolated Qt test. The monitor change handler saw monitor 1 while processing a reply for monitor 2. The current handle updates after the list. |
| Tiling. Enter `^(?!Settings).+` as a title rule. | Reject unsupported syntax before saving. | Qt accepted the lookahead. The agent's Rust regex library rejects it, causing the agent to use default tiling settings. |
| Tiling. Bring an ordinary tile forward on a workspace with a floating window. | The float stays above the tile without taking focus. | A floating window was reported to get buried behind tiles. Running apps brought it back. The agent now checks window order even when focus stays on the same window. Installed verification is pending. |
| Keys. Open an edited shortcut at minimum and default window widths. | All actions fit in view. | Layout review. The buttons start 612 px into a viewport of 484 or 664 px. Clear and Reset can be clipped. |

## Code Audit

A full code audit on December 15, 2026, covered the agent, the shell's logic, and the installer. These findings come from code review only. None has been reproduced on Windows.

| Area and check | Expected | Finding |
| --- | --- | --- |
| Agent. Make one pipe connection fail before the agent accepts it, for example by closing the client at once. | The agent keeps serving other clients. | `serve` in `pipe.rs` returns on the first failed accept (`let mut stream = client?;`), so the agent process exits. Hooks and workspaces stop, and windows on hidden workspaces stay hidden until Task Scheduler restarts the agent. Whether the `interprocess` listener reports such errors is unconfirmed. |
| Upgrade. Run the installer with windows on a hidden workspace. | Hidden windows are shown before the old agent stops. | `PrepareToInstall` in `aeos.iss` runs `Stop-ScheduledTask`, which ends the agent without its shutdown, so it never shows hidden windows. They stay hidden until `setup.ps1` starts the new agent. If setup fails first, they stay hidden. Restarting Explorer or `aeosctl revert-all --offline` shows them. |
| Windows changes. Change a setting in Windows between the agent's record and its write. | Nothing stays recorded for a change that was never made. | `State::change` in `journal.rs` saves the entry, then reads the setting again. When the value differs it returns "Setting changed during apply" but keeps the entry. Revert then reports a change outside Aeos, and apply reports a conflict, so Settings can't clear it. |
| Monitors. Unplug a second display that shows workspace 3 while the primary display shows workspace 1. | The windows the user was looking at stay visible, or the design says otherwise. | `set_displays` in `workspaces.rs` moves them to workspace 3 on the primary display, which is hidden, so they disappear. Its doc comment describes this move. Monitors are matched by device name, such as `\\.\DISPLAY2`. If Windows gives a returning display a new name, it starts empty and its windows stay on the primary display. |
| Wallpaper. With lock-screen sync on, apply a wallpaper when the shell then skips setting it. | Nothing stays recorded for the lock screen. | `prepare_wallpaper` records the lock screen before the shell sets anything. `WallpaperChoice.qml` skips the change when its current wallpaper differs from the agent's reading, or when waku fails to set it, but still sends `confirm-wallpaper`. That clears only the wallpaper record. The lock-screen record stays with an image Windows never received. |
| Agent. Ask for the workspace snapshot with several hundred windows or long titles. | The full answer arrives. | `MAX_MESSAGE_BYTES` in `pipe.rs` caps every answer at 64 KiB, and the client reads with the same cap. Titles are read up to 512 characters. Past the cap, `aeosctl` reports "Missing or invalid agent response" and the bar shows workspaces as not running. |

## Earlier Reports

- Phase 7 reported that shortcuts could fail to change elevated windows. Phase 8 moved window management to the elevated agent. The remaining installed checks include elevated windows.
- Hiding Windows' volume and brightness flyout is not built. No flyout window was found on build 26300.
- The previous agent exited twice with `0xC0000409` during shortcut use. The new hooks pass nested input through to avoid a panic. No crash trace confirmed the cause.
- On December 14, 2026, the installed shell exited after Win+D, while the agent kept running. Windows recorded no crash, and four more Win+D presses didn't repeat it. The installed shell now writes `%LOCALAPPDATA%\aeos\waku.log` to catch the next one.
- Phase 9 review found no Application Error event 1000 for waku or the agent in the last seven days on the x64 test PC. The installed log contained no fatal error, unhandled exception, or access violation markers. The cause remains unknown.
