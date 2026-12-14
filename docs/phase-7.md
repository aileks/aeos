# Phase 7: Sign-In, Hotkeys, and UI Cleanup

Status: in progress. See [development](DEVELOPMENT.md) for the outstanding Windows checks.

## Goal

Make shortcuts reliable from the first sign-in, improve keyboard navigation, and simplify the language in Aeos.

## Scope

### Sign-In

Settings > Windows has three optional changes. All start off.

- Skip the lock screen for all accounts on supported editions. Windows still requires authentication.
- Use the lock screen picture at sign-in. Turn on both sync options in Settings > Wallpaper to follow the theme.
- Sign in automatically at startup with the current local account. The Windows prompt requires the account password. Anyone with the PC can use the account, and administrators can recover the password.

Only the first two appear in the installer. Automatic sign-in requires a separate action in Settings. No group action can enable it.

### Keyboard Shortcuts

- In the launcher, Ctrl+N and Ctrl+P use the same selection behavior as the arrow keys. Ctrl+G closes the launcher. Text editing stays unchanged.
- Mod+Shift+J/K swaps the focused tiled window with the next or previous one in the main and stack layout. The order wraps between the main window and the bottom of the stack. See [Keys](KEYS.md).
- Diagnose shortcuts that work intermittently after shutdown. Restarting the agent did not fix the reported problem. Reinstalling helped. The cause remains open.

### Wording

Use short labels in the shell, installer, and CLI. Keep essential hints and warnings. At the top of Settings > Keys, show the agent's state beside Restart hotkeys. Show details for failures and disabled hotkeys. The modifier already has its own control.

## APIs Used

- Microsoft's [lock screen policy](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-controlpaneldisplay) lists Pro, Enterprise, and Education. Home stays unavailable pending a verified, reversible method.
- The per-account sign-in picture setting is [HideLogonBackgroundImage](https://www.elevenforum.com/t/enable-or-disable-show-lock-screen-background-on-sign-in-screen-in-windows-11.927/). This registry value is undocumented. On build 26300 the key was readable and the value was absent. Writes and reversal still need testing.
- The agent checks the local account with NetUserGetInfo. A Windows credential prompt collects the password. LogonUserW checks it locally. Windows stores it as an LSA secret, as described in [Sysinternals Autologon](https://learn.microsoft.com/en-us/sysinternals/downloads/autologon).
- The pinned [waku tiler](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/tiling_engine.cpp) swaps directional neighbors. The agent compares DWM frame bounds with the monitor work area and the current gap to find the main slot and the ends of the stack.

## Design Notes

- The agent records the original sign-in settings before applying them. The password never goes into settings, the journal, a command line, or a pipe message. The agent refuses to replace existing automatic sign-in. Reverting removes the Aeos secret. Uninstall always reverts automatic sign-in.
- Mod+J/K reads the visible window frames on the focused monitor. When they form a complete main and stack layout, the agent joins both windows' input threads for the focus change and checks the result. waku can report success while focus stays in the same app. Other layouts and incomplete stacks still use waku's focus commands.
- A swap from the main slot briefly focuses the first or last stack window, moves it left, and follows the original window. The action worker checks focus and the monitor before moving. No separate copy of the tiling order is maintained.
- A new modifier press clears stale shortcut state after missed releases. Use [hotkey diagnostics](KEYS.md#troubleshooting) to distinguish missing matches, delays, and command failures. Compare the same shortcut with its direct wakuc command.

## Done When

- Three consecutive shutdowns and cold boots pass with working shortcuts at the first desktop. Compare Restart, a fresh sign-in, and the session immediately after installation.
- Test both swap directions with two through five windows, resized tiles, multiple monitors, and all three modifiers. Verify wrap, focus, and no changes to floats or other layouts.
- Test the three sign-in options separately and together on a disposable local account. Verify cancellation, invalid credentials, rollback, reboot, uninstall, and existing settings owned by other software.
- Check normal, unavailable, disabled, and error states. Verify recovery, both installer builds, and `tools/dev.sh check`.

## Decisions at Phase Start

- Preserve Windows text editing, directional movement, and Windows Hello settings.
- Keep automatic sign-in limited to local accounts with passwords. Keep it out of unattended setup.
- Phase 8 takes over ordered swaps in all layouts. Phase 9 retains the wider visual and animation cleanup.
