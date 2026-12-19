# Known Issues

## Installation and Builds

- **Uninstall can skip all recovery when `owner.txt` is missing.** Simulate a missing owner file during normal removal. The ownership check in `setup.ps1` returned success before starting user setup, even with rollback off. This skips receipt verification, window recovery, banner restoration, and automatic sign-in reversal. `aeos.iss` accepts that result. *Isolated PowerShell test and code review.*

- **Uninstall ignores a failed lock screen restore.** Choose to undo Windows changes and simulate a lock screen restore error. `Remove-Shell` discarded the error and proceeded to receipt removal. Setup can then delete the remaining journal without reporting the failure. *Mocked PowerShell test and code review.*

- **Import can remove an app again without asking.** Keep the Copilot removal and settings at uninstall, reinstall Copilot, then import settings. `Get-KeptChanges` and `Set-Changes` sent `apply copilot-app --confirm-removal` for the installed app. Import skips the wizard's removal prompt and its silent install filter. *Mocked PowerShell test and code review.*

- **A failed reinstall can lose the previous preferences.** Choose Start with new settings and simulate a shell startup failure. `Install-Shell` replaces `settings.json` before testing the shell. Rollback has no copy of the previous settings to restore. *Code review.*

- **An upgrade can stop the agent before discovering a bad receipt.** With the expected waku version and a mismatched installation ID, `prepare.ps1` checks only the owner account. It stops the agent, and setup replaces files before `Update-Shell` calls `Get-Receipt`. *Code review.*

- **A late uninstall failure can block a retry.** Simulate a failure stopping the agent after user setup succeeds. `Remove-Shell` has already deleted `installation.json`. The next uninstall requires that receipt. If the agent restarts between attempts, skipping recovery on retry can also strand newly hidden windows. *Code review.*

- **The uninstall prompt omits wallpaper and lock screen changes.** Apply a picture, then review the list of changes to keep. `options.ps1` ignores the agent's separate wallpaper and lock screen flags. The answer still controls whether both pictures are restored. *Code review.*

- **Choosing Float during setup can still rearrange open windows.** Start a fresh install with several windows open. `setup.ps1` starts the agent before `user.ps1` writes the layout. The agent initially tiles with Main + Stack. Reloading Float leaves those windows in their new positions. *Code review.*

- **Fullscreen borderless games can come to the front after uninstall or upgrade.** Leave a fullscreen game on a hidden workspace, then uninstall or upgrade. Aeos sends restored windows behind visible ones, but the game may raise itself when shown. Alt+Tab still switches away from it. *Maintainer test.*

- **Waku version mismatch handling needs installed verification.** Previously, an upgrade could start the new shell with an incompatible waku version. Setup now rejects a different version installed outside Aeos and updates the package if Aeos installed it. Scripted checks pass. Both paths still need installed tests.

- **DEV installers carry a release file version.** Check the x64 installer file properties. The product version is `DEV`, but the file version is `1.0.0.0`. `build.ps1` derives the file version from Cargo for both build types. *Local file inspection.*

## Agent

- **The elevated agent starts a program from the user's profile without verifying it.** Trace the shell status check at startup. `keys.rs` starts `wakuc.exe` from the per-user WindowsApps folder with no check of its package identity or explicit drop in privileges. The same path handles shortcuts and recovery. *Code review only.*

- **The agent cannot distinguish the installed shell from other clients on the same account.** Trace a notification listener request from the CLI. `pipe.rs` and `identity.rs` check the account SID only. `notifications.rs` accepts the client's readiness report without verifying that the installed shell is receiving notifications. Windows banners can be suppressed without a replacement. *Code review.*

- **Damage to either settings journal blocks recovery from both.** Simulate a valid machine journal and an unreadable user journal. `State::load` fails before automatic sign-in can be reversed. An unreadable machine journal likewise blocks restoration of the user's notification banners. *Journal tests and code review.*

- **A previous focus delay can overwrite a later Windows choice.** Starting at 0 ms, set 150 ms and then 300 ms in Aeos. Set 150 ms outside Aeos and revert. The core returned a restore to 0 ms. `journal.rs` clears the previous value after successful theme writes but retains it for focus delay. *Isolated Rust test and code review.*

- **An earlier agent crashed during shortcut use.** It exited twice with `0xC0000409`. The hooks now pass nested input through to avoid a panic. The cause was never confirmed.

## Workspaces and Tiling

- **Switching the default layout from Columns to BSP can put tiles outside the screen.** On a workspace using the default layout, open three columns, grow the middle one once, then change the default to BSP in Settings. The agent reused column widths as split ratios. In a 1000 x 800 work area, the second tile ended at y=920 and the third had a negative height. *Isolated Rust test.*

- **Window recovery can leave a window at fullscreen size.** Emergency recovery also skips fullscreen exit in `Manager::stop`. Use Mod+F on a floating window, then run `aeosctl windows restore`. `forget_fullscreen` discards its previous bounds before placement. A floating window gets no replacement bounds. For tiles, `place` skips monitor-sized windows unless a normal Mod+F exit forced a resize. *Code review.*

- **Mod+F can make a maximized window topmost without resizing it.** Maximize a managed window, then press Mod+F. In `wm/manager.rs`, `place` skips maximized windows, but `sync_pins` still pins the fullscreen window. *Code review.*

- **Sending a floating window to another monitor can move only its workspace assignment.** Use `aeosctl windows send` with the other monitor's handle and visible workspace. The core assigned the window to that monitor with no destination rectangle. The command skips the position adjustment used by the arrow shortcuts. *Isolated Rust test and code review.*

- **A failed workspace switch can report success.** Simulate a cloak failure during a switch or send. `Manager::apply` gathers the windows and suspends switching. Its caller still returns success. `WorkspaceState.qml` also ignores the action's reply. *Code review.*

- **Floating the last tile keeps the workspace's old split.** Resize the main area, float every tile with Mod+Shift+Space, then open two new tiles. `set_floating` left the ratio at 55% with no tiles. Closing or sending away the last tile resets it. *Isolated Rust test.*

- **An unrelated window can take focus after a shortcut.** Run a command that opens no window, then let another app open a background window within five seconds. `run_actions` marks every app or command as a launch before checking success. `Manager::add` focuses the next managed window regardless of its source. *Code review.*

- **A saved assignment can match the wrong window.** Simulate a handle reused by a different window class in the same process. Startup checks the class when the hidden-window journal has an entry. The isolated test rejected a class mismatch for the same process. Saved assignments outside that journal still compare only the process ID and start time.

## Shortcuts

- **Adding an app while the agent is unavailable can disable custom shortcuts.** Add a command named Terminal before the agent lists its actions. `KeysSettings.qml` gets built-in IDs from that list. With an empty list, the shell generated `terminal`, which the agent rejected as a duplicate. *Isolated Qt and Rust tests.*

- **A pending shortcut confirmation can outlive its command.** Record Win+E for a custom command, delete the command while the prompt is open, then click Replace. `KeysSettings.qml` keeps the pending action. The saved shortcut points to a missing ID, so the agent falls back to defaults. *Code review and isolated binding tests.*

- **Some Windows shortcuts are taken without a warning.** With Alt as the modifier and the Aeos switcher off, record Alt+Shift+Tab. The agent's warning lookup returned no match for it, Win+1, Win+Left, or Win+Shift+Left. `WINDOWS_SHORTCUTS` includes Alt+Tab but omits its reverse. *Isolated Rust test.*

- **Caps Lock can leave Ctrl held down.** Remap Caps Lock to Ctrl, hold it, disable the remap with the mouse, then release it. `HookState::handle` looks up the current remap on release, so it never sends the matching Ctrl release. Physical left Ctrl and remapped Ctrl also share one state flag. *Code review.*

- **Caps Lock as Escape does not cancel the Aeos switcher.** Hold Alt, press Tab, then press remapped Caps Lock. The hook passes its own simulated Escape through without calling `switcher_action`. Releasing Alt still commits the selection. *Code review.*

- **Search skips panel shortcuts and remaps.** Enable the Win+X panel, then search for Win+X. `KeysSettings.qml` filters only `keyList.actions`. It hides `keyList.extras`, including optional panel keys and remaps, whenever the query is nonempty. *Code review.*

- **Long shortcuts can overlap the Change button.** Open an edited shortcut at minimum window width. In an offscreen Qt test with Iosevka NF and a 484 px viewport, the buttons started at 304 px, inside the label's 244 to 424 px range. At 664 px they started at 484 px and fit.

- **Delete in Apps and Commands is out of line.** Open Settings > Keys and add an app or command. Its Delete button sits right of the Change, Clear, and Reset buttons above it. At some widths it reaches the page edge. The shortcut rows anchor their buttons to the right of the page. `shellRow` in `KeysSettings.qml` places Delete after two captions with fixed widths based on `Tokens.popupWidth`. *Maintainer screenshots and code review.*

- **Shortcuts may fail on elevated windows.** Since the report, window management has moved to the elevated agent. Installed verification is pending.

## Windows Settings

- **Apply all can enable hidden panel shortcuts.** Select Alt as the modifier and use Apply all under Aeos Panels. Switch back to Win. `WindowsSettings.qml` hides the four Win shortcuts for Alt, but the agent includes all four in the group. They become active with Win. *Isolated Rust check and code review.*

- **Apply all can change Caps Lock from Ctrl to Escape.** Choose Ctrl with the Copilot key remap off, then apply all Keyboard Remaps. The page counts either Caps Lock remap as enabled. The agent always applies Escape and undoes Ctrl first. *Code review.*

- **A partial failure leaves the Windows page showing old settings.** Simulate one failure during Apply all or Revert all. The agent continues with other changes, but `WindowsSettings.qml` returns after showing the error without requesting the new status. Reopen the page to refresh it. *Code review.*

## Notifications

- **A queued pop-up can show stale text.** Update the title and body of a waiting notification while keeping its ID. `notifications.js` retained the old text because it copies fields only for new IDs. Delivery of same-ID updates through waku still needs verification. *Isolated Qt test.*

- **Restoring Windows banners can take longer than 20 seconds.** Stop the shell during a long package operation or restore point creation. `notifications.rs` needs the same `CHANGING` lock that `execute_change` holds during package operations and restore point creation. The watchdog cannot restore banners until the lock is free. A queued listener request can also renew the timeout after its caller has gone. *Code review.*

- **Signal and ChatGPT pop-ups may be missing.** The reports could not be reproduced on Beta 2. A real Signal message and test toasts using Signal's app ID appeared on the installed DEV build. Check delivery from both apps with pop-ups enabled.

## Shell and Overlays

- **The power-user menu can be taller than the screen.** Open Win+X with 768 logical pixels of screen height. The menu measured 800 px at the default font size before any error message. Only the error text scrolls. *Offscreen Qt layout test.*

- **The bottom of the Settings sidebar is cut off at minimum height.** Shrink Central Command to 420 px tall. The sidebar measured 416 px in a 348 px area. Reset all ended at 376 px, with the version below it. Only the page to the right scrolls. *Offscreen Qt layout test.*

- **The ends of the bar can overlap.** Show Running apps at the start, open enough apps to fill the bar, and watch the controls at the end. `BarSections.qml` limits only the center. The start and end rows can grow into each other after the center disappears. *Code review.*

- **The tray flyout closes when an icon is right-clicked.** Open the tray flyout and right-click an icon. The icon's context menu opens, but the flyout closes. It should stay open while the context menu is shown. `BarTray.qml` explicitly closes the popup on every non-left click to keep menus from opening behind it. *Maintainer report and code review.*

- **Shell exit after Win+D.** The installed shell exited once while the agent kept running. Windows recorded no crash. Four more Win+D presses did not reproduce it. On the x64 test PC, Windows logged no Application Error event 1000 for waku or the agent. The installed log showed no fatal error, unhandled exception, or access violation. The shell now writes `%LOCALAPPDATA%\aeos\waku.log` to help diagnose a recurrence.

- **The weather widget can hide the window title.** The maintainer reported that the weather widget can make the title disappear from the bar. Widgets next to the title then shift, depending on where the title sits in the bar. `BarTitle.qml` hides when no window is active, and `ConfiguredBar.qml` gives a hidden widget zero width. Opening the weather popup activates the popup window, which may leave no active window. In the center, the title also vanishes when the end row grows and `BarSections.qml` leaves no `centerSpace`. The cause is unconfirmed. *Maintainer report and code review.*

- **The power-user menu can fall behind apps.** With Focus follows mouse enabled, press Win+X, then hover over an app so it takes focus. The maintainer reported that the menu stayed open behind other windows. Press Win+X twice to bring it back on top.

- **Windows still shows its volume and brightness flyout.** Aeos cannot yet hide this flyout. No flyout window was found on build 26300.

## Tasks, Notes, and Timer

- **Simultaneous saves can still lose edits across shells.** Have two shells read the same notes file before either saves a change to a different day. `LocalStore.update` rereads before writing, but both can replace the file from the same earlier contents. The last write wins. Tasks and timer state use the same code. *Code review.*

- **Deleting a storage file can bring old entries back.** Simulate a missing `tasks.json` after loading tasks, then add a task. The file-not-found handler in `LocalStore.qml` sets `ready` without clearing the old contents. A later save can recreate the deleted tasks. *Code review.*

- **The timer can show more sessions than configured.** Reach session 4, then reduce Sessions before long break to 2. `TimerPage.qml` displays the stored session and the new limit together. `periods.js` adjusts the session only when advancing. *Code review.*

## Themes and Wallpaper

- **Restoring wallpaper can leave other virtual desktops unchanged.** With several desktops and the shell stopped, revert the wallpaper. The fallback in `wallpaper.rs` sets and verifies only the current desktop. It can return success and erase the all-desktops recovery record while other desktops still show the Aeos picture. *Code review.*

- **A lock screen change can start without a recovery record.** Start a wallpaper change with lock screen sync off, then simulate a settings reload that enables it before preparation finishes. `WallpaperChoice.qml` sends the old option to the agent but uses the live preference when it sets the image. *Code review.*

- **Wallpaper sync can undo a restore on the next shell start.** Enable sync, apply the theme wallpaper, then choose Restore original or run `aeosctl revert-all`. Neither clears the sync preference. On startup, `ThemeSync.qml` reapplies the theme wallpaper if the current image differs. *Code review.*

- **An interrupted accent change can lose the original colors.** Simulate a stop after writing the new palette but before writing the other registry values. `revert_change` returned `Forget` for that mixture. Recovery recognizes partial writes only for `Dwords`, so it drops the accent record without restoring the original palette. *Isolated Rust test.*

- **Theme sync can paint a solid band behind title bar controls.** On the installed beta on Windows 11 x64, enable themed title bars and the focus border with Dustveil. Open Notepad and Task Manager. Screenshots show a `#171717` band behind the tabs and search box. The rest of each window keeps its own colors (`#202020` to `#2c2c2c`). The `#d6c99a` focus border appears along the top and, in Task Manager, the left edge. `DWMWA_CAPTION_COLOR` may be painting over app content. The cause is unconfirmed.

- **The color editor can show an old accent.** Edit a built-in accent, save as a custom theme, then edit the same accent again without leaving Look. The saved accent was `#445566` while the editor still read `#112233`. `SettingsWindow.qml` clears the draft only when the base changes. The new theme shares that base and the draft still wins. *Isolated Qt test.*

- **Saving a custom theme can overwrite another theme without warning.** Save edits to a built-in theme under the name of an existing custom theme. Save as custom theme checks only built-in names. `themes[name]` replaces the existing base and every saved color without warning. *Code review.*
