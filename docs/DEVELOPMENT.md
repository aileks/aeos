# Development

This document tracks development progress and the roadmap to 1.0.

## Status

Phase 9 is finished. Aeos is [in beta](#releases). [Beta 7](release-notes/1.0.0-beta.7.md) is the latest release. It adds BSP controls, automatic workspace recovery, and changes to `aeosctl`. See the [unreleased changes](release-notes/unreleased.md) for what comes next.

Aeos targets the waku release in [`installer/WAKU_VERSION`](../installer/WAKU_VERSION). Use [Keys](KEYS.md), the [disclaimer](../INSTALL.md#disclaimer), and the [upgrade instructions](../INSTALL.md#upgrades) for current behavior.

## Local Checks

Run `tools/dev.sh check` from Git Bash or MSYS2. See [Verification](../AGENTS.md#verification) for dependencies. Record local results and pending installed tests in `docs/CHECKS.md`. Git ignores that file.

On a development build, use `aeosctl status` to check the agent, shell, shortcuts, and workspaces. Use `aeosctl config` for Windows settings. Scripts that read JSON need `--json`. Beta 6 lists Windows settings under `status` and prints JSON by default.

## Phases

| Phase | State | Notes |
| --- | --- | --- |
| Phase 0: Structure and Docs | ✓ Finished | |
| Phase 1: Daily Driver | ✓ Finished | Beta 2 adds optional Aeos notification pop-ups. |
| Phase 2: Polish | ✓ Finished | Phase 3 moved the settings window into Central Command. |
| Phase 3: Extras | ✓ Finished | Phase 6 replaced the wallpaper remembered per theme with a bundled wallpaper per theme. |
| Phase 3.5: Shell Polish | ✓ Finished | |
| Phase 4: Keys, Mouse, and Windows Panels | ✓ Finished | Hiding Windows' volume and brightness flyout is not built. |
| Phase 5: Debloat and Privacy | ✓ Finished | |
| Phase 6: Theme Sync, Focus Border, and Wallpapers | ✓ Finished | Square corners and themed title bars moved here from code injection. Hiding title bars still waits for injection. |
| Phase 7: Sign-In, Hotkeys, and UI Cleanup | ✓ Finished | Automatic sign-in is available only in Settings for local accounts with passwords. |
| Phase 8: Aeos Workspaces and Tiler | Built | Windows are placed with `SetWindowPos` alone, without `DeferWindowPos`. The launcher also lists Steam games and Start Menu apps waku hides. |
| Phase 9: Hardening | ✓ Finished | Remaining reports are tracked in [Known Issues](KNOWN_ISSUES.md). |
| After 1.0 | Planned | Code injection with Aeos's own Rust injector, hidden title bars, focus follows mouse run by Aeos instead of Windows' setting, shell mode (Aeos instead of Explorer), hiding Windows' volume and brightness flyout, and research into the cursor theme, sound scheme, and system font. |

The agent's foundations were built with phase 1, the keyboard hook with phase 2, the mouse hook and optional groups with phase 4, and the window manager with phase 8.

## Releases

Aeos follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html). See the [versioning rules](../AGENTS.md#versioning). GitHub Actions builds both x64 and ARM64 releases.

To cut a new version:

1. Set the version in the `[workspace.package]` table of `agent/Cargo.toml`, then run `cargo update --workspace` in `agent/`.
2. Rename `docs/release-notes/unreleased.md` to `docs/release-notes/<version>.md` and check it against the changes since the previous release. Start a fresh `unreleased.md` for the next release. Run `tools/dev.sh check` and commit.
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

After 1.0, a planned-features doc tracks what comes next.

## Known Issues

Bugs, review findings, and earlier unexplained reports are in [KNOWN_ISSUES.md](KNOWN_ISSUES.md).
