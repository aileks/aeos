# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Shell and Settings

### Pop-Ups Can Appear Twice After the Shell Loses the Agent

Enable Aeos pop-ups. Make `aeosctl watch` fail while other `aeosctl` commands still reach the agent. In a VM with Nightly 6b5ea37, Windows and Aeos both showed messages sent 21 and 28 seconds after the connection ended. At 36 seconds, only Windows did.

The agent restores Windows banners 15 to 20 seconds after its last check. In `ToastWindow.qml`, the shell asks whether the agent is running only when a reconnect fails. Those attempts come at about 1, 3, 7, 15, and 31 seconds, so the first one after the 20-second limit is late.

Potential fix: [52769f6](https://github.com/aileks/aeos/commit/52769f6c318cf3947547f763ad98c4128403e419)
