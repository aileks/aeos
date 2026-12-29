# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Multiple Monitors

### Disconnecting a Monitor Can Leave a Brief Gap

With a bar on each monitor, disconnect the second monitor. For about a second, the primary monitor can reserve space for two bars, so windows can shift down by the height of a bar and back.

Aeos hides the departing monitor's bar, but waku 0.13.4 keeps reserving space for it on the primary until it creates the bars again. A tester's log showed 60 pixels reserved instead of 30 after both of two disconnects. They saw only one bar.

Aeos compares monitor names to tell which bar to hide, and Qt names monitors by model. With two monitors of the same model, both bars may still appear. That comes from the code and hasn't been tested.

## When Explorer Stops

### Aeos Pauses for About Five Seconds

In a Windows 11 Home VM, build 26300, run `taskkill /f /im explorer.exe`. Workspaces pause, and the shell can freeze for about two seconds at a time. Aeos starts Explorer after three seconds, and workspaces resume a second later. The bar disappears for less than a second. After a crash in the same VM, Windows restarted Explorer by itself in 0.3 seconds.

Hiding and showing windows needs Explorer. waku 0.13.4 also looks for the Windows taskbar every second on its UI thread, and each check waits while Explorer is gone. It reserves the bar's space only when it creates its windows, so Aeos reloads them once Explorer is back.
