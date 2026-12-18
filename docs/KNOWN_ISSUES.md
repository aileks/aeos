# Known Issues

## Installation and Builds

- **Uninstall can leave a fullscreen app always on top.** Leave a normal window in Aeos fullscreen with Mod+F. After `gather`, the plan still had `fullscreen: true` and covered the monitor. Uninstall calls `windows restore` and later stops the scheduled task without calling `Manager::stop`, which clears the flag. *Isolated Rust test and code review.*

- **An interrupted upgrade can leave windows hidden.** Run the installer with windows on a hidden workspace. `PrepareToInstall` in `aeos.iss` runs `Stop-ScheduledTask`, which ends the agent without its shutdown, so it never shows hidden windows. They stay hidden until `setup.ps1` starts the new agent. If setup fails first, they stay hidden. Restarting Explorer or `aeosctl revert-all --offline` shows them. *Code review.*

- **An upgrade checks the account too late.** Choose Keep my settings from a different administrator account. `aeos.iss` checks only that `owner.txt` exists before stopping the agent and replacing files. The account check in `setup.ps1` runs at post-install, after those steps. The earlier check in `options.ps1` runs only for Clean installation. *Code review.*

- **Upgrades can start the shell on the wrong waku version.** Upgrade with an installed waku version that differs from `WAKU_VERSION`. `Install-Shell` checks the package against `WAKU_VERSION`. `Update-Shell` skips that check and never installs the bundled MSIX. Both upgrade modes can start new QML on a different runtime. *Code review.*

- **Reinstalling can ignore font and sync choices.** Keep settings during uninstall, then reinstall. Select Iosevka NF and leave both sync options unchecked. With Arial and both sync flags enabled in a temporary settings file, `Update-Settings` kept all three old values. Install writes only nondefault fonts and checked sync options over existing preferences. *Isolated Windows PowerShell test.*

- **DEV installers carry a release file version.** Compare the x64 executable's file and product versions. The existing `aeos-x64.exe` showed product version `DEV` and file version `1.0.0.0`. `build.ps1` derives `FileVersion` from Cargo before selecting DEV. `aeos.iss` uses that number for both builds. *Local file inspection.*

## Windows Settings

- **Apply all can remove apps missing from the confirmation.** Open Apply all with Copilot already removed and Recall available. Restore Copilot while the confirmation is open, then confirm Recall. The prompt still named only Recall after the change. `WindowsSettings.qml` keeps the pending confirmation and sends `--confirm-removal` for the whole AI group. The agent's `apply_group` checks availability again and can remove Copilot too. No apps were removed in the test. *Isolated Qt test and code review.*

- **Interrupted registry changes can prevent recovery.** Interrupt Web Search or Windows mode after the first of two registry writes. `catalog.rs` writes each value separately. With both initially absent and only the first set to zero, Web Search returned `Conflict` for both apply and revert. For Windows mode, `revert_change` returned `Forget`, dropping the record without undoing the first write. *Isolated Rust test.*

- **A conflicting change can leave a false journal entry.** Change a setting in Windows between the agent's record and its write. `State::change` in `journal.rs` saves the entry, then reads the setting again. When the value differs it returns "Setting changed during apply" but keeps the entry. Revert then reports a change outside Aeos, and apply reports a conflict, so Settings can't clear it. *Code review.*

- **Restoring the classic menu setting can delete unrelated values.** Start without the `InprocServer32` key, enable the full menu, add an unrelated named value there, then revert. `read_classic_menu` compares only the default value. `write_classic_menu` removes the whole subkey when the original was absent. The emptiness check protects only its parent. *Code review.*

## Agent

- **A failed pipe connection may stop the agent.** Make one pipe connection fail before the agent accepts it, for example by closing the client at once. `serve` in `pipe.rs` returns on the first failed accept (`let mut stream = client?;`), so the agent process exits. Hooks and workspaces stop, and windows on hidden workspaces stay hidden until Task Scheduler restarts the agent. Whether the `interprocess` listener reports such errors is unconfirmed. *Code review.*

- **Large workspace snapshots can be truncated.** Ask for the workspace snapshot with several hundred windows or long titles. The agent writes the full reply, but `read` in `pipe.rs` stops requesting chunks at 64 KiB. If it has yet to read the final newline, `aeosctl` reports "Missing or invalid agent response" and the bar loses its workspace list. *Code review.*

- **The agent has crashed during shortcut use.** The previous agent exited twice with `0xC0000409`. The new hooks pass nested input through to avoid a panic. No crash trace confirmed the cause.

## Workspaces and Tiling

- **A new window can lose focus to the window under a still cursor.** Enable Focus follows mouse, rest the pointer on a tiled window, and open Windows Terminal from the keyboard without touching the mouse. The terminal took the foreground, then the window under the pointer took it back about 0.9 seconds later. With the pointer where the new tile would land, the terminal kept the focus. Windows' focus follows mouse likely reacts to the mouse move Windows generates when tiles move under the pointer. The focus border can stay on the new window afterward. *Maintainer report and a foreground log on the x64 DEV desktop.*

- **A saved assignment can match the wrong window.** Simulate a handle reused by a different window class in the same process. Startup checks the class when the hidden-window journal has an entry. The isolated test rejected a class mismatch for the same process. Saved assignments outside that journal still compare only the process ID and start time.

- **Overview can open on the wrong monitor.** Focus a window on the second display, then open Win+Tab. The monitor change handler saw monitor 1 while processing a reply for monitor 2. The current handle updates after the list. *Isolated Qt test.*

- **A window can stay monitor-sized after leaving fullscreen.** On a tile, press Mod+F, Mod+Shift+Space, then Mod+F. `toggle_fullscreen` saved no floating bounds on entry. After switching to floating, exit returned no restore rectangle and `plan` supplied no tile. *Isolated Rust test.*

- **Floating windows can stay on the wrong monitor.** Use Mod+Shift+Right on a float at the right edge with a second monitor to the right. `move_direction` changed the assigned monitor. The placement had `rect: None`, so `Manager::place` has no coordinates to move the window. Switching workspaces on the second monitor can hide a window still on the first. *Isolated Rust test.*

- **Growing the main tile can shrink it.** Minimize the first of three tiles in Default. Grow the new main tile or drag it to 700 px. In a 1200 x 800 work area with an 8 px gap, Grow shrank it from 588 to 529 px. Dragging to 700 px produced 476 px. `resize` and `resized` count the minimized tile when identifying the main tile. Layout skips it. *Isolated Rust test.*

- **Large gaps can produce negative tile heights.** Use a 200 px gap with five tiles in Default on a 1200 x 800 work area at 100% scale. Settings accepts 200. `layout::arrange` returned a 400 px main tile and four stack tiles with heights of -50 px. `platform::place` does not reject inverted rectangles. *Isolated Rust test.*

- **Settings accepts rules the agent cannot read.** Enter `^(?!Settings).+` as a title rule. Qt accepted the lookahead. The agent's Rust regex library rejects it, causing the agent to use default tiling settings.

## Shortcuts

- **Tapping Win opens Start with Win as the modifier.** Press and release Win alone. Start opened on the DEV build with `472c39a`. `handle_modifier` in `keys.rs` sends the mask key from the hook while it handles the Win key-down. Keys sent with `SendInput` inside a low-level hook are processed before the key the hook is handling, so Windows sees the mask key before Win and treats the release as a lone tap. *Maintainer report and code review.*

- **A queued shortcut can run a different command.** Queue the shortcut for B in a list of A, B, and C. Delete A and reload before the worker handles B. The same queued action produced `runBinding b` before deletion and `runBinding c` afterward. `HookState` queues a list index. `run_actions` looks it up in the latest list. No command was executed. *Isolated Rust test.*

- **Custom actions can reuse built-in IDs.** Add an action named Terminal, Settings, or Workspace 1. Qt accepted IDs reserved by built-ins. The agent rejects the collision and falls back to defaults.

- **Resetting a shortcut can create a conflict.** Clear Close, assign Win+Q to another action, then reset Close. Reset drops the override without checking the restored default. The agent then refuses the duplicate binding. *Code review.*

- **Some Windows shortcuts have no replacement warning.** With Alt as Mod, record Ctrl+Esc, Win+Minus, Win+Equals, or Win+Shift+Space. `keys::check` returned `Ok(None)` for all four. They are missing from `WINDOWS_SHORTCUTS`, so Settings saves them without the replacement prompt. *Isolated Rust test.*

- **Search skips panel shortcuts and remaps.** Enable the Win+X panel, then search for Win+X. `KeysSettings.qml` filters only `keyList.actions`. It hides `keyList.extras`, including optional panel keys and remaps, whenever the query is nonempty. *Code review.*

- **Long shortcuts can overlap the Change button.** Open an edited shortcut at minimum window width. In an offscreen Qt test with Iosevka NF and a 484 px viewport, the buttons started at 304 px, inside the label's 244 to 424 px range. At 664 px they started at 484 px and fit.

- **Delete in Apps and Commands is out of line.** Open Settings > Keys and add an app or command. Its Delete button sits right of the Change, Clear, and Reset buttons above it. At some widths it reaches the page edge. The shortcut rows anchor their buttons to the right of the page. `shellRow` in `KeysSettings.qml` places Delete after two captions with fixed widths based on `Tokens.popupWidth`. *Maintainer screenshots and code review.*

- **Shortcuts may fail on elevated windows.** Since the report, window management has moved to the elevated agent. Installed verification is pending.

## Notifications

- **Restoring Windows banners can take longer than 20 seconds.** Stop the shell during a long package operation or restore point creation. `notifications.rs` needs the same `CHANGING` lock that `execute_change` holds during package operations and restore point creation. The watchdog cannot restore banners until the lock is free. A queued listener request can also renew the timeout after its caller has gone. *Code review.*

- **Signal and ChatGPT pop-ups may be missing.** The reports could not be reproduced on Beta 2. A real Signal message and test toasts using Signal's app ID appeared on the installed DEV build. Check delivery from both apps with pop-ups enabled.

- **Windows still shows its volume and brightness flyout.** Aeos cannot yet hide this flyout. No flyout window was found on build 26300.

## Shell and Overlays

- **Welcome can take about 30 seconds after sign-in.** The maintainer reported an intermittent delay before the desktop appears. On the x64 DEV desktop, waku reported its windows ready 3.0 seconds after authentication. Windows finished its shell logon tasks at 3.6 seconds, but Winlogon recorded the TermSrv notification for event 14 at 30.2 seconds. On a faster sign-in the same notification arrived at 4.8 seconds. Both waku and Explorer start at sign-in. The cause is unconfirmed. *Local Windows and waku logs.*

- **Two shells can overwrite day notes.** Start a trial and the installed shell with the same empty notes file. Save different days in each. Only the second day survived. `Agenda.saveNote` copies its own snapshot and `LocalStore.save` replaces the whole file without checking for other writes. Tasks and timer state use the same store. *Isolated Qt test with shared mock storage.*

- **Shell exit after Win+D.** The installed shell exited once while the agent kept running. Windows recorded no crash. Four more Win+D presses did not reproduce it. On the x64 test PC, Windows logged no Application Error event 1000 for waku or the agent. The installed log showed no fatal error, unhandled exception, or access violation. The shell now writes `%LOCALAPPDATA%\aeos\waku.log` to help diagnose a recurrence.

- **The weather widget can hide the window title.** The maintainer reported that the weather widget can make the title disappear from the bar. Widgets next to the title then shift, depending on where the title sits in the bar. `BarTitle.qml` hides when no window is active, and `ConfiguredBar.qml` gives a hidden widget zero width. Opening the weather popup activates the popup window, which may leave no active window. In the center, the title also vanishes when the end row grows and `BarSections.qml` leaves no `centerSpace`. The cause is unconfirmed. *Maintainer report and code review.*

- **The power-user menu can fall behind apps.** With Focus follows mouse enabled, press Win+X, then hover over an app so it takes focus. The maintainer reported that the menu stayed open behind other windows. Press Win+X twice to bring it back on top.

## Themes and Wallpaper

- **Overlapping requests can apply the wrong wallpaper.** Request image A and switch themes to image B before the first prepare reply. `WallpaperChoice.qml` queued both commands but shared one `pending` path. The reply for A sent B to the mock wallpaper service. Confirmation can then treat B as an outside change and block recovery. *Isolated Qt test.*

- **Wallpaper restore can report success after a failure.** Choose Restore original when the all-desktops restore fails and no older single-desktop record exists. `WallpaperChoice.restore` queued both reversals. The second, empty reversal succeeded and replaced the first error with "Original wallpaper restored." *Isolated Qt test.*

- **A skipped wallpaper change can leave a lock-screen record.** Enable lock-screen sync and simulate a failed wallpaper change. `prepare_wallpaper` records the lock screen before the shell sets anything. `WallpaperChoice.qml` skips the change when its current wallpaper differs from the agent's reading, or when waku fails to set it, but still sends `confirm-wallpaper`. That clears only the wallpaper record. The lock-screen record stays with an image Windows never received. *Code review.*

- **Theme sync can undo a manual Windows mode change.** Start dark, sync to light, switch back to dark in Windows, then send the light theme again. `theme::sync` returned `Apply` for light mode. It accepts the original and previous values as well as the last applied value, so a manual return to either can be overwritten. *Isolated Rust test.*

- **Theme sync can paint a solid band behind title bar controls.** On the installed beta on Windows 11 x64, enable themed title bars and the focus border with Dustveil. Open Notepad and Task Manager. Screenshots show a `#171717` band behind the tabs and search box. The rest of each window keeps its own colors (`#202020` to `#2c2c2c`). The `#d6c99a` focus border appears along the top and, in Task Manager, the left edge. `DWMWA_CAPTION_COLOR` may be painting over app content. The cause is unconfirmed.

- **The color editor can show an old accent.** Edit a built-in accent, save as a custom theme, then edit the same accent again without leaving Look. The saved accent was `#445566` while the editor still read `#112233`. `SettingsWindow.qml` clears the draft only when the base changes. The new theme shares that base and the draft still wins. *Isolated Qt test.*

- **Saving a custom theme can overwrite another theme without warning.** Save edits to a built-in theme under the name of an existing custom theme. Save as custom theme checks only built-in names. `themes[name]` replaces the existing base and every saved color without warning. *Code review.*
