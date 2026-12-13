# Development

Where Aeos stands: what is built, what has been checked on Windows, and what still needs testing. The plans themselves are in [docs/](docs/).

## Status

Development build. Phases 0 through 3.5 are built, along with the agent and its keyboard hook. Phases 4 through 9 lead to 1.0. Aeos targets the waku release in [`WAKU_VERSION`](WAKU_VERSION).

## Phases

| Phase | State |
| --- | --- |
| [Phase 0: Structure and Docs](docs/phase-0.md) | Built |
| [Phase 1: Daily Driver](docs/phase-1.md) | Built |
| [Phase 2: Polish](docs/phase-2.md) | Built |
| [Phase 3: Extras](docs/phase-3.md) | Built |
| [Phase 3.5: Shell Polish](docs/phase-3.5.md) | Built |
| [Phase 4: Keys, Mouse, and Windows Panels](docs/phase-4.md) | Planned |
| [Phase 5: Debloat and Privacy](docs/phase-5.md) | Planned |
| [Phase 6: Theme Sync, Focus Border, and Wallpapers](docs/phase-6.md) | Planned. Dustveil's wallpaper is in the repo. |
| [Phase 7: Sign-In](docs/phase-7.md) | Planned |
| [Phase 8: Aeos Workspaces and Tiler](docs/phase-8.md) | Planned |
| [Phase 9: Hardening](docs/phase-9.md) | Planned. Ends with 1.0. |
| [After 1.0](docs/os-changes.md#after-10) | Injection, shell mode, and research items |

The agent's parts are in [docs/os-changes.md](docs/os-changes.md): [agent foundations](docs/os-changes.md#agent-foundations), built with phase 1, and the [keyboard hook](docs/os-changes.md#keyboard-hook), built with phase 2.

## Verified

- The new bar defaults in an isolated trial on Windows 11 x64: media right of the workspaces and cut at 180 px, the window title in the center, and no running apps. The weather widget stayed hidden without a location, showed the temperature with one, and `toggle home` opened Central Command on Home.
- Phase 3.5 on Windows 11 x64 with waku 0.13.4. An isolated trial scrolled through 20 sample notifications, showed the empty state, and opened the popup with the bell hidden. The agent's `wakuc` command toggled the popup. Qt clicks on sample messages separated dismiss from open.
- Popup and page transitions ran with motion on and opened immediately with it off. Changing formats during a task edit preserved February 29, 2028, at 14:30. Format and motion preferences survived a reload. Qt tests cover US, UK, Canadian French, Taiwanese Chinese, and Egyptian Arabic formats.
- Phase 3 on Windows 11 x64 with waku 0.13.4. Isolated trials opened Central Command, rendered wide and narrow layouts, saved tasks and notes, and recovered an expired timer into a long break with a toast after restart. Corrupt files blocked writes.
- The due-date picker selected February 29, 2028, displayed it as 29/02/2028, reopened on the correct month, and cleared it. A sample city search and forecast worked. The gallery listed local images with lock-screen sync off. The agent refused the current background in a read-only recovery check.
- On x64, the Phase 2 agent reported its active bindings, recovery chord, and recorded changes. `aeosctl revert-all --help` and the recovery chord unit test passed. `wakuc` opened and closed Settings and the launcher.
- The bar and overlays have run on Windows 11 x64.
- The installers have compiled for x64 and ARM64.
- An upgrade from the first version has run on x64. It kept the settings and Windows changes, removed `keys.conf` and `wakukeys`, and started the agent's keyboard hook.

## Known Issues

- Reinstalling or upgrading overwrites your settings in `%LOCALAPPDATA%\aeos\settings.json`. It should keep them. Deferred.

## Needs Testing

- Live revert-all, the Phase 3.5 upgrade, manual wallpaper apply, recovery, and uninstall on a restorable desktop.
- Mod+Shift+N with the installed agent, multiple bars, and opening, dismissing, and clearing real Windows notifications.
- Real keyboard and clipboard use, timer audio, sleep and resume, multiple monitors, and display scaling.
- A new installation, including the font page.
- Every key binding, including over an admin window.
- A lone Win tap, Ctrl+Esc, and the recovery hotkey.
- The crash guard.
- The popups on the installed shell: quick settings, the clock popup, the tray chevron, the OSD, and the launcher's actions and run commands.
- An installation on ARM64.
- Full-day use.
