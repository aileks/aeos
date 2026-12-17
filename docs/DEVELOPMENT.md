# Development

This document tracks development progress and the roadmap to 1.0.

## Status

Phase 9 is finished. Aeos is [in beta](#releases). [Beta 3](release-notes/1.0.0-beta.3.md) fixes installer recovery, workspace selection at sign-in, window placement below the bar, and reopening Central Command.

Aeos targets the waku release in [`installer/WAKU_VERSION`](../installer/WAKU_VERSION). Earlier phase docs describe the work at the time. Use [Keys](KEYS.md), [Windows changes](os-changes.md), and the [upgrade instructions](../README.md#upgrades) for current behavior.

## Phases

| Phase | State | Notes |
| --- | --- | --- |
| [Phase 0: Structure and Docs](phase-0.md) | ✓ Finished | |
| [Phase 1: Daily Driver](phase-1.md) | ✓ Finished | Beta 2 adds optional Aeos notification pop-ups. |
| [Phase 2: Polish](phase-2.md) | ✓ Finished | Phase 3 moved the settings window into Central Command. |
| [Phase 3: Extras](phase-3.md) | ✓ Finished | Phase 6 replaced the wallpaper remembered per theme with a bundled wallpaper per theme. |
| [Phase 3.5: Shell Polish](phase-3.5.md) | ✓ Finished | |
| [Phase 4: Keys, Mouse, and Windows Panels](phase-4.md) | ✓ Finished | Hiding Windows' volume and brightness flyout is not built. |
| [Phase 5: Debloat and Privacy](phase-5.md) | ✓ Finished | |
| [Phase 6: Theme Sync, Focus Border, and Wallpapers](phase-6.md) | ✓ Finished | Square corners and themed title bars moved here from code injection. Hiding title bars still waits for injection. |
| [Phase 7: Sign-In, Hotkeys, and UI Cleanup](phase-7.md) | ✓ Finished | Automatic sign-in is available only in Settings for local accounts with passwords. |
| [Phase 8: Aeos Workspaces and Tiler](phase-8.md) | Built | Windows are placed with `SetWindowPos` alone, without `DeferWindowPos`. The launcher also lists Steam games and Start Menu apps waku hides. |
| [Phase 9: Hardening](phase-9.md) | ✓ Finished | Open issues moved to the beta week. |
| [After 1.0](os-changes.md#after-10) | Planned | Code injection, shell mode, and research items. |

Each note is also in [DECISIONS.md](DECISIONS.md#phases) with its reason.

The agent's parts are in [os-changes.md](os-changes.md): [agent foundations](os-changes.md#agent-foundations), built with phase 1, the [keyboard hook](os-changes.md#keyboard-hook), built with phase 2, and the mouse hook and optional groups, built with [phase 4](phase-4.md), and the [window manager](os-changes.md#window-manager), built with [phase 8](phase-8.md).

## Releases

Aeos follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html). See the [versioning rules](../AGENTS.md#versioning). GitHub Actions builds both x64 and ARM64 releases.

To cut a new version:

1. Set the version in the `[workspace.package]` table of `agent/Cargo.toml`, then run `cargo update --workspace` in `agent/`.
2. Rename `docs/release-notes/unreleased.md` to `docs/release-notes/<version>.md` and check it against the changes since the previous release. Run `tools/dev.sh check` and commit.
3. Push the commit to main. Tag it with `git tag -m "release beta <number>" v<version>` and push the tag. Use `release rc` for the RC and `release <version>` for a final release.
4. Wait for [Windows build](../.github/workflows/build.yml) to create the draft release with both installers. Its title is "Aeos Beta <number>", "Aeos RC", or "Aeos <version>" for a final release. Check it, then publish it.

Count the published `v1.0.0-beta` as Beta 1. Use `v1.0.0-beta.2`, then `v1.0.0-beta.3`, and so on. Each tag and release is permanent. Retry a failed upload on the original workflow run to add missing installers to its draft.

The road to 1.0:

1. Use `1.0.0-beta` as the only desktop for a full week, without Explorer's taskbar. Start with recovery and confirm the [known issues](KNOWN_ISSUES.md).
2. Fix the bugs found in that week.
3. Add automatic updates. Not planned yet.
4. Publish a single `1.0.0-rc` on GitHub. Record every issue reported by the maintainer or testers in [KNOWN_ISSUES.md](KNOWN_ISSUES.md) with reproduction steps. Log verified fixes in the draft release notes and remove them from the issue list.
5. The maintainer fixes and tests on local branches. Push fixes to main only after they pass local testing. Release `1.0.0` when a local build passes verification for every reported bug.

Use type prefixes for commits now. For bugs, use `fix:` followed by the exact bug fixed. See the [commit rules](../AGENTS.md#git).

After 1.0, replace the phase docs with one planned-features doc.

## Known Issues

Bugs, review findings, and earlier unexplained reports are in [KNOWN_ISSUES.md](KNOWN_ISSUES.md).
