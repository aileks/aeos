# Known Issues

These are the main quirks you might run into in the current version of Aeos. For fixes shipped in each release, see the [changelog](../CHANGELOG.md).

## Launcher

### New Steam Games Can Be Missing

Create a Steam game shortcut in the Start Menu while Aeos is running. The game may be missing from launcher searches until another shortcut changes or Aeos restarts.

Local tests reproduced this when Steam created its Start Menu folder after startup or finished writing the shortcut after Aeos first read it.

Potential fix: [85b0b8b](https://github.com/aileks/aeos/commit/85b0b8b9ff482c25efdc8cc64b4ad155ccced3b2). Both cases still need verification on an installed build.

## Multiple Monitors

### Disconnecting a Monitor Can Leave a Brief Gap

If you have a bar on more than one monitor and unplug a secondary display, windows on your primary monitor may shift down by the height of a bar for about a second before settling back into place.

Aeos hides the disconnected monitor's bar right away, but waku 0.13.4 briefly reserves space for two bars on the primary screen until it finishes rebuilding them. Visually you'll still only see one bar, just a momentary gap below it.

There is also a theoretical edge case if you use two monitors of the exact same model: because Qt identifies displays by model name and Aeos uses that name to decide which bar to hide, both bars could stay visible briefly. This hasn't been confirmed on real hardware yet.

## When Explorer Stops

### Aeos Pauses for About Five Seconds

If Windows Explorer is force-closed or stops responding, workspaces pause and the shell may freeze in brief two-second intervals until Explorer comes back. When Explorer crashes on its own, Windows usually restarts it in under a second. If it doesn't, Aeos restarts Explorer after three seconds, and workspaces resume about a second later. The bar may blink out for less than a second while it reloads.

This happens because hiding and showing workspace windows relies on Explorer, and waku 0.13.4 checks for the Windows taskbar every second on its UI thread—each check stalls while Explorer is gone. Because waku only reserves screen space for the bar when its windows are created, Aeos reloads the bar once Explorer is running again.
