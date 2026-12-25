# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Setup

### Accent Color Sync Can Fail on a New Installation

Setup can finish with "Could not apply accent-color. Windows did not retain the change". It happened once with the 1.0.0 RC installer on Windows build 26300. Several more installations from a fresh account worked, and nobody has reproduced it since.

This could be a race. Setup changes light and dark mode right before the accent color, and both changes make Windows update its colors. The agent reads the accent color back once, right after writing it. If Windows is still reacting to the first change and writes a color of its own, that check fails. What Windows writes isn't confirmed.

After a switch between light and dark mode, Aeos now waits until the accent color has stayed the same for half a second before it changes anything else. Nobody has reproduced the failure on purpose, so it isn't clear yet that this fixes it.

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
