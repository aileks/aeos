# AGENTS.md

Rules and orientation for AI agents working on Aeos. Read this before you change anything.

> [!IMPORTANT]
> **Keep this file and [CLAUDE.md](CLAUDE.md) up to date.** When your work changes the repo layout, adds or moves a doc, changes a rule, or settles a decision that affects how agents should work, update AGENTS.md in the same change. CLAUDE.md only imports AGENTS.md; change it only if that import or a Claude-specific note needs to change. An out-of-date AGENTS.md is a bug.

## About Aeos

Aeos is a desktop shell for **Windows 11 only**, written in QML on [waku](https://github.com/JanDeDobbeleer/waku), a Quickshell-compatible shell runtime for Windows. It is built in phases toward a full desktop replacement.

Windows 11 x64 is available for development. Run safe local checks first. Coordinate disruptive tests with the maintainer. Start installed testing with recovery on a restorable desktop. Record unavailable hardware and untested cases separately from passes.

Start trials with the [trial flags](docs/DEVELOPMENT.md#starting-a-trial), which keep window titles reachable, and stop them afterward. A trial has temporary storage but can still reach an installed agent.

## Project Layout

### Docs

| File | What it holds |
| --- | --- |
| [README.md](README.md) | What Aeos is, short warnings, the release and Nightly badges, the tools and commands for local development, and credits for bundled software, themes, and wallpapers. When a bundled item or its source changes, update both the README and `modules/Aeos/Overlays/credits.js`. |
| [INSTALL.md](INSTALL.md) | For users: the full **disclaimer** about the changes Aeos makes to Windows, risks, installing, upgrades, updates, recovery, and uninstall. |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | For developers: trial runs, installer builds, and installer testing. Keep these out of INSTALL.md. |
| [CHANGELOG.md](CHANGELOG.md) | One entry per released version, newest first. Release builds and GitHub releases read their notes from it. |
| `docs/unreleased.md` | Draft notes for the next release. Git ignores this file. Create it if missing. Use short bullets under New Features and Fixes. |
| `docs/CHECKS.md` | Pending tests, then local check results by topic. Git ignores this file. Create it if missing. Replace a result when a newer one covers it. |
| `docs/EXPERIMENTAL.md` | The local plan for work after 1.0. Git ignores this file. |
| [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md) | Open issues grouped by topic, with reproduction steps and evidence. Cite report sources only when they are GitHub issues. Keep audit dates out of the list. |
| [LICENSE](LICENSE) | GPL-3.0, which covers all of Aeos. |
| [docs/KEYS.md](docs/KEYS.md) | The default key bindings. Update it whenever a binding changes. |

### Code

```
shell.qml                  entry point: ShellRoot, panels, widget placement
theme.qml                  ThemeSpec for what waku draws itself, filled from Colors and Tokens
modules/Aeos/Theme/        Colors.qml (active theme by role), themes.js (built-in themes), Tokens.qml (type and sizes), WindowCorners.qml (square corners)
modules/Aeos/Bar/          bar widgets
modules/Aeos/Settings/     settings, widget selection, date and time formats, Keys page logic (bindings.js), aeosctl requests (AgentProcess), and opening panels (Surfaces)
modules/Aeos/Services/     tasks, notes, timer, weather, wallpaper, hotkey and Windows status, the agent's workspaces (WorkspaceState), Steam games and Start Menu apps waku misses for the launcher, the Aeos version, update scheduling (Updates, with its rules in updates.js), the logging choice (Logs), and local storage (LocalStore)
modules/Aeos/Ui/           shared controls including IntegerSetting, current weather, the month grid, and transitions
modules/Aeos/Overlays/     launcher, power menus, notification center, toasts, Central Command and its settings pages, the credits on the About page (credits.js), the update pop-up and release notes, window switcher, workspace overview, and the shortcut list
defaults.json              shipped settings
wallpapers/<family>/       wallpapers that ship with Aeos (Dustveil's lives here; the rest are downloaded at build time)
icons/                     the Aeos icon: aeos.svg is the source, and tools/icon.py generates aeos.ico from it
tools/dev.ps1              PowerShell 7 setup, trial runs, checks, and installer builds
tools/build.ps1            downloads the packages, builds the agent, and compiles both installers
tools/release.ps1          rules for versions, notes, packages, signing, and publishing, shared with CI
tools/lint.ps1             qmlformat and qmllint against waku's type files
tools/icon.py              renders icons/aeos.svg to icons/aeos.ico with PySide6
tests/test.py              PySide6 tests for settings, themes, notifications, agenda, timer, weather, calendar, launcher, workspace, pop-up, update, and key logic, and that the README and About page credit the same projects
tests/fake_waku.py         stand-ins for waku, so tests/test.py can load the real modules without it
tests/test-setup.ps1       tests for elevated and per-user setup, uninstall, and the installer's checks
tests/test-upgrade.ps1     tests that interrupt upgrades, rollbacks, and recovery
tests/test-release.ps1     tests for tools/release.ps1
agent/                     Rust workspace for aeos-agent-core, aeos-agent, aeosctl, and aeos-update. aeos-update finds, checks, downloads, and starts updates. aeosctl update runs it. Its trusted keys are in aeos-update/update-keys.txt. Layouts, BSP splits, and workspaces live in aeos-agent-core/src/{layout,bsp,workspaces}.rs. Windows operations live in aeos-agent/src/wm/. The agent connection lives in aeos-agent/src/pipe.rs. The agent writes logs in log.rs. log_archive.rs lists the files aeosctl logs can include.
installer/                 only what goes into the installers: Inno Setup, the waku release Aeos targets (WAKU_VERSION), the checks before setup (prepare.ps1), current choices (options.ps1), shared receipt validation (receipt.ps1), upgrade backup and restore (upgrade.ps1), checks for the files an update installer leaves out (assets.ps1), elevated setup, and per-user setup
.github/workflows/build.yml  Windows checks, installers, signing, and publishing for pushes to main and manual builds. See Continuous Integration
```

Keep `installer/` for files that go into the installers. Put development, build, and release scripts in `tools/` and tests in `tests/`. Rust tests stay with their crates.

The repo root is the waku config home. waku puts `<config home>/modules` on the QML import path. Aeos uses named modules under `modules/Aeos/<Area>/`, each with a `qmldir`. Use `Preferences.configHome` for paths. On the pinned release `S.Shell.configHome` can ignore the CLI flag.

### waku References

- waku's docs, pinned to the target release: `https://github.com/JanDeDobbeleer/waku/blob/v<WAKU_VERSION>/docs/` (start with `shells.md`, `architecture.md` and `wiki/QML-reference.md`).
- waku's type files: `~/.cache/aeos/waku-<version>/`, with the version from `installer/WAKU_VERSION`, after `tools/lint.ps1` has run once. If set, `XDG_CACHE_HOME` replaces `~/.cache`. The cache contains the `qmldir`, `.qmltypes`, and QML sources of `waku`, `waku.services`, and `waku.widgets`.
- waku's built-in widgets (`src/features/*/qml/*.qml` in the waku repo at the pinned tag) are the best examples of how each service is used.

**Check waku APIs against the type files or the source at the pinned tag, not from memory.** waku changes quickly.

## QML Rules

- Import `waku` for engine types and `waku.services as S` for data sources. **Never import `waku.widgets` or `Quickshell`.** Aeos builds its own widgets.
- **Never reuse a waku type name** for a file or type, including names waku removed (`Bar`, `BarLayout`) and service names (`Workspaces`, `Clock`, `Media`, ...). That is why the color singleton is `Colors`, not `Theme`.
- **Colors come from `Colors`, type and sizes from `Tokens`.** Components never read waku's `Theme`. `theme.qml` only maps `Colors` and `Tokens` onto waku's `ThemeSpec`.
- Use `Tokens.motionDuration` for animations. Keep Central Command free of transitions. Use `Tokens.animateControl` for controls shared with other windows. Display dates and times through `Preferences` and `formats.js`. Keep stored dates and times independent of the display format.
- **Colors are named by role.** Every theme in `themes.js` sets every role that `Colors.qml` declares. Add a role to both together. Theme values come from each theme's official palette. Dustveil is the default theme.
- **No QML property names that start with `on` followed by a capital letter.** QML reads them as signal handlers. That is why `theme.qml` doesn't set ThemeSpec's `onAccent`.
- **Pure logic goes in `.js` libraries** (`.pragma library`) or in QML files that don't import waku, so it can be tested without waku running.
- A singleton needs `pragma Singleton` and a `singleton` line in its module's `qmldir`.
- **Build overlay windows on `ShellOverlay` and bar pop-ups on `BarPopup`.** `ShellOverlay` draws the background and border. Close a `BarPopup` with `close()`, which draws it empty before it hides. Otherwise its old picture flashes when it reopens.
- Files with delegates or inline components use `pragma ComponentBehavior: Bound`, and delegates take `modelData` through `required property`.
- Sizes are waku's own defaults unless a doc says otherwise. Don't invent values. Use a sourced default and say where it came from.
- **Keep foreign module folders out of the repo.** waku checks every `qmldir` under the config home before a reload, so waku's type files stay in `~/.cache/aeos/`.
- A saved `.qml` or `qmldir` file reloads the shell only when waku runs with `--watch`. Other files (JSON) never trigger a reload.

## Windows Change Rules

These apply to every change Aeos makes to Windows and to the agent.

- **Record and reverse Windows changes.** New installations start with optional groups unchecked, and setup never applies a change from the agent's catalog that the user didn't pick. Upgrades keep settings by default. Only an explicit clean installation resets preferences and offers current options again. Keep tasks, notes, and timer data. Development runs never apply the installer changes.
- **Uninstall** must attempt window recovery, banner restoration, and automatic sign-in reversal. Keep the agent and remaining journals if any step fails or the installation receipt cannot be verified. Only rollback of a failed new install may proceed without a matching receipt. Elevated setup reads the journals itself before deleting them (`Confirm-Restored`), because any program the user runs can write `user.ps1`'s result.
- **Every upgrade can be undone** until the new agent and shell pass their startup check. `prepare.ps1` backs up the package in `%ProgramFiles%\aeos\upgrade` and marks it `started`. `user.ps1` backs up the user's files and tasks. Recovery runs the new version's scripts from the backup folder at sign-in or before the installer opens again. While `started`, it restores the previous version.
- **Windows choices run after setup marks the upgrade `complete`.** Elevated setup saves `upgrade\choices.json` first and updates it after each choice. Recovery keeps the new version, waits for the agent, resumes reversible changes, and asks again before unfinished removals. Silent updates wait for recovery. One lock in `setup.ps1` keeps recovery, upgrades, and uninstall from running together. Uninstall discards pending choices. Keep the removal list in `setup.ps1` and `aeos.iss` in sync.
- **Test interruptions.** Back up and restore each file, task, or registry value an upgrade changes before `complete`. Cover it in `tests/test-upgrade.ps1`. `Save-ToDisk` keeps the backup, choices, and recovery task through a power loss. `user.ps1` can't use it without elevation, so it saves the user's backup and receipt with `Write-ToDisk`. A new installation records each change in the receipt before making it. Save retained settings before removing waku and allow retries after its package and startup tasks are gone.
- **Updates run without elevation.** `aeos-update.exe` runs on demand as the user. Only setup is elevated, through a UAC prompt, and only after the user confirms. `--json` never counts as confirmation. The agent takes no part in updates.
- **Verify an update before using it.** Check the manifest's signature before reading it. Accept installers only from this repo's GitHub releases, with the size and checksum the manifest lists. Check again right before setup, and keep the file locked until setup starts. If a check fails, stop. Never fall back to an unverified download.
- **Never offer an older build.** Compare builds by order, commit, and version, including after a channel change. Only a rollback goes back. Development builds and trials never update.
- **Notification pop-ups** are optional. Only the installed shell can ask the agent to suppress per-app banners. Keep Windows notification history, honor Do Not Disturb, and restore banner preferences on loss of access, recovery, disable, and uninstall. Test live delivery on a restorable desktop.
- **Changes for all accounts need an administrator's approval.** Any program the user runs can reach the agent, so it answers an unelevated request with `needsApproval`. `aeosctl` then runs `aeosctl approve` through a UAC prompt, which other programs can't click, and repeats the request. Setup approves the choices from its wizard (`Approve-Changes`). Importing settings skips these changes. Reverting never asks, so recovery and uninstall always work.
- Automatic sign-in requires an explicit Windows prompt in the agent. Never send passwords through the shell, CLI, or pipe. Keep them out of the journal, settings, and logs. Test sign-in changes on a disposable local account.
- **Changes go through the agent's fixed catalog.** The agent never runs arbitrary commands, writes arbitrary paths, or launches the user's apps. Launches go through waku.
- **Wallpaper changes** use the agent's prepare and confirm commands. waku refuses to set all desktops until Windows lists them, which it doesn't on a new account. The agent sets the picture first only over a solid color or when there's one desktop. With several, a refusal must leave them all unchanged, because restoring them needs waku too. Applying and restoring always set every desktop, even if the user changed the wallpaper since or the desktops differ. At startup, sync sets the theme's wallpaper only if the theme changed since the last sync (`look.syncedTheme`), so a picture the user chose stays. Without a saved original, Aeos saves the current desktop's picture. If it can't save or find the original, restoring sets Windows' own `img0.jpg`. A missing original lock screen picture is replaced the same way. waku's lock-screen sync is on only when the agent recorded the lock screen. Preview only in development.
- **Code injection only after 1.0**, with aeos's own Rust injector. Prefer documented APIs and settings, then undocumented ones listed with the Windows build they were verified on.
- **Prior art is for ideas only.** GlazeWM can be read freely. komorebi is read only: never copy it, translate it line by line, or depend on it, because its license forbids works based on it.
- **Keep the [disclaimer](INSTALL.md#disclaimer) current.** If you add, remove or change what Aeos does to Windows, update it in the same change. Keep the README's caution summary accurate too.

## Versioning

Aeos follows [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html). See [Cutting a Release](#cutting-a-release) for the steps.

- The `[workspace.package]` version in `agent/Cargo.toml` is the single Aeos version for the shell, agent, and installer. After changing it, run `cargo update --workspace` in `agent/`.
- Breaking changes bump the major version, new features the minor version, and fixes the patch version. Increment the beta number for each new beta. The published `1.0.0-beta` counts as Beta 1.
- Never reuse a version, move a version tag, or replace a published build. Only the rolling Aeos Nightly prerelease and its `nightly` tag may move.
- The installer wizard shows `Beta 3` for `-beta.3`, `1.0.0 RC` for `1.0.0-rc`, and the full version for a final release. Installed apps and file properties show the full version.
- The Settings sidebar and `aeosctl status` show the same label as the wizard.
- Development builds show the commit instead of the version and never update.
- Nightly builds are named after the UTC commit date and short hash, such as `Nightly 2026.12.22 (b7e921a)`.
- Every installer includes `build.json` with its channel, version, full commit hash, build order, architecture, waku version, and waku, font, and wallpaper hashes. The build order is the number of first-parent commits, so official builds need the complete history of `main`. Compare the full hash before treating two builds as the same commit.
- Each architecture has a full installer and an update installer, such as `aeos-1.0.0-update-x64.exe`. Both come from `aeos.iss`. The update installer leaves out waku, the font, and the wallpapers. It must stop before changing anything if the installed ones don't match its `build.json`. If you add another large file, handle it the same way.
- Every official build has a signed manifest that lists its four installers. A release calls it `update.json`. A Nightly calls it `update-<short hash>.json`, so a new one never replaces the one in use.

### Release Notes

- **Release notes list only changes from the previous release. This rule comes before every other release note rule.** Never list a bug that was introduced and fixed between releases, or a check or behavior added only while fixing another bug. Compare each entry with the previous release's tag. Only `1.0.0` opens with an overview of Aeos, above its changes.
- Each version needs an entry in `CHANGELOG.md` under its exact version, such as `## 1.0.0-beta.9`. Release builds fail if the entry is missing, repeated, or empty, or if any other `##` heading is not a version. Use `###` inside an entry. Never change a published entry. Summarize changes since the previous release in one line, then short bullets under New Features and Fixes.
- Release notes describe what users see, can do, or experience differently. Keep each bullet concise. Name the affected control, setting, or shortcut when it helps locate the change. Put option, setting, and button names in quotes, such as "Save as custom theme" or "Sessions before long break". Avoid implementation details and vague phrases like "works correctly" without saying what changed.
- Under Fixes, use "Fixed a bug where..." when describing a concrete failure or incorrect behavior. Vary the phrasing when the corrected behavior is clearer, such as "Tiled windows now correctly stay below the bar after sign-in." Use direct descriptions for smaller improvements, such as wording changes and additional warnings.
- Describe a new feature's final behavior under New Features, including improvements made while developing it. Only list fixes for behavior from earlier releases under Fixes. Improvements to existing features or setup workflows can also go under Fixes. Review the changes since the previous release so no user-visible change is missed.
- Aeos shows commit messages as the notes for a Nightly. It groups `feat`, `fix`, and `perf` commits. Other commits appear under Maintenance, and only if there are none of those. Write commit messages with that in mind.

### Cutting a Release

**Only the maintainer pushes version tags and publishes drafts.** GitHub (`origin`) runs releases. `hostghost` is a cgit mirror.

1. On `dev`, set the version in `agent/Cargo.toml` and run `cargo update --workspace` in `agent/`.
2. Check `docs/unreleased.md` against the changes since the previous release. Move it to the top of `CHANGELOG.md` under the exact version, then start a fresh `docs/unreleased.md`.
3. Run `.\tools\dev.ps1 check` and commit.
4. On `main`, run `git merge --no-ff dev -m "release: <version>"`. Use the full version without the leading `v`. Keep the merge local until it has a tag.
5. Tag the merge with `git tag -m "<message>" v<version>`. Use the message for the release type below.
6. The maintainer pushes both together with `git push --atomic origin main v<version>`. GitHub accepts both or neither. The push to `main` starts one release run.
7. The maintainer checks the draft's title, notes, four installers, `update.json`, and `update.json.sig` before publishing.

| Merge subject | Tag | Tag message | GitHub title |
| --- | --- | --- | --- |
| `release: 1.1.0-beta.2` | `v1.1.0-beta.2` | `release beta 2` | Aeos Beta 2 |
| `release: 1.1.0-rc` | `v1.1.0-rc` | `release rc` | Aeos 1.1.0 RC |
| `release: 1.1.0` | `v1.1.0` | `release 1.1.0` | Aeos 1.1.0 |

If the merge reaches GitHub without its tag, the maintainer can push the missing tag on that exact commit and rerun the failed workflow. A tag push alone starts no run. A retry uploads missing or changed draft files and leaves published releases alone.

### Continuous Integration

| Trigger | Checks | Installers | Result |
| --- | --- | --- | --- |
| Push to `main` with `release: <version>` as the latest commit subject | Verify release, then full checks | x64 and ARM64 | Draft release |
| Other push to `main` | Full | x64 and ARM64 | Aeos Nightly prerelease |
| Manual run | Full | x64 and ARM64 | Development artifacts |
| Push to `dev` or a tag alone | None on GitHub | None | No run |

- Reserve `release:` for release merges. CI checks the tip's subject against `agent/Cargo.toml`, reads the changelog entry, and verifies that the matching tag points to that exact commit on the first-parent history of `main`. It checks again before creating or updating the draft. A failed check stops the release without building a Nightly.
- The shell, installer, and agent checks and both builds run in parallel. Nothing is signed or published unless they all succeed. The repo is public, so extra jobs on GitHub's standard runners are free.
- CI uses the Rust version on GitHub's Windows image, which can trail the latest stable release by a few weeks. Installing the latest one takes about 20 seconds in each Rust job.
- **Never run background processes to monitor CI.** After a push, link the run and stop there.
- Run names are `Nightly`, the release merge subject, or `Development`.
- The `NIGHTLY_PUBLISHING` repository variable is `enabled`. With any other value, Nightly builds only produce artifacts.
- Only the sign job can read the signing key, and it can't change the repository. The publish job can change releases, but it can't read the key.
- The Nightly release's description is only a full changelog link from the latest version tag to `nightly`. GitHub lists versions first among releases from the same day, so a Nightly can appear below a version released that day.
- A Nightly's manifest goes up after GitHub confirms its installers. The earlier build stays complete until then. A rebuild of a published commit never replaces its installers.
- `tools/release.ps1` holds the rules for versions, notes, packages, signing, and publishing. It runs in PowerShell 7. The tag and publish jobs use it on Linux, and the others on Windows. `tests/test-release.ps1` tests it.

### Update Signing

Update manifests are signed with [minisign](https://jedisct1.github.io/minisign/) 2. Versions before 2.0 can't use its keys. The sign job runs on Windows with the native minisign. Aeos trusts only the public keys in `agent/crates/aeos-update/update-keys.txt`. Only the maintainer creates or handles private keys. Never ask for one, read one, or put one in the repo, a log, or a command.

- Keep two keys. The `UPDATE_SIGNING_KEY` secret holds the one in use. It belongs to the `signing` environment on GitHub, which allows only `main` and `v*` tags. The backup's private key stays offline. List both public keys.
- **To replace a key**, add the new public key and release that while still signing with the old key. Change the secret once users have had time to update. Remove the old public key in a later release.
- **If the key is lost**, put the backup in the secret and add a new backup key to the list.
- **If the key is stolen**, delete the secret, remove that public key, and release a version signed with the backup. Installations that haven't updated still trust the stolen key, so say so in the release notes.

## Verification

- Use PowerShell 7 and Git. See [Local Development](README.md#local-development) for prerequisites. Run `.\tools\dev.ps1 setup` before the first check. Both `setup` and `check` accept `shell`, `installer`, or `agent` to run one part.
- Run `.\tools\dev.ps1 check`. It must exit 0. It runs `tools/lint.ps1`, `tests/test.py`, `tests/test-setup.ps1`, `tests/test-upgrade.ps1`, `tests/test-release.ps1`, and the agent's `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`. It stops at the first failure.
- Keep the PySide6 version in `tools/dev.ps1` aligned with waku's Qt. Setup installs it in `%LOCALAPPDATA%\aeos-dev\qt` so waku won't scan its `qmldir` files. `tools/lint.ps1` finds `qmlformat` and `qmllint` there. `QT_BIN` only selects the lint tools.
- Installer tests use jq to check JSON. Run the setup and upgrade tests in Windows PowerShell because the shipped scripts use .NET Framework and launch Windows PowerShell for rollback. PowerShell 7 and jq are development dependencies only.
- Record open bugs and evidence in [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md). Remove an issue in the same change that fixes it, and never add one that's already fixed. While a fix is unverified, keep the issue and link the commit after "Potential fix:". Keep results and pending checks in `docs/CHECKS.md`, including any check a fix still needs. Once a fix is verified, log it in `docs/unreleased.md`. Distinguish local builds, hosted builds, and installed tests.
- Tests must leave the real Windows settings alone. They run on a desktop with Aeos installed. Skip or replace calls that change Windows under `cfg!(test)`, unless the test is ignored by default.
- `.\tools\dev.ps1 run`, `status`, and `stop` start, check, and stop a trial bar from the clone.
- Build installers with `.\tools\dev.ps1 installer`. See [Installer Builds](docs/DEVELOPMENT.md#installer-builds) for its options. Generated packages and downloaded dependencies stay in the ignored `installer/build/` folder.
- Run `actionlint` after changing a workflow. `.\tools\dev.ps1 check` uses a stand-in for minisign. After changing `Add-ManifestSignature`, test it with a temporary key and the minisign version in `build.yml`.
- `agent/crates/aeos-update/tests/` holds a manifest from `Get-UpdateManifest`, signed with a throwaway key. If the manifest format changes, write and sign a new one.
- Check that every link you add in a doc resolves, including anchors.
- When you add, remove or change a key binding, update [docs/KEYS.md](docs/KEYS.md) in the same change.
- If you couldn't verify something (anything that needs Windows), say so. Don't claim it works.

## Docs Style

- In the shell, installer, and CLI, use short labels and plain status text. Avoid restating a selected value or explaining an obvious action. Add helper text under a control only when the maintainer asks for it. Keep unfamiliar shortcuts, warnings, and recovery steps beside the relevant control.
- Use Enable and Disable for actions and Enabled and Disabled for states. Don't say in a label that a change needs a restart or a new sign-in. Setup offers to restart the PC when it finishes. Show All accounts separately. Use Not installed when the row already names the app.

- Key docs use all-uppercase file names (`README.md`, `INSTALL.md`, `AGENTS.md`, `CLAUDE.md`, `LICENSE`, `CHANGELOG.md`, `docs/DEVELOPMENT.md`, `docs/KEYS.md`, `docs/KNOWN_ISSUES.md`). Other docs use lowercase names.
- **US English.** Plain words, short sentences, one idea per sentence.
- **No em dashes or en dashes.** Use hyphens, commas or new sentences.
- Don't invent terms or named concepts. Describe things literally.
- Name an option that doesn't work on a Windows edition only once that's confirmed. Don't list the ones that work or might not.
- Headings use Title Case and are short titles, not sentences ("Optional Tweaks", not "What changes only if you turn it on").
- In the README, don't bold words. Use italics only for the few points that really matter.
- Link waku docs and sources at the pinned tag (`v<WAKU_VERSION>`), not `main`.
- **Comments are only for non-obvious code, hacky workarounds, and docblocks.** Put the reason for a non-obvious choice or workaround in a comment beside the code.
- Put project-wide decisions in [Settled Decisions](#settled-decisions). When one changes, update every doc it affects, so no two docs disagree.
- Only change the README when the task needs it.
- Update AGENTS.md (and CLAUDE.md if needed) whenever the layout, docs or rules it describes change.
- After 1.0, a single planned-features doc tracks what comes next.

## Settled Decisions

Check these before proposing a change to them. Reasons for narrower choices are in comments beside the code.

- **Calendar saves day notes** when the user clicks "Save" or after two seconds without an edit. Keep drafts by date across navigation. The editor wins a conflict on an edited date. Preserve external changes to other dates.
- **The installed shell watches the agent** through one unelevated `aeosctl watch` connection. Reconnect with backoff after a disconnect. While pop-ups are enabled, the agent checks the listener's process ID and the shell's responsiveness every five seconds. Restore banners if the shell stops responding.
- **Mod+Shift+arrows moves tiles only within the current workspace.** Stop at the edge. Leave floating windows and the Float layout alone. Directional focus can still cross monitors.
- **Each update channel includes the more stable ones.** Stable offers final releases, Beta adds betas and RCs, and Nightly adds Nightlies. Offer the newest build among them. Never treat channels as separate streams. Versions through `1.0.0-rc` did, so they get final releases only on Stable.
- **Update confirmation covers one build.** Match the channel, version, and full commit against the signed download under the updater lock. Ask again if a different build is ready.
- **Update cleanup only removes verified installers.** Check the signed download manifest even after a channel change. Leave other executables alone. Hash bundled assets only when choosing a package, and reuse the result only within that command.
- **"Apply all" skips unavailable settings** and reports their names and reasons. Keep write failures separate. Recovery still attempts every recorded change.
- **The agent is Rust** (stable, Microsoft's `windows` crate), with plain threads and no async runtime. No garbage collector runs under the keyboard hook, which Windows silently removes if it stalls past `LowLevelHooksTimeout`. COM objects must stay on their thread.
- **The agent runs elevated as the user**, started at sign-in by a scheduled task with highest privileges, from `%ProgramFiles%\aeos`. A SYSTEM service runs in session 0 and can't hook the keyboard, manage windows, or change per-user settings. User-level code must not be able to replace or steer an elevated program.
- **The elevated agent talks directly to the installed waku control pipe.** Never start a per-user executable from the elevated agent. Check pipe naming, command quoting, limits, and foreground activation against `src/control/control.cpp` and `src/app/wakuc/main.cpp` at the pinned tag when changing waku versions.
- **The agent's keyboard hook owns every binding**, and waku runs with `--no-keys`. `RegisterHotKey` can't take Windows' own Win shortcuts. Aeos writes its own hook because win-hotkeys lacks remaps, Super+drag, and the recovery hotkey, and two hooks in one process compete.
- **One agent thread owns every window operation**, and layout and workspace logic lives in `aeos-agent-core`. Windows' window calls are not safe to mix across threads, and the logic stays testable without Windows.
- **Windows keep their workspace numbers when a monitor disconnects.** Use the next connected monitor in the previous screen order, left to right and then top to bottom, wrapping to the first. Restore returning monitors before moving other windows onto them. Leave manually moved windows where the user put them.
- **BSP splits the last focused tile, the way bspwm's `alternate` scheme does.** Each split runs across the one around it, whatever the tile sizes, and closing a window turns the remaining split if needed. Directional moves are the exception. Keep the split order, directional moves, and resizing in sync with [Keys](docs/KEYS.md#bindings). The workspace saves its splits across restarts.
- A planned feature will let users reorder tiled windows with the mouse.
- A planned feature will start the agent with normal user permissions and offer "Restart as administrator" and "Always run as administrator", as [PowerToys does](https://learn.microsoft.com/en-us/windows/powertoys/administrator). The agent stays elevated until then. Before building it, settle:
  - **Elevated apps.** Windows restricts [simulated input](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) and [window messages](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew) sent to apps with higher privileges. Remaps, Mod+drag resizing, and closing windows can fail there.
  - **Windows changes.** Installing, machine-wide policies, restore points, and automatic sign-in still need elevation. Keep the fixed catalog, the agent's Windows password prompt, and app launches in the normal shell.
  - **Storage and recovery.** The agent keeps its state in `%ProgramFiles%\aeos`, which a normal user can't write. Give it storage for its own state and keep privileged recovery records protected.
  - **Switching modes.** Changing the elevated sign-in task needs administrator approval. Restore hidden windows and release pins before restarting. Test upgrades, uninstall, and offline recovery with changes recorded in both modes.
- **aeosctl prints plain text by default.** Pass `--json` from the shell, installer, and scripts that parse replies. Use `status` for agent and shell health and `config` for Windows settings. Keep setup compatible with Beta 6 and earlier, which list Windows settings under `status`.
- **Floating windows use native Always on Top** while sharing a workspace with visible tiles. Keep pins through focus changes, yield to fullscreen on that monitor, and leave the Float layout alone. Record only pins Aeos sets in `pins-<sid>.json` beside the agent. Recover them alongside hidden windows.
- **Settings are defaults plus overrides.** `defaults.json` ships in the repo. The installed shell saves changes in `%LOCALAPPDATA%\aeos\settings.json`. Reset clears the overrides, even in a damaged file. Import on reinstall keeps the existing file unless an obsolete setting needs to be removed. Starting with new settings replaces the overrides.
- **Trials use memory only.** Keep trial settings, tasks, notes, and timer state in waku's `PersistentProperties` across QML reloads. Start fresh on each run. Never read, write, or delete the installed shell's copies.
- **Open-Meteo and GitHub are the only outside services.** Aeos contacts GitHub only for update checks, downloads, and release notes. Requests carry no personal data. No IP lookup and no outside calendar feed.
- **Logs stay on the PC, in `%LOCALAPPDATA%\aeos\logs`.** One setting covers waku's log and the agent's, and Basic is the default. waku reads its log option only when it starts, so the shell runs `user.ps1 -Mode Startup` to change the startup task. The user's programs can replace that folder, so the agent's writer thread gives up administrator rights first. Never log window titles, typed text, passwords, or notifications. Keep app names out of the agent's Basic level. When a level records something new, update [Logs](INSTALL.md#logs) and `LogsSettings.qml`.
- **The updater is its own program.** It keeps network code out of aeosctl and the elevated agent. It uses Windows' own TLS and proxy settings. The shell and aeosctl share its downloads and state in `%LOCALAPPDATA%\aeos\update`. A lock file there allows one operation at a time.
- **The shell decides when to update, and the updater does it.** `Updates.qml` runs `aeos-update.exe` with `--json`, one command at a time. It keeps skipped versions, reminders, and shown notifications in `update\prompts.json`. Everything else about updates belongs to the updater.
- **Fullscreen apps come from the agent's workspace reply.** `SHQueryUserNotificationState` returns nothing useful while Aeos hides the taskbar, and waku's `screenFullscreen` also counts maximized windows.
- **The next update command records how the last one ended.** Setup replaces the updater, so the updater can't wait for the result. It keeps its lock until setup creates the `AeosSetup` mutex, so no command looks too early. The next command compares the installed commit, then looks for a rollback in the setup logs. It also remembers which build the installed one replaced, so "What's new" can list the changes since then. Keep the "Setup restored Aeos" line in `setup.ps1` in sync with `updater.rs`.
- **System Protection is turned on only after the user agrees.** The agent refuses changes for all accounts without a restore point. Setup and Settings offer to turn it on, and `aeosctl enable-system-protection` does it. Silent setup never does. It stays on after uninstall, because turning it off deletes every restore point.
- **A failed optional change never undoes an installation.** Setup finishes and lists what failed and why.
- **Setup shows and logs each step.** Report new steps with `AddStep` in `aeos.iss`, `Show-Step` in `setup.ps1`, or `Write-Step` in `user.ps1`.
- **No duplicate system panels.** Startup apps, Windows Update, power, and default apps open Windows Settings.
- **No scratchpad**, including after 1.0.
- **GitHub Actions runs only for pushes to `main` and manual runs.** Run the checks locally before pushing `dev`.

## Maintainer Preferences

- The maintainer uses one monitor. Ignore multi-monitor issues unless a user with multiple monitors reports one or the bug is clear from the code, mutation testing, or unit tests of intended behavior. Either kind of evidence is enough. Remove a fixed issue once the behavior test passes. The maintainer does not need a second monitor to verify it.
- **Ask in depth about scope, features, phases and anything hard to undo** before writing plans or roadmap changes. Several rounds of questions are welcome there.
- **Don't ask about small values** (a size, a color shade, a default). Pick a sourced default, say what you picked, and move on.
- "Theme" means the color palette only. Fonts and sizes are separate.
- A question is a request for an answer, not for changes. Answer it and offer the change.
- "Make a note" means add the rule or preference to AGENTS.md.

## Git

- **Make focused commits as you work.** Verify and commit each logical change before starting the next. Include related tests and docs in the same commit. Stage only your own changes. Local commits do not require a separate request.
- **Don't commit while debugging or troubleshooting.** Keep attempted fixes uncommitted until the maintainer confirms the fix works on the installed build.
- `dev` is permanent. Squash finished feature and fix branches into it. Start the name of every fix branch with `fix-`, such as `fix-accent-sync`.
- Promote `dev` to `main` only with a merge commit, using `git merge --no-ff dev`. Say what the merge brings in, such as `fix: keep the rollback reason when an update fails`, not that it merges `dev`. Release merges use the message in [Cutting a Release](#cutting-a-release). Never squash or rebase `main`. Every official build, including a hotfix, comes from the first-parent history of `main`.
- Don't push, amend, or rebase unless asked. The branch for a new phase is the one exception.
- Start each new phase on its own branch from `dev`. Name it after the overall goal or feature, in lowercase kebab-case, with no mention of the phase or slice (`settings-window`, not `phase-2`).
- Sign every commit. `git commit` and `git merge` sign by default here, but `git commit-tree` needs `-S`. Before pushing, check that `git cat-file commit <hash>` shows a `gpgsig` line for each new commit.
- Use one short, lowercase line. Leave dates out of commit messages. Prefix every commit with its type (`feat:`, `fix:`, `docs:`, and so on).
- For a bug fix, put `fix:` before the exact bug fixed. For example, use `fix: restore hidden windows before resuming workspaces`.
- When asked to push, push to every configured remote (`git remote -v`). For release merges and version tags, follow [Cutting a Release](#cutting-a-release). The mirror has no role in a release.
- Never commit secrets, tokens or personal data.
- Aeos is GPL-3.0. Only copy or vendor code whose license is compatible with GPL-3.0, and keep its notices. Bundled wallpapers come from sources published for download. Keep only their URLs, not license notices.
