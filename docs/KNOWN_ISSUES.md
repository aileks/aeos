# Known Issues

Entries describe what the code does, what local tests reproduced, or what users reported. Reports marked "Needs installed testing" still need confirmation on Windows. See [unreleased changes](release-notes/unreleased.md) for fixes since Beta 7 and the [Beta 7 release notes](release-notes/1.0.0-beta.7.md) for shipped fixes.

Local reproductions use test data. Check installation, recovery, and Windows changes on a restorable desktop.

## Bar Pop-Ups

- **A bar pop-up can appear to open twice.** Open and close the tray or another bar pop-up quickly. The previous image can flash before the opening animation. Waiting for `frameSwapped` before creating the backdrops prevented the flash in six slower tests, but the maintainer still sees it during rapid openings. Check whether a late frame from the previous opening sets `isDrawn` too early.

## Workspaces and Tiling

- **The bar can briefly highlight the previous workspace after a switch.** Switch workspaces, or use an app shortcut that switches to a window on another workspace. The maintainer reports that the highlight catches up after a short delay. The agent waits for `NOTIFY_WAIT` before telling the shell, and the shell then runs `aeosctl windows` to read the new state. Measure each step before changing it.

- **A fullscreen app can keep the focus after a workspace switch.** Switch away from a workspace with a fullscreen app. The maintainer reports that the app sometimes keeps the focus until another window is clicked. This may be related to the highlight delay, since both follow a switch. Check whether `Manager::focus` runs and whether Windows refuses `platform::activate`.

## Shortcuts

- **An unrelated window can take focus after an app shortcut.** With an app already focused, use its shortcut to reuse that window. Open another app within five seconds. Windows reports no focus change, so Aeos can focus the new window. Switching focus to an existing window now clears the pending request.

## Optional Agent Elevation

Consider starting the agent with normal user permissions and offering "Restart as administrator" and "Always run as administrator", as [PowerToys does](https://learn.microsoft.com/en-us/windows/powertoys/administrator). This would limit how long Aeos runs with administrator rights. Setup currently registers the agent at the highest run level, and `pipe::serve` exits without elevation.

- **Elevated apps.** Windows restricts [simulated input](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) and [window messages](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew) sent to higher-privilege apps. Remaps, Super+drag resizing, and closing an elevated window can fail. Test tiling, pinning, workspace switching, and the recovery shortcut with an elevated app in focus.
- **Windows changes.** Installation would still need administrator rights. Machine-wide policies, restore points, and automatic sign-in would need an elevation prompt or an elevated agent. Keep the fixed catalog of allowed changes and the agent's Windows password prompt. Keep app launches in the normal shell.
- **Storage and recovery.** The agent records workspace assignments, hidden windows, pins, and Windows changes beside the executable in `%ProgramFiles%\aeos`. A normal agent needs writable storage for its own state. Keep privileged recovery records protected and separate.
- **Switching modes.** Require administrator approval to change the elevated sign-in task. Before restarting, restore hidden windows and release pins or verify the next agent can recover them. Test upgrades, uninstall, and offline recovery with changes recorded in both modes.
