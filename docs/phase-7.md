# Phase 7: Sign-In

Status: planned. See [development](../DEVELOPMENT.md).

## Goal

Get from boot to the desktop faster, with a sign-in screen that matches the theme. Every change is optional and starts unchecked.

## Scope

- **Skip the lock screen** and go straight to sign-in.
- **Automatic sign-in** at boot. It needs Windows' "only allow Windows Hello sign-in" setting turned off. It is less secure, and Settings says so beside the toggle.
- **Themed sign-in screen:** the sign-in screen shows the theme's wallpaper, the same image as the desktop and lock screen ([Phase 6](phase-6.md)).

## APIs Used

- `LsaOpenPolicy` and `LsaStorePrivateData` store the sign-in password as an LSA secret, the way Sysinternals [Autologon](https://learn.microsoft.com/en-us/sysinternals/downloads/autologon) does. It is never stored in plain text.
- The rest are registry and policy values.

## Design Notes

- Windows' policy for skipping the lock screen only works on Enterprise and Education. Home and Pro need another method.
- Reverting automatic sign-in deletes the stored secret.

## Done When

- Each option works across a reboot and reverts cleanly.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled: automatic sign-in stays, as an opt-in with a security warning.
- Still to settle: the lock screen method for Home and Pro.
