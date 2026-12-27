# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Shell and Settings

### Pop-Ups Can Appear Twice After the Shell Loses the Agent

Enable Aeos pop-ups. Make `aeosctl watch` fail while other `aeosctl` commands still reach the agent. In a VM with Nightly 6b5ea37, Windows and Aeos both showed messages sent 21 and 28 seconds after the connection ended. At 36 seconds, only Windows did.

The agent restores Windows banners 15 to 20 seconds after its last check. In `ToastWindow.qml`, the shell asks whether the agent is running only when a reconnect fails. Those attempts come at about 1, 3, 7, 15, and 31 seconds, so the first one after the 20-second limit is late.

### Restoring Notification Access Replays Old Messages

Enable Aeos pop-ups and receive several messages. In Windows Settings > Privacy & security > Notifications, turn "Let apps access your notifications" off and on again. In a VM with Nightly 6b5ea37, Aeos showed every message still in the notification history, one after another, oldest first.

`updateQueue` in `ToastWindow.qml` treats a message as new if its ID wasn't in the previous list. The list is probably still empty when the agent takes over again, so the whole history counts as new. The 1.0.0 RC has the same check but wasn't tested.
