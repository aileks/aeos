# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Setup

### Accent Color Sync Can Fail on a New Installation

Potential fix: [a95321c](https://github.com/aileks/aeos/commit/a95321cc8b5e70f8e846747258fc80ea061a55f1)

Setup can finish with "Could not apply accent-color. Windows did not retain the change". It happened once with the 1.0.0 RC installer on Windows build 26300. Several more installations from a fresh account worked, and nobody has reproduced it since.

This could be a race. Setup changes light and dark mode right before the accent color, and both changes make Windows update its colors. The agent reads the accent color back once, right after writing it. If Windows is still reacting to the first change and writes a color of its own, that check fails. What Windows writes isn't confirmed.

After a switch between light and dark mode, Aeos now waits for the accent color to stay the same for half a second, up to three seconds total. A test covers a delayed color change. The installation failure hasn't been reproduced, so the cause is still uncertain.

This loop repeats both changes 20 times. It didn't reproduce the failure in a virtual machine, but it may on another PC. The screen flashes between light and dark. It prints a line for each failure:

```powershell
$ctl = "$env:ProgramFiles\aeos\aeosctl.exe"
foreach ($n in 1..20) {
    foreach ($step in 'revert accent-color', 'revert windows-mode', 'apply windows-mode', 'apply accent-color') {
        $verb, $change = $step -split ' '
        $reply = & $ctl $verb $change --json | ConvertFrom-Json
        if (!$reply.ok) { "Round $n, ${step}: $($reply.error)" }
    }
}
```

Two lines in `agent.log` help here:

- "Windows changed the accent color with the mode" means Windows did write its own color after the mode changed, and Aeos waited for it.
- "Windows kept" follows a failure. It shows the colors Windows kept and the ones Aeos wrote.

## Windows and Workspaces

### Workspaces Can Stay Off After a Failed Window Recovery

Potential fix: [bf597a7](https://github.com/aileks/aeos/commit/bf597a7c1cccf04086e8d709c946bf6ff41721f3)

If the agent crashes and one window can't be recovered when it starts again, workspaces stay off until the next sign-in. A floating window of an app that stopped responding can cause this.

To reproduce it:

1. Float Notepad beside a tiled window.
2. In Resource Monitor, suspend Notepad.
3. End `aeos-agent.exe` as administrator, then start the "Aeos agent" task.
4. Run `aeosctl status`. It says workspaces couldn't start.

The agent now retries recovery with up to 60 seconds between attempts. Local tests cover stalled windows and restoring previous workspaces. On a restorable desktop, resume Notepad and check that the workspaces return without another sign-in.

## Settings

### One Unreadable Setting Hides Every Setting in Settings > Windows

Potential fix: [768cf6c](https://github.com/aileks/aeos/commit/768cf6cc3e34e36100da9987958bd46584953f85)

If Aeos can't read one Windows setting, such as a registry value of the wrong type, Settings > Windows shows an error and no settings.

Use a disposable VM with a snapshot. The following command replaces any existing value. Run it in the VM and open Settings > Windows.

```powershell
New-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name DisallowShaking -PropertyType String -Value x -Force
```

Local tests show that only "Aero Shake" becomes unavailable and that "Apply all" reports skipped settings separately from write failures. Verify this on an installed build. Restore the VM snapshot afterward and check that the setting is available again.
