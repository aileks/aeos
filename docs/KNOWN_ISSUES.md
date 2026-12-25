# Known Issues

See the [changelog](../CHANGELOG.md) for fixes in each release.

## Setup

### Accent Color Sync Can Fail on a New Installation

Setup can finish with "Could not apply accent-color. Windows did not retain the change". It doesn't happen every time.

To reproduce it, use a Windows 11 account that never had Aeos:

1. Run the full 1.0.0 RC installer and select every option.
2. Finish setup.
3. If the accent color was applied, go back to the fresh account and try again.

Evidence from Windows build 26300:

- One installation failed with this message.
- Another one with the same installer logged "Sync accent color with theme: Done", 0.8 seconds after the light and dark mode change.

This could be a race. Both changes make Windows update its colors, so Windows may write its own accent color before Aeos checks the one it wrote. That isn't confirmed.
