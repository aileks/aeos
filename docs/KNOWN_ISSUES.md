# Known Issues

These are the open bugs. See the [changelog](../CHANGELOG.md) for fixes in each release.

## Shortcuts

### Wrong Window Takes Focus

A shortcut for an app with its own launcher, such as Discord, can give focus to an unrelated window.

1. Focus the app, then press its shortcut. The app reuses its open window.
2. Within five seconds, let another program open a window in the background.
3. Aeos can focus that window.

Discord's shortcut starts `Update.exe`, so Aeos can't tell that Discord is already focused. This comes from code review and hasn't been reproduced.
