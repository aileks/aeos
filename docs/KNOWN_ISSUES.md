# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Multiple Monitors

### Floating Windows Can Stay on the Primary Monitor

Choose Float, open windows on a second monitor, and disconnect it. Reconnect it without moving the windows yourself. The windows can stay on the primary monitor. Repeating the same steps with Main + Stack brought the tiles back.

In a simulation, both layouts assigned the windows to the returning monitor. When the first move was dropped, Main + Stack placed the tiles again after the displays settled. Float made no second attempt. Individual floating windows in tiled layouts use the same code. The cause on physical displays is still unconfirmed.

Potential fix: [`229dd3f`](https://github.com/aileks/aeos/commit/229dd3f4ca02c4abb41909fcbe36e9f33cde524b) repeats the move until the window arrives, up to five times. It still needs a test on two displays, with Float and with a floating window in a tiled layout.

### The Top Bar Can Appear Twice

With a bar on each monitor, disconnect the second monitor. Two bars can briefly appear on the primary monitor.

Qt can move the departing monitor's windows to the primary. waku 0.13.4 waits 1.5 seconds after the last display change before rebuilding the panels. That delay could explain the overlap. It hasn't been reproduced locally on two displays.

Potential fix: [`a8dfd4f`](https://github.com/aileks/aeos/commit/a8dfd4fa2e79e836011fcafaf07cf90080e248fc) hides a bar as soon as its display disconnects. It still needs a test with a bar on each of two displays.

## Notifications

### Aeos Can Read Notification History Twice

When a message arrives, waku schedules a history refresh. Once notification access is set up, `ToastWindow.qml` also requests a refresh when the agent checks the message. The second read may still be needed if Explorer stops or notification access returns.

## When Explorer Stops

### Aeos Pauses for About Five Seconds

In a Windows 11 Home VM, build 26300, run `taskkill /f /im explorer.exe`. Workspaces pause, and the shell can freeze for about two seconds at a time. Aeos starts Explorer after three seconds, and workspaces resume a second later. The bar disappears for less than a second. After a crash in the same VM, Windows restarted Explorer by itself in 0.3 seconds.

Hiding and showing windows needs Explorer. waku 0.13.4 also looks for the Windows taskbar every second on its UI thread, and each check waits while Explorer is gone. It reserves the bar's space only when it creates its windows, so Aeos reloads them once Explorer is back.
