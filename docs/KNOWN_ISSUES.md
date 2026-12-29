# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## When Explorer Stops

### Aeos Pauses for About Seven Seconds

In a Windows 11 Home VM, build 26300, run `taskkill /f /im explorer.exe`. Workspaces pause, and the shell can freeze for about two seconds at a time. Aeos starts Explorer after three seconds, and workspaces resume a second later. Then the bar disappears for about two seconds.

Hiding and showing windows needs Explorer. waku 0.13.4 also looks for the Windows taskbar every second on its UI thread, and each check waits while Explorer is gone. It reserves the bar's space only when it starts, so Aeos restarts it once Explorer is back.
