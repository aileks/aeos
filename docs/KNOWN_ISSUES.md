# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Workspace Shortcuts Stall While a Game Loads

Start Path of Exile 2, switch workspaces within a few seconds of its window opening, and switch again while the game loads. Aeos can take several seconds to catch up.

On 1.0.0, the detailed agent log showed four shortcuts queued immediately. A request for the window list took 3,434 ms. Aeos then switched through three workspaces in 42 ms. The log didn't show which call held up the window manager.

## When Explorer Stops

These were reproduced in a Windows 11 Home VM, build 26300, with 1.0.0. Open windows on several workspaces, then run `taskkill /f /im explorer.exe`. Windows didn't restart Explorer by itself.

To get back to normal, start `explorer.exe` from PowerShell or Task Manager. Workspaces resumed by themselves 31 seconds later. If you used the recovery shortcut, also run `& "$env:ProgramFiles\aeos\aeosctl.exe" windows restore` in PowerShell.

### Workspaces Get Stuck

Switch to another workspace. Aeos shows the new workspace, pauses with "Class not registered (0x80040154)", and refuses to switch again. Windows on the other workspaces stay hidden.

Hiding and showing windows needs Explorer. `Manager::switch` changes the active workspace before `hide_others` fails, so the pause keeps the new one. `Manager::resume` retries, but it can't succeed until Explorer is back.

### The Recovery Shortcut Leaves Windows Hidden

Press Win+Ctrl+Alt+Backspace. Three hidden windows stayed hidden, and `aeosctl status` said "Couldn't recover 4 windows." The fourth was already visible. No desktop or taskbar appeared.

`hidden::recover` needs Explorer too, and nothing starts it. Recovery also stops the window manager, so the windows stay hidden after Explorer returns. `windows restore` brought back at least two of the three.

### Recovery Leaves the Windows Taskbar on Auto-Hide

Press Win+Ctrl+Alt+Backspace, then start `explorer.exe`. The taskbar comes back with auto-hide on, even if it was off before Aeos started.

waku 0.13.4 turns auto-hide on while it hides the taskbar. On recovery, it asks Explorer to turn it off again, then deletes its record of the change without checking the result. To turn it off, use Windows Settings > Personalization > Taskbar.

### The Shell Freezes for About Two Seconds at a Time

Run `wakuc status` repeatedly. Three of eight requests took about 2.3 seconds. They took 40 to 150 ms with Explorer running, and again after recovery. A later test had no freezes, probably because the taskbar was already on auto-hide when Aeos started.

waku 0.13.4 checks the Windows taskbar every second on its UI thread. Without Explorer, each check waits while waku looks for it. Recovery stops the check, so it is the likely cause.

### The Bar Loses Its Reserved Space

Start `explorer.exe` again. The work area began 30 pixels from the top before, and at 0 afterward. Desktop icons and windows that aren't tiled can end up under the bar. Tiles still stay below it. Sign out and in to fix it.

waku 0.13.4 registers the bar with Explorer once. It doesn't register again when Explorer restarts.

## When the Shell Stops

### Nothing Restarts the Shell, and the Taskbar Stays on Auto-Hide

In the same VM, run `taskkill /f /im waku.exe`, then press Win+Ctrl+Alt+Backspace. Hidden windows came back. The bar disappeared, and the Windows taskbar stayed on auto-hide, so it looked missing. `aeosctl status` said "Last action failed: The system cannot find the file specified. (os error 2)". The shell still wasn't running almost three minutes later. Open Start to reach the taskbar. Sign out and in to get Aeos back.

waku turns auto-hide on, and only waku turns it off again. The agent asks it to through a pipe that is gone once waku stops, and doesn't try anything else. The `waku` task in Task Scheduler allows three retries, but it didn't restart waku.
