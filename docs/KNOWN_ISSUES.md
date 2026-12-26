# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Performance

### Typing a Day Note Rewrites Every Note

Open Calendar and type in "Day note" with a large `notes.json`. Each edit makes `LocalStore.update` reload the file, validate all dates and notes, and write the whole file on the UI thread.

With 1,000 characters per saved day, the median time per edit in the Qt test harness was 11 ms for 365 days, 29 ms for 1,000 days, and 58 ms for 2,000 days. These timings cover `Agenda.saveNote` with the test file service. They exclude drawing the calendar.

### The Shell Requests Every Shortcut While Idle

Leave the installed shell idle with Settings closed. Every 15 seconds, `ToastWindow` checks whether the agent is running by requesting every shortcut. The agent builds the list while holding the lock the keyboard hook needs. The shell then compares the lists as JSON.

In one minute after startup, a Qt test with a responsive agent counted four `aeosctl keys` requests and four notification checks with pop-ups disabled. With pop-ups enabled, it counted four shortcut requests and 12 notification checks. The test counted requests to a stand-in, so it didn't measure process startup or CPU use.

### Checking Update Status Hashes the Bundled Assets

Run `aeos-update.exe status --json` with no known update. Before looking for an update to describe, `Updater::begin` hashes the waku package, the font, and every wallpaper.

With the x64 updater and 47.7 MB of assets in a temporary folder, the median of 11 warm runs was 38 ms. With the files absent it was 14 ms. Both returned no update.

### Checking Many Custom Shortcuts Can Delay Keyboard Input

Change the modifier in Settings > Keys with many custom actions. The agent holds the keyboard hook's bindings lock while `keys::resolve` scans the list for each action and each override.

In an optimized Rust test with one disabled binding per custom action, resolution averaged 0.04 ms for 100 actions, 1.7 ms for 1,000, and 32 ms for 5,000. These are stress test timings for validation alone.

## Updates

### The Updater Can Install a Different Build Than the One Shown

Leave the install prompt open for one build. Download a newer build on the same channel with `aeosctl update download`, then click "Install now" in the old prompt.

The shell passes `install --confirm` without the commit it showed. The updater uses the current download. It still verifies the package and asks for administrator approval.

In a shell test, clicking "Install now" for Beta 10 while a status request was pending queued the install. The reply reported Beta 11, and the shell sent the install command without asking again. The test stopped before setup.

### The First Status Reply Can Show the Wrong Update Channel

With "Automatic install" on and a Beta update downloaded, switch to Nightly while the shell's first status request is running. In a shell test, the saved channel was Nightly but the page still showed Beta and the shell offered to install the Beta update.

`Updates.qml` only requests a fresh status after a channel change if it already has a status. That leaves the first reply in effect until another check.

### Update Controls Can Stay Hidden After a Successful Retry

Open Settings > Updates and simulate a status error marked as permanent. Fix the cause and reopen the page. In a shell test, the next status request succeeded, but "Access denied" stayed on screen in place of the controls.

The successful reply updates the build details without clearing `Updates.unavailable`. This also prevents automatic checks until the shell reloads.

### Checking Status Deletes Unrelated Executables in the Update Folder

In a temporary profile with no downloaded update, put a dummy file named `unrelated.exe` in `%LOCALAPPDATA%\aeos\update`. Running `aeos-update.exe status --json` deleted it. When no valid download manifest is available, `clear_download` removes every file with the `.exe` extension there.

## Logs

### "Save Logs" Includes Unrelated Files

Put a dummy text file and a file named `status.json` in `%LOCALAPPDATA%\aeos\logs` in a test profile. Save the logs and inspect the zip before sharing it.

In an isolated archive test, the zip contained the text file, and the second file replaced the status report. `log_archive.rs` copies every file in that folder after writing the report. The zip stays on the PC.

### Choosing "Disabled" Again Doesn't Retry a Failed Log Change

In Settings > Logs, switch from "Basic" to "Disabled" and simulate a failure updating the startup task. The setting is saved, but the old task can still start waku with logging enabled at the next sign-in.

In a shell test, choosing "Disabled" again didn't run `user.ps1` a second time. `Logs.qml` only updates the task when the pending state changes. Switching back to "Basic" succeeded but left the error visible.

## Setup

### Accent Color Sync Can Fail on a New Installation

Potential fix: [a95321c](https://github.com/aileks/aeos/commit/a95321cc8b5e70f8e846747258fc80ea061a55f1)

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

## Windows and Workspaces

### Leaving Fullscreen Can Put a Window on the Wrong Display

Potential fix: [b43ab54](https://github.com/aileks/aeos/commit/b43ab543f64fb3442ee1c275bfb83f84b6e0c50a)

If a floating window changes displays while it's fullscreen, it goes back to its old position when it leaves fullscreen. If that display is gone, the window can end up off the screen.

To reproduce it with two displays:

1. Float a window and press Mod+F.
2. Move it to the other display with Mod+Shift+arrow, or disconnect its display.
3. Press Mod+F again.

A test of the workspace logic showed the wrong position. The fix hasn't been tried with two real displays.

### Leaving Fullscreen Moves a Window That Spans Two Displays

Place a floating window across the edge between two displays. Press Mod+F twice without moving it. Aeos fits the whole window onto one display even though the work area stayed the same.

With two simulated 1000 x 800 displays side by side, a 300-pixel-wide window starting at x = 800 moved 100 pixels left. `toggle_fullscreen` calls `moved_between` even when both work areas are identical.

### Tiles Can Block a Floating Window From Moving to Another Display

On the left display, tile two windows in "Main + Stack". Float a third window, press Mod+F, then press Mod+Shift+Right. The window stays on the left display.

In a test with two simulated displays, `neighbor` picked the tile on the right under the fullscreen window. `move_direction` rejected the swap because the window was floating and never tried the other display.

### Workspaces Can Stay Off After a Failed Window Recovery

Potential fix: [bf597a7](https://github.com/aileks/aeos/commit/bf597a7c1cccf04086e8d709c946bf6ff41721f3)

If the agent crashes and one window can't be recovered when it starts again, workspaces stay off until the next sign-in. A floating window of an app that stopped responding can cause this.

To reproduce it:

1. Float Notepad beside a tiled window.
2. In Resource Monitor, suspend Notepad.
3. End `aeos-agent.exe` as administrator, then start the "Aeos agent" task.
4. Run `aeosctl status`. It says workspaces couldn't start.

This was found by reading the code. The fix hasn't been tried on an installed build.

## Settings

### An Unreadable Accent Setting Can Block Recovery

With accent sync recorded, a read error for `HKCU\Control Panel\Desktop\AutoColorization` prevents the agent from loading the current account's entire Windows changes journal. "Revert all" skips those changes. The notification watchdog also needs this journal to restore Windows banners.

In a Rust test, the journal already contained all six accent values. Making `automatic_accent` return an error still stopped `State::user_from` before it could check whether the record needed upgrading. This happens before the agent can report errors for individual settings.

### A Failed Wallpaper Change Can Stop the Request Thread

Start with a slideshow and no saved wallpaper. If the first attempt to set a picture fails and the slideshow is still running, the agent can drop the confirmation request without replying.

A Rust test simulated `NotRestorable` when reading the unchanged background. `confirm_wallpaper` removed the pending record, saved the journal, then panicked when it looked up the record it just removed.

### "Revert All" Shows Internal Setting Names on Failure

In Settings > Windows, use "Revert all" and have the agent report a failed restore. In a shell test, the error still said `edge-arrange` after the rows refreshed. The setting is called "Snap at screen edges".

`WindowsStatus.qml` starts the `config` request before checking which command failed, so it skips the code that formats the list of failed settings.

### One Unreadable Setting Hides Every Setting in Settings > Windows

Potential fix: [768cf6c](https://github.com/aileks/aeos/commit/768cf6cc3e34e36100da9987958bd46584953f85)

If Aeos can't read one Windows setting, such as a registry value of the wrong type, Settings > Windows shows an error and no settings.

To reproduce it, run this and open Settings > Windows:

```powershell
New-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name DisallowShaking -PropertyType String -Value x -Force
```

To undo it, run this:

```powershell
Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' -Name DisallowShaking
```

This was found by reading the code. The fix hasn't been tried on an installed build.
