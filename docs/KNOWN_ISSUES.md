# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## When Explorer Stops

These were reproduced in a Windows 11 Home VM, build 26300, with 1.0.0. Open windows on several workspaces, then run `taskkill /f /im explorer.exe`. Windows didn't restart Explorer by itself.

To get back to normal, start `explorer.exe` from PowerShell or Task Manager. If you used the recovery shortcut, also run `& "$env:ProgramFiles\aeos\aeosctl.exe" windows restore` in PowerShell.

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

Run `wakuc status` repeatedly. Three of eight requests took about 2.3 seconds. They took 40 to 150 ms with Explorer running, and again after recovery.

waku 0.13.4 checks the Windows taskbar every second on its UI thread. Without Explorer, each check waits while waku looks for it. Recovery stops the check, so it is the likely cause.
