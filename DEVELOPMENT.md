# Development

Where Aeos stands: what is built, what has been checked on Windows, and what still needs testing. The plans themselves are in [docs/](docs/).

## Status

Development build. Phases 0 to 2 are written, along with the agent and its keyboard hook. Aeos targets the waku release in [`WAKU_VERSION`](WAKU_VERSION).

## Phases

| Phase | State |
| --- | --- |
| [Phase 0: Structure and Docs](docs/phase-0.md) | Built |
| [Phase 1: Daily Driver](docs/phase-1.md) | Built |
| [Phase 2: Polish](docs/phase-2.md) | Built. The settings window, quick settings, the OSD, the clock popup, the extra bar widgets, the collapsible tray, launcher actions, and the installer font choice. |
| [Phase 3: Extras](docs/phase-3.md) | Planned |

## Windows Track

| Stage | State |
| --- | --- |
| [Stage 0: Agent Foundations](docs/os-changes.md#stage-0-agent-foundations) | Built |
| [Stage 1: Debloat and Privacy](docs/os-changes.md#stage-1-debloat-and-privacy) | Planned |
| [Stage 2: Keys and Input](docs/os-changes.md#stage-2-keys-and-input) | Keyboard core built. Remaps, the mouse hook, pointer settings, and window behavior are planned. |
| [Stage 3: Explorer UI Replacements](docs/os-changes.md#stage-3-explorer-ui-replacements) | Planned |
| [Stage 4: Theme Sync and Focus Border](docs/os-changes.md#stage-4-theme-sync-and-focus-border) | Planned |
| [Stage 5: Sign-In](docs/os-changes.md#stage-5-sign-in) | Planned |
| [Stage 6: Aeos Workspaces and Tiler](docs/os-changes.md#stage-6-aeos-workspaces-and-tiler) | Planned |
| [Stage 7: Injection](docs/os-changes.md#stage-7-injection) | Planned |
| [Stretch: Shell Mode](docs/os-changes.md#stretch-shell-mode) | Planned |

## Verified

- The bar and overlays have run on Windows 11 x64.
- The installers have compiled for x64 and ARM64.
- An upgrade from the first version has run on x64. It kept the settings and Windows changes, removed `keys.conf` and `wakukeys`, and started the agent's keyboard hook.

## Needs Testing

- A new installation, including the font page.
- Every key binding, including over an admin window.
- A lone Win tap, Ctrl+Esc, and the recovery hotkey.
- The crash guard.
- The popups on the installed shell: quick settings, the clock popup, the tray chevron, the OSD, and the launcher's actions and run commands.
- An installation on ARM64.
- Full-day use.
