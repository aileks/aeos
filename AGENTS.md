# Working on Aeos

Aeos is a Windows 11 desktop shell written in QML on [waku](https://github.com/JanDeDobbeleer/waku), a Quickshell-compatible runtime for Windows. A Rust agent handles window management, keyboard shortcuts, and privileged Windows changes.

Read this file before making changes. Keep it current in the same change whenever the layout, docs, rules, or project decisions change. [CLAUDE.md](CLAUDE.md) imports this file. Edit it only for changes to the import or Claude-specific guidance.

## Before You Start

1. Answer questions without making edits. Offer a change when useful. "Make a note" means record the rule or preference here.
2. Check the current branch and working tree. Preserve uncommitted work. Read the relevant project rules.
3. Get the maintainer's approval before making any behavioral change they haven't already agreed to or planned.
4. Discuss scope, features, phases, and hard-to-reverse choices in depth before writing or changing a plan. For small choices such as sizes and colors, use a sourced default and say where it came from.
5. Choose the [branch](#git-workflow) for the work. Verify each logical change before committing it. Follow the [verification rules](#verification) before finishing.

**If this desktop has Aeos installed**, run safe local checks first. Coordinate disruptive tests with the maintainer. Start installed testing with recovery on a restorable desktop. A trial has temporary storage but can still reach the installed agent.

## Git Workflow

Use three long-lived branches. Test experimental work together on `experimental`. Collect finished changes on `dev`. Build every official release, including hotfixes, from `main`.

### Feature Branches

**Use a separate branch for each feature or fix.** Start each new phase on a feature branch from the appropriate base. Name it for the work in lowercase kebab-case, such as `settings-window`. Omit phase numbers and slice names. Start fix branches with `fix-`, as in `fix-accent-sync`.

| Work | Branch from | Finish |
| --- | --- | --- |
| Experimental feature or fix | `experimental` | Verify the feature branch and squash it into `experimental`. Keep each feature independently selectable. |
| Ordinary feature or fix | `dev` | Verify the branch and squash it into `dev`. |
| Promote one tested feature | `dev` | Bring only the selected commits from `experimental` onto a new branch. Verify it against `dev` and squash it into `dev`. |

#### Example Promotion

Tray pinning can ship while other experimental features are still in progress.

1. Create `tray-pins` from `experimental`. Test it and squash it back into `experimental`.
2. When the feature is ready, create `promote-tray-pins` from `dev`. Use `git cherry-pick -S <commit>` to bring over the selected squash commit and any required fixes in dependency order.
3. Review the full diff against `dev`. Exclude unrelated work. If a prerequisite is unfinished, wait or separate it before promotion.
4. Test the promotion branch and squash it into `dev`.

Never merge all of `experimental` into `dev` or `main`. Regularly merge `dev` back into `experimental` to carry fixes forward. Verify the combined result.

Build experimental installers manually and locally with `.\tools\dev.ps1 installer`. Use normal upgrades on a restorable VM. Keep experimental work out of hosted builds and release channels until promoted.

### Commits and Pushes

- Make focused local commits as you work. No separate request is needed. Verify each change before moving on. Stage only your own work, including related tests and docs. Follow [Issue Verification](#issue-verification) for attempted fixes.
- Sign every commit, including squash commits and merges. `git commit` and `git merge` sign by default here. Use `-S` with `git commit-tree`.
- Use one short, lowercase subject with a type prefix and no date. Describe the change, for example `feat: pin tray icons` or `fix: restore hidden windows before resuming workspaces`. Use `fix:` for the specific bug fixed. Reserve `release:` for release merges.
- If a commit changes only `docs/KNOWN_ISSUES.md`, use exactly `docs: update known issues list`.
- Never commit secrets, tokens, or personal data.
- **Every push, amend, or rebase requires an explicit request.** This includes new branches. Never squash or rebase `main`.
- For ordinary pushes, include every configured remote. Check names with `git remote`. Run local checks before pushing `dev`. For releases, follow [Cutting a Release](#cutting-a-release). Only the maintainer pushes version tags and publishes drafts.

### Promotion to Main

Only promote `dev` to `main` with a merge commit. On `main`, use `git merge --no-ff dev`. For a Nightly, describe the changes in the merge subject. For a beta, RC, or final release, use the exact release subject and tag procedure below. Keep the full first-parent history of `main`.

## Verification

Use PowerShell 7 and Git. Check [local prerequisites](README.md#local-development). Run `.\tools\dev.ps1 setup` before the first check. Both `setup` and `check` accept `shell`, `installer`, or `agent` for focused work.

**Run `.\tools\dev.ps1 check` and require exit code 0.** It stops at the first failure.

| Part | Checks |
| --- | --- |
| Shell | `tools/lint.ps1` runs `qmlformat` and `qmllint`. `tests/test.py` covers shell logic and compares README credits with the About page. |
| Installer | `tests/test-setup.ps1`, `tests/test-upgrade.ps1`, and `tests/test-release.ps1` |
| Agent | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` |

- Match PySide6 in `tools/dev.ps1` to waku's Qt. Setup uses `%LOCALAPPDATA%\aeos-dev\qt` outside the config home. `QT_BIN` selects only the lint tools.
- Setup and upgrade tests use Windows PowerShell because the shipped scripts use .NET Framework and launch Windows PowerShell for rollback. Use PowerShell 7 for release tests and jq for JSON checks. Both are development dependencies only.
- Run `actionlint` after workflow changes. The checks stub minisign. Changes to `Add-ManifestSignature` also need a test with the workflow's minisign version and a temporary test key. If the manifest format changes, regenerate the `Get-UpdateManifest` fixture in `agent/crates/aeos-update/tests/` and have it signed with a throwaway key. Keep signing keys under maintainer control.
- Check every new documentation link, including anchors. Review the full diff, check `git status --short --branch`, and report any checks that failed or could not run.

### Trials and Installed Tests

- Automated tests must leave real Windows settings alone. In Rust, skip or replace calls that change Windows under `cfg!(test)` unless the test is ignored by default.
- Use `.\tools\dev.ps1 run`, `status`, and `stop` to manage trials. Use the [trial flags](docs/DEVELOPMENT.md#starting-a-trial) to keep window titles reachable. Always stop trials afterward.
- Build installers with `.\tools\dev.ps1 installer`. See [Installer Builds](docs/DEVELOPMENT.md#installer-builds). Use the script's filenames and output directory under `installer/build/`. Don't rename installers or copy them into extra folders.
- Windows 11 x64 is available locally. Record local checks, hosted builds, and installed results separately in `docs/CHECKS.md`. Mark unavailable hardware and untested cases explicitly.

### Issue Verification

1. Record open bugs and evidence in [Known Issues](docs/KNOWN_ISSUES.md). Skip issues already fixed. Track pending tests in `docs/CHECKS.md`.
2. Keep attempted fixes uncommitted until verified on an installed build. **Any reliable confirmation on an installed build closes the issue**, including a report from an affected user. No second confirmation is needed. Remove the entry from `docs/KNOWN_ISSUES.md`, record the result, and add the fix to `docs/unreleased.md` if it affects a previous release.
3. **Only the maintainer can grant an exception for a specific untestable fix.** With that approval, commit the candidate, leave the issue open, and add "Potential fix:" with a link to that commit. State what still needs verification. Wait for an installed result before closing it or claiming a fix.

The maintainer has one monitor. Investigate multi-monitor issues when a user reports one or the problem is evident from code, mutation testing, or behavior tests. These can establish the bug and support a candidate fix. They do not establish that it works on an installed multi-monitor desktop. Use the exception above when needed.

## Project Layout

| Location | Responsibility |
| --- | --- |
| `shell.qml` | `ShellRoot`, panels, and widget placement |
| `theme.qml` | Maps Aeos colors and sizes to waku's `ThemeSpec` |
| `defaults.json` | Shipped settings |
| `modules/Aeos/Theme/` | `Colors.qml`, `themes.js`, `Tokens.qml`, and `WindowCorners.qml` |
| `modules/Aeos/Bar/` and `modules/Aeos/Ui/` | Bar widgets and shared controls, including `IntegerSetting`, weather, the month grid, and transitions |
| `modules/Aeos/Settings/` | Preferences, widget selection, date and time formats, `bindings.js`, `AgentProcess`, and `Surfaces` |
| `modules/Aeos/Services/` | Tasks, notes, timer, weather, wallpaper, hotkeys, Windows status, `WorkspaceState`, and launcher entries for Steam and missing Start Menu apps. Also version, `Updates`, `updates.js`, `Logs`, `LocalStore`, and `DesktopTools`, which opens what Windows' own shortcuts would |
| `modules/Aeos/Overlays/` | Launcher, power menus, notifications, Central Command, credits, updates, release notes, switcher, workspace overview, and shortcut list |
| `wallpapers/<family>/` | Dustveil ships from the repo. The build downloads the other wallpapers. |
| `icons/` | `aeos.svg` is the source. `tools/icon.py` uses PySide6 to generate `aeos.ico`. |
| `agent/` | Rust workspace. Keep Rust tests with their crates. |
| `installer/` | Only files used by the installers, including `aeos.iss` and `WAKU_VERSION` |
| `tools/` | `dev.ps1` runs development tasks. `build.ps1` downloads packages, builds the agent, and compiles installers. `lint.ps1` checks QML. `release.ps1` implements release and publishing rules. |
| `tools/benchmark.py` | Records Windows desktop counters. Keep each run under a new ignored `benchmarks/` folder. Report private working set and private commit separately. |
| `tests/` | PySide6 and PowerShell tests. `fake_waku.py` lets `test.py` load real Aeos modules without running waku. |
| `.github/workflows/build.yml` | Checks, builds, signing, and publishing |

Under `agent/crates/`, keep layout, BSP, and workspace logic in `aeos-agent-core/src/{layout,bsp,workspaces}.rs`. Windows operations belong in `aeos-agent/src/wm/`. In `aeos-agent/src/`, `pipe.rs` handles the connection, `log.rs` writes logs, and `log_archive.rs` lists the files `aeosctl logs` can collect. `supervisor.rs` runs `aeos-shell.exe` as the normal user, `supervision.rs` restarts parts that stop, `recovery.rs` keeps its record, `incident.rs` decides what the recovery pop-up says, `popup.rs` draws it, `dialog.rs` shows the recovery window, `desktop.rs` ends and restores Explorer's desktop and the taskbar, `replacement.rs` moves the desktop between Explorer and Aeos, `run_dialog.rs` opens Windows' Run dialog without it, and `tasks.rs` starts Aeos's scheduled tasks. `aeosctl update` runs the separate `aeos-update` program.

### Documentation

| File | When to use or update it |
| --- | --- |
| [README.md](README.md) | Overview, warnings, release badges, local development, and credits. Change it only when the task requires it. If a bundled item or its source changes, update both the README and `modules/Aeos/Overlays/credits.js`. |
| [INSTALL.md](INSTALL.md) | User risks, setup, upgrades, updates, recovery, and uninstall. Update the [disclaimer](INSTALL.md#disclaimer) in the same change whenever Aeos changes what it does to Windows. Keep the README's caution summary accurate. |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | Trial runs, installer builds, and installer testing. Keep developer instructions here. |
| [docs/KEYS.md](docs/KEYS.md) | Update in the same change whenever a binding is added, changed, or removed. |
| [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md) | Open issues by topic, with reproduction steps and evidence. Cite only GitHub issues as report sources. Omit audit dates. |
| [CHANGELOG.md](CHANGELOG.md) | Published notes, newest first. Release builds and GitHub releases use these entries. |
| `docs/unreleased.md` | Local draft for the next release. Use short bullets under New Features and Fixes. |
| `docs/CHECKS.md` | Local pending checks first, then results by topic. Replace superseded results. |
| `docs/EXPERIMENTAL.md` | The single local plan for work after 1.0. |
| [LICENSE](LICENSE) | GPL-3.0 applies to all of Aeos. |

Git ignores the three local documents. Create `docs/unreleased.md` and `docs/CHECKS.md` if missing. Update all affected docs together.

### Writing and UI Text

- Use plain US English, short sentences, and the Oxford comma. Use hyphens instead of em or en dashes. Describe behavior directly without inventing terminology.
- Use short Title Case headings. Keep key document names uppercase, including `CHECKS.md` and `EXPERIMENTAL.md`. Use lowercase for other docs. In the README, avoid bold and use italics sparingly.
- Use short labels and plain status text in the shell, installer, and CLI. Avoid repeating the selection or explaining obvious actions. Add helper text only on request. Keep warnings, recovery steps, and unfamiliar shortcuts beside the relevant control.
- For system notifications, pop-ups, and recovery dialogs, use calm, direct, human-readable system phrasing. Name components plainly (`Aeos shell`, `Aeos agent`, `Aeos supervisor`, `Windows Explorer`) rather than using awkward circumlocutions (never "The program that watches Aeos") or vague references ("Part of Aeos", "It's back", "Restarting it"). Prefer concrete system verbs (`stopped`, `stopped repeatedly`, `failed to start`, `restarting`, `retrying`, `restoring`, `resume`, `incomplete`) over overly casual phrasing ("kept stopping", "didn't come back", "finishing what was left", "didn't help"). Keep notification titles concise without trailing periods, and write details as short, natural sentences ("Your apps will stay open.", "Aeos will start again the next time you sign in.").
- Use "Enable" and "Disable" for actions, "Enabled" and "Disabled" for states, and "Not installed" when the row names the app. Show "All accounts" separately. Leave restart and sign-in requirements out of labels. Setup offers a restart at the end.
- Mention an unsupported Windows edition only after confirming the limitation. Omit lists of editions that work or might work.
- Use code comments for docblocks, workarounds, and non-obvious decisions. Explain the reason beside the code and keep it current.

## QML and waku

### Runtime and References

The repository root is the config home. waku adds `<config home>/modules` to the QML import path. Give each `modules/Aeos/<Area>/` its own `qmldir`. Use `Preferences.configHome` for paths because `S.Shell.configHome` can ignore the CLI flag.

**Verify APIs against the pinned version** in `installer/WAKU_VERSION`. Use that tag for all waku links and source checks.

- After `tools/lint.ps1` runs, find `qmldir`, `.qmltypes`, and QML sources for `waku`, `waku.services`, and `waku.widgets` under `~/.cache/aeos/waku-<version>/`. If set, `XDG_CACHE_HOME` replaces `~/.cache`.
- At `https://github.com/JanDeDobbeleer/waku/blob/v<WAKU_VERSION>/docs/`, start with `shells.md`, `architecture.md`, and `wiki/QML-reference.md`. Check `src/features/*/qml/*.qml` for service examples.
- Keep foreign modules outside the repository. waku scans every `qmldir` below the config home before reload. Only `--watch` reloads saved `.qml` and `qmldir` files. JSON changes never trigger a reload.

### Components

- Import `waku` for engine types and `waku.services as S` for services. Never import `waku.widgets` or `Quickshell`. Build Aeos widgets locally.
- Avoid all current and former waku type names for files and types, including `Bar`, `BarLayout`, `Workspaces`, `Clock`, and `Media`. QML treats `on` followed by a capital letter as a signal handler. Avoid that prefix for properties, including `ThemeSpec.onAccent`.
- A singleton needs `pragma Singleton` and a `singleton` entry in `qmldir`. Files with delegates or inline components need `pragma ComponentBehavior: Bound`. Receive `modelData` through a required property.
- Put pure logic in `.js` files with `.pragma library` or QML without waku imports so it can run in tests.
- Use `ShellOverlay` for overlay windows. It draws the background and border. Use `BarPopup` for bar pop-ups and call `close()` so stale content cannot flash on reopening.

### Appearance

- A theme is the color palette only. Read colors from `Colors`, and typography and sizes from `Tokens`. Only `theme.qml` maps those values to `ThemeSpec`. Never read waku's `Theme` in components.
- Name colors by role. Add each role to `Colors.qml` and every theme in `themes.js` together. Use official palettes. Dustveil is the default.
- Use waku's default sizes unless the docs specify otherwise. Use `Tokens.motionDuration` for animations and `Tokens.animateControl` for shared controls. Keep Central Command free of transitions.
- Display dates and times through `Preferences` and `formats.js`. Store them independently of the display format.

## Windows Change Rules

### Consent and Recovery

Default optional changes to off. Apply only selected catalog entries. Record each change before applying it and provide a way to undo it. Development runs must leave Windows settings alone.

Require administrator approval and a restore point for changes affecting all accounts. Skip them on import. Never require approval to undo them. Enable System Protection only with consent, never during silent setup. Leave it enabled on uninstall.

For automatic sign-in, use the agent's Windows prompt. Never pass passwords through the shell, CLI, or pipe, or store them in settings, journals, or logs. Test with a disposable local account.

Prefer documented APIs. Record the Windows build used to verify undocumented ones. Use only Aeos's Rust injector after 1.0.

### Installer Lifecycle

Preserve preferences unless the user chooses a clean install. Always keep tasks, notes, and timer data. Show and log setup steps. Report unavailable options separately from failures. Optional failures must not abort setup.

Use one lock for upgrades, recovery, and uninstall. Back up every affected file, task, and registry value. Keep recovery data safe through power loss. Test rollback after interruptions. Keep rollback available until the agent and shell pass startup checks.

Save pending choices before marking the upgrade complete. Apply them afterward and record progress after each change. Resume reversible changes on recovery. Ask again before unfinished removals. Silent updates wait for recovery.

On uninstall, discard pending choices, save retained settings, and restore windows, banners, and automatic sign-in. Elevated setup must verify the receipt and journals itself. On failure, keep the agent and remaining journals for retry. Only rollback of a failed new install may proceed without a matching receipt.

### Updates

Run the updater unelevated, one operation at a time. Only setup elevates. Require explicit confirmation for the exact channel, version, and commit. `--json` never grants consent.

Offer the newest eligible build across cumulative channels. Beta includes Stable, and Nightly includes both. Only rollback may downgrade. Trials and development builds never update.

Verify the manifest signature before reading it. Accept only this repository's GitHub release installers. Check size and checksum at download and again before setup. Keep the installer locked until setup starts. Stop on failure. Delete only verified installers.

## Versioning

Follow [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) for the CLI, configuration, and documented integrations.

Use `[workspace.package]` in `agent/Cargo.toml` as the single version for the shell, agent, and installers. Increment each beta number. Count `1.0.0-beta` as Beta 1.

Never reuse versions, move version tags, or replace published builds. Only the rolling Nightly prerelease and its `nightly` tag may move.

### Release Notes

Compare every entry with the previous release tag. Include only user-visible changes since that release. Omit bugs introduced and fixed between releases. Never edit published entries.

Use one `## <version>` heading per release, a one-line summary, and short bullets under `### New Features` and `### Fixes`. Quote control names and describe the final behavior. Nightly notes use commit subjects.

### Cutting a Release

1. On `dev`, set the workspace version and run `cargo update --workspace` in `agent/`.
2. Review `docs/unreleased.md` against the previous tag. Move the notes to the top of `CHANGELOG.md` under the exact version and start a fresh draft.
3. Run `.\tools\dev.ps1 check` and commit after it passes.
4. On `main`, run `git merge --no-ff dev -m "release: <version>"`. Omit the leading `v` from the subject. Keep the merge local until tagged.
5. Tag that merge with `git tag -m "<message>" v<version>`. Example messages are `release beta 2`, `release rc`, and `release 1.1.0`.
6. The maintainer pushes both together with `git push --atomic origin main v<version>`. Leave the mirror out of releases.
7. The maintainer checks the draft title, notes, four installers, `update.json`, and `update.json.sig` before publishing.

### Continuous Integration

A release push to `main` requires a matching version, changelog entry, and tag on the exact merge commit. Stop on mismatch. If the tag is missing, the maintainer can push it on that commit and rerun the failed workflow.

Other pushes to `main` build Nightlies. Publish only when `NIGHTLY_PUBLISHING` is `enabled`. Manual runs produce development artifacts. Other branches and tags alone trigger no builds.

**Never monitor CI.** The maintainer handles all CI monitoring. After a push, link the run and stop there.

Require all checks and both architectures to pass before signing or publishing. Build full and update installers for x64 and ARM64. Verify omitted assets against `build.json` before changing the installation. Publish the signed manifest only after verifying all four uploads.

### Update Signing

Use [minisign](https://jedisct1.github.io/minisign/) 2. Only the maintainer handles private keys. Never request, read, or expose them. Only the signing job may access the signing secret. Keep repository write access separate.

List both trusted public keys in `agent/crates/aeos-update/update-keys.txt`. Keep the backup private key offline. Ship new public keys before switching signers.

If the active key is lost, switch to the backup and add a new backup public key. If stolen, revoke the secret, remove the compromised public key, release with the backup, and warn users of older builds.

## Licensing and References

Only copy or vendor code with a GPL-3.0-compatible license. Keep its notices. Keep only source URLs for bundled wallpapers published for download. Credit them in the README and About page.

Use prior art for ideas only. GlazeWM can be read freely. Treat komorebi as read-only. Its license forbids works based on it. Never copy it, translate it line by line, or depend on it.
