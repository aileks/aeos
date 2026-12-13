# Phase 9: Hardening

Status: planned. See [development](DEVELOPMENT.md).

## Goal

Prove that everything built so far works on real hardware, then release 1.0, the feature-complete version, through a beta and a release candidate.

## Scope

- Verify every item in the [Needs Testing](DEVELOPMENT.md#needs-testing) list on x64 and ARM64.
- Fix every [known issue](DEVELOPMENT.md#known-issues), including reinstalls and upgrades overwriting user settings.
- Turn Windows notification banners off once Aeos toasts are shown to receive every notification.
- Test `aeosctl revert-all --offline` in Safe Mode.
- Set up GitHub CI to build and publish the releases.
- **Buttons look like buttons.** Across the shell, controls you can click are clearly different from plain text.
- **Animations are cleaned up,** so transitions are consistent and don't stutter or jump.

### Release Schedule

1. **Beta.** Released for the first full week of using Aeos as the only desktop, with no fallback to Explorer's taskbar.
2. **Release candidate.** Released after the first week, with the fixes it needed. A second full week of use follows.
3. **1.0.** Released once every bug found in the beta and the release candidate is fixed.

## APIs Used

- GitHub Actions on Windows runners builds the agent and the installers for x64 and ARM64, and attaches them to a GitHub release.

## Design Notes

- Bugs found here are fixed here. New features wait for after 1.0.
- CI runs the same checks as `tools/dev.sh check` before it builds a release.
- After 1.0:
  - The phase docs are cleared from `docs/`. A single planned-features doc tracks what comes next.
  - Every commit gets a type prefix (`feat`, `fix`, `docs`, and so on).

## Done When

- The Needs Testing list is empty, and the Known Issues list is empty.
- Banners are off, and Aeos toasts show every notification.
- Safe Mode recovery works.
- The beta and the release candidate each pass a full week of use.
- CI publishes the 1.0 release.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled: the checks above gate 1.0. Releases go beta, then release candidate, then 1.0, each built by GitHub CI.
- Settled: buttons are made clearly different from text, and animations are cleaned up, before the beta.
- Still to settle: version numbers and tags for the beta and the release candidate, and how the CI workflow gets the waku MSIX and the wallpapers.
