# Windows Changes

Status: the agent, client, and installers build locally for x64 and ARM64. Earlier x64 recovery tests predate the new window manager. Its recovery checks are still open.

## Goal

Aeos replaces parts of the Windows 11 desktop. Installation includes required changes to taskbar behavior, input, and window management. Optional changes cover Windows panels, AI, ads, cloud features, privacy, theming, and sign-in.

The [phase index](#changes-by-phase) lists the changes in each phase. [DECISIONS.md](DECISIONS.md#windows-changes) explains the choices behind them.

The README's [disclaimer](../README.md#disclaimer) explains these changes and their risks for people installing Aeos. Keep it in step with this doc.

## Rules for Every Change

- **Installation.** A new install includes the required shell changes in the README. Optional groups start unchecked. Upgrades keep existing choices unless the user asks for a clean installation. Running a development clone leaves those settings alone.
- **Recovery records.** The agent saves original and intended values in `%ProgramFiles%\aeos\changes-<SID>.json` for the user and `changes-machine.json` for all accounts. It normally restores a value only if it still matches the recorded change. A conflict leaves the setting and record intact. Windows cannot report the [lock screen image](#manual-wallpaper) for comparison. [OneDrive uninstall](phase-5.md) has no recovery record.
- **Restore point.** Before the first machine-wide change in a session, the agent creates a System Restore point ([SRSetRestorePointW](https://learn.microsoft.com/en-us/windows/win32/api/srrestoreptapi/nf-srrestoreptapi-srsetrestorepointw)), labeled as made by Aeos. Windows allows one per 24 hours by default, so a second change the same day reuses the earlier point. Windows only creates restore points when System Protection is on for the system drive.
- Uninstall asks which changes to keep. It tries to show hidden windows, restore Windows notification banners, and undo Aeos automatic sign-in even if another step fails. It then checks the installation receipt. If recovery fails or the receipt cannot be verified, setup stops before optional reversals and keeps the agent and remaining recovery records. Check `%LOCALAPPDATA%\aeos\setup.log`. For a receipt error, restore `%LOCALAPPDATA%\aeos\installation.json` from a backup of the same installation and retry.
- **Windows 11 only.** Every change that relies on undocumented behavior is listed with the Windows build it was verified on and what happens if it fails, the way waku lists its [undocumented APIs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md).
- **Any method, injection last.** Documented APIs and settings come first, then undocumented registry values and window tricks. Code injection is allowed, but only [after 1.0](#injection).
- **No duplicate system panels.** Where Windows Settings already does the job (startup apps, Windows Update, power, default apps), aeos shows a button that opens the right page ([ms-settings URIs](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings-app)) or Control Panel applet.

## The Agent

A Rust program, `aeos-agent`, does everything QML and waku can't: system settings, keyboard hooks, window tricks, and workspaces.

- **Stack:** stable Rust (edition 2024) with the MSVC toolchain, for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`. The agent is built and tested on Windows. Crates (versions checked 2026-12-12, all GPL-3.0-compatible):

  | Crate | Version | Use |
  | --- | --- | --- |
  | [windows](https://crates.io/crates/windows) | 0.101.0 | Microsoft's bindings for Win32, COM and WinRT ([windows-rs](https://github.com/microsoft/windows-rs)) |
  | [windows-registry](https://crates.io/crates/windows-registry) | 0.101.0 | registry changes |
  | [interprocess](https://crates.io/crates/interprocess) | 2.4.11 | blocking named pipes that take a security descriptor |
  | [clap](https://crates.io/crates/clap) | 4.6.10 | the command-line client |
  | [serde_json](https://crates.io/crates/serde_json) | 1.0.157 | the journal and settings, read with strict types (`deny_unknown_fields`) |

- **Threads:** plain threads, one per job, and no async runtime. A low-level hook is called on the thread that installed it, so the keyboard hook gets its own thread with a Win32 message loop (`GetMessageW`). COM objects created in a single-threaded apartment stay on their thread. The pipe server handles each connection on its own thread with blocking reads. Changes take one lock, so they run one at a time, while status requests answer without waiting for it.
- **Two programs:**
  - `aeos-agent.exe` is the running agent. It is a GUI-subsystem program (`#![windows_subsystem = "windows"]`), so no console window appears.
  - `aeosctl.exe` is the console client. It sends one request to the agent and prints the answer as JSON. It is a separate program because a GUI-subsystem program's output doesn't reach a terminal, and "revert all" must work from a terminal and in Safe Mode.
- **Privileges:** it runs as you, elevated, started at sign-in by a scheduled task set to run with highest privileges ([RunLevel](https://learn.microsoft.com/en-us/windows/win32/taskschd/principal-runlevel)). No UAC prompt at sign-in. Elevated, its keyboard hook also works while an admin window has focus. It is not a SYSTEM service: services run in session 0, which can't reach your desktop, keyboard or per-user settings ([session 0 isolation](https://learn.microsoft.com/en-us/windows/win32/services/interactive-services)).
- **Never launches your apps.** An app started by the elevated agent would run elevated too. Every launch goes through waku: the agent asks the shell (`wakuc call aeos ...`) and the shell starts the app with `S.AppsService` or `S.Shell`.
- **Location:** `%ProgramFiles%\aeos`, which only admins can write, so nothing can replace the binary that runs elevated. The shell's files stay in `%LOCALAPPDATA%\Programs\aeos` (the waku config home).
- **Small, fixed surface.** The agent only knows a catalog of named, reversible changes. It never runs commands or writes paths it is handed. It treats the settings JSON as untrusted input. Its named pipe only accepts your account.
- **Talking to the shell:**
  - Shell to agent: QML runs `aeosctl <verb> --json` with waku's `Process` (same API as [Quickshell's Process](https://quickshell.org/docs/types/Quickshell.Io/Process/)). `aeosctl` forwards the request to the running agent over the named pipe and prints the JSON answer.
  - Agent to shell: `wakuc call aeos <function> [arguments]` into an `IpcHandler { target: "aeos" }` in `shell.qml` ([wakuc: call](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#call-a-shell-function)).
- **Code layout:** `agent/` is a Cargo workspace.

  ```
  agent/
    Cargo.toml                 workspace
    crates/aeos-agent-core/    no Windows calls: change catalog, journal, apply and revert planning, key-map model, pipe messages
    crates/aeos-agent/         Windows code: aeos-agent.exe and aeosctl.exe, as two [[bin]] targets
  ```

  The `aeos-agent-core` tests check the logic without touching the system.
- **Building and testing** (on Windows, with Visual Studio Build Tools and its C++ workload; ARM64 builds also need the ARM64 build tools):

  ```powershell
  cargo fmt --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
  cargo build --release --target x86_64-pc-windows-msvc
  cargo build --release --target aarch64-pc-windows-msvc
  ```

- **Known gaps:**
  - Pipe security is set by hand: build the security descriptor from an SDDL string that grants only your account (`ConvertStringSecurityDescriptorToSecurityDescriptorW`) and give it to the pipe.
  - Win32 calls are `unsafe`. Keep them in small wrapper functions inside `aeos-agent`, so the rest of the code stays safe.

### Prior Art

Other Windows tools solve the same problems. Read them for ideas. aeos writes its own code against the current `windows` crate and copies nothing.

| Project | License | How aeos uses it |
| --- | --- | --- |
| [GlazeWM](https://github.com/glzr-io/glazewm) | GPL-3.0, Rust | Ideas for the keyboard hook, window events and hiding windows. The [window manager](#window-manager) declares the same undocumented `IApplicationViewCollection` interface to hide windows. Not a dependency: its crates aren't published, need nightly Rust and use `windows` 0.52. Links below are pinned to commit `5709ad0`. |
| [komorebi](https://github.com/LGUG2Z/komorebi) | Komorebi License 2.0.0 (based on PolyForm Strict 1.0.0) | Read only. The license doesn't allow new works based on it, so never copy it, translate it line by line, or depend on it. It uses `windows` 0.62, close to aeos's version, so it shows current API usage well. Links below are pinned to commit `72aa4c9`. |
| [win-hotkeys](https://github.com/iholston/win-hotkeys) | MIT, Rust | A published crate for global hotkeys through a low-level keyboard hook. It can be a dependency, or vendored with its notice. |
| [ManagedShell](https://github.com/cairoshell/ManagedShell) | Apache-2.0, C# on WPF | The shell mode reference. Its logic can be ported. |

## Manual Wallpaper

[Phase 3](phase-3.md#wallpaper) added an optional manual wallpaper change, and [phase 6](phase-6.md#wallpaper) made it cover every virtual desktop and the lock screen. The gallery and picker run in the shell. The agent accepts a wallpaper choice separately from the installer switches.

- `aeosctl prepare-wallpaper <path> [--lock-screen]` checks the choice and records the original and intended images in the `all-desktops-wallpaper` record. The agent reads the current wallpaper through `IDesktopWallpaper`. It requires one restorable local image across all monitors. Slideshows and mixed backgrounds are unsupported.
- Every virtual desktop must show the same image. A desktop with its own image has a `Wallpaper` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops\Desktops\{id}`. This undocumented value was checked on Windows 11 build 26300. A differing image blocks the change.
- With `--lock-screen`, the agent also records the lock screen's picture (`LockScreen.OriginalImageFile`) and Spotlight's `RotatingLockScreenEnabled` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager`, in the `lock-screen` record. The Spotlight value is undocumented and was readable on build 26300.
- The shell checks the image again and sets it on every desktop with waku's `setWallpaperAllDesktops`. waku's lock-screen sync is on only with lock-screen sync on. `aeosctl confirm-wallpaper` verifies the result. The journal keeps the previous image during the change in case the shell exits.
- `aeosctl revert all-desktops-wallpaper` restores the original through the shell's `restoreWallpaper` IPC call, which sets every desktop, and only when the image still matches. If the shell isn't running, the agent restores the current desktop only.
- `aeosctl revert lock-screen` puts the original picture back with `LockScreen.SetImageFileAsync` and writes Spotlight's value back. Windows can't report the lock screen's picture in a form Aeos can compare, so this revert is the one that doesn't check the current value first. If Spotlight doesn't come back or the picture is missing, Settings offers Settings > Lock screen.
- A Phase 3 `wallpaper` record covers one desktop. It still reverts as before, only on the recorded desktop, and blocks a new wallpaper change until it is restored.
- Uninstall offers to keep the wallpaper and lock screen. A lock screen Windows won't restore doesn't stop uninstall. The agent never writes to the selected file.

## Agent Foundations

Built with [phase 1](phase-1.md#installer).

**Scope**

- The agent: single instance (`CreateMutexW`), scheduled-task autostart, the named pipe (`interprocess`, with the security descriptor from [Known Gaps](#the-agent)), a check of who connected (`GetNamedPipeClientProcessId`), `aeosctl`, the `wakuc call` bridge.
- The change engine: catalog, journal, revert one, revert all, restore point (`SRSetRestorePointW`).
- It handles Snap Layouts, Snap Assist, window animations, supported Win shortcuts, and optional notification pop-ups.
- Inno Setup installs the agent in Program Files and registers its elevated sign-in task. A temporary task runs the per-user setup without elevation, through `conhost --headless` so no console window opens. Its exit code goes through a file in `%LOCALAPPDATA%\aeos`, because conhost does not pass it on. The first installer checked the generated bindings with `aeosctl check-keys` and omitted shortcuts Windows already owned, until the [keyboard hook](#keyboard-hook) retired both. The uninstaller asks which changes to keep.
- [Clean installation](phase-9.md#installer-upgrades) during an upgrade resets Aeos preferences. It preselects changes recorded and still applied by Aeos, plus the two wallpaper preferences. Unchecking an option requests its recorded original through the agent. Settings that already matched in Windows and options outside setup stay alone. Previous removals are never repeated just because they remain checked.

**Done When**

- Every phase 1 change applies, shows its status and reverts through the agent.
- "Revert all" works from the command line on a machine with aeos stopped.
- The `aeos-agent-core` tests pass.

**Decisions**

- The journal is a JSON object keyed by change name. Missing registry values are distinct from zero. The protected directory prevents ordinary processes from supplying recovery data to the elevated agent.
- `aeosctl status --json` reports `recorded` and `applied` separately. A Windows setting can already match without a record. Use `apply` or `revert` with `snap-flyout`, `snap-bar`, `snap-assist`, or `animations`. The first three use the Explorer values `EnableSnapAssistFlyout`, `EnableSnapBar`, and `SnapAssist`. Animations use `SystemParametersInfo`. Upgrades undo the former `shortcuts` change to `DisabledHotkeys`.
- Use `aeosctl revert-all` while the agent is running. With it stopped, run the installed `aeosctl revert-all --offline` from an elevated terminal as the same account. Test Safe Mode separately.
- If System Protection is off, pause machine-wide changes and ask the user to enable it before retrying.

## Notification Pop-ups

Enable Aeos notification pop-ups under Aeos Panels in setup or Settings > Windows. The agent records `notification-popups` for the current account. This works independently of Win+N. Keep Windows notifications and history enabled. Apps that draw their own windows bypass the Windows notification feed.

The installed shell reports listener availability to `aeosctl notifications` every five seconds while enabled. The agent also checks Windows listener access. It enumerates senders under `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings`, including nested app IDs. It skips senders with `Enabled` or `ShowInActionCenter` set to zero. It records each original `ShowBanner` DWORD or its absence before writing zero. It leaves history, sound, and Do Not Disturb settings alone. A new app can show a Windows banner before the next check.

The shell queues messages for the returned app IDs, including apps whose banners were already off. The journal stores sender IDs and settings only. The agent restores its writes on disable, uninstall, recovery, loss of access, or a missed heartbeat for 15 seconds, checked every five seconds. It preserves later manual banner changes. If both processes stop, restarting the agent or using offline recovery restores recorded settings.

These registry settings are undocumented. On Windows 11 x64 build 26300.10253, turning off Signal banners set `ShowBanner` to zero. A Windows PowerShell notification used a nested sender key. Installed suppression and restoration still need the [notification checks](phase-9.md#notifications).

## Keyboard Hook

Built alongside [phase 2](phase-2.md). The agent installs a low-level keyboard hook ([LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)), which `wakukeys` doesn't have ([keymap: open points](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/keymap/design.md#open-points)). [Phase 4](phase-4.md) added remaps, a `WH_MOUSE_LL` hook on the same thread for Super+drag, and Aeos panels on Windows' keys. Each is an optional change recorded in the journal.

**Scope**

- The agent handles global shortcuts and waku runs with `--no-keys`. The launcher handles its local shortcuts in QML.
- **The bindings** are the i3/Sway-style defaults listed in [KEYS.md](KEYS.md). The default binding table lives in `aeos-agent-core`. The agent reads the keys modifier and [custom shortcuts](#custom-shortcuts) from the settings JSON.
- With Win as the modifier, tapping Win alone does nothing. Ctrl+Esc still opens Start.
- **Crash guard:** if aeos fails to start 3 times in a row at sign-in, the agent turns off its key handling, so Windows stays usable.
- **Recovery hotkey.** Win+Ctrl+Alt+Backspace stops shortcut handling and the window manager for this sign-in. The agent attempts to show the Windows taskbar and the windows it hid. Other Windows changes remain in effect.
- **Agent crashes:** the scheduled task retries up to three times at one-minute intervals. The installer updates this task on upgrade. The agent saves recovery and crash guard decisions with the sign-in time in `%ProgramFiles%\aeos\recovery-<SID>.txt`. A restart honors that decision until the next sign-in. Uninstall removes the file.
- **Retired with the hook:** `keys.conf`, `wakukeys` and its sign-in task, `aeosctl check-keys`, and the `shortcuts` change. An upgrade reverts `shortcuts` through the journal before removing it from the catalog.

**How**

- aeos writes its own hook. win-hotkeys doesn't cover remaps, Super+drag or the recovery hotkey, and two low-level keyboard hooks in one process compete.
- One `WH_KEYBOARD_LL` hook (`SetWindowsHookExW`, `CallNextHookEx`) on the hook thread.
- The hook callback matches the key and queues the action. Nested input passes through. A worker runs `wakuc` with fixed arguments. A five-second timeout ends a stalled command and drops shortcuts queued during the stall. Recovery bypasses this queue. The terminal starts through `wakuc call aeos`, because the agent never launches apps.
- `aeosctl keys` reports hook state and the latest hook and command errors. The agent keeps errors in memory without recording keystrokes. `keys restart` replaces both hooks and clears transient input state. `aeosctl reload` rereads the modifier, custom shortcuts, and tiling settings.
- Windows can silently remove a hook that exceeds `LowLevelHooksTimeout` (at most 1000 ms). The hook thread reinstalls both hooks every 60 seconds. A fresh modifier press clears stale keys if both releases were missed.
- `aeosctl keys diagnose` starts or reads a history of up to 32 actions in memory. It records action names, delays, and errors. It never records typed text or raw keystrokes. `aeosctl keys stop-diagnostics` clears the history.
- After a Win combination, the hook sends the unassigned virtual key `0xE8`, so Start doesn't open when Win is released.
- Prior art: GlazeWM's [keyboard_hook.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/keyboard_hook.rs) and [win-hotkeys](https://github.com/iholston/win-hotkeys).

**Done When**

- Every binding in [KEYS.md](KEYS.md) works, including over an admin window.
- A Win tap does nothing, and Ctrl+Esc opens Start.
- The recovery hotkey returns every key to Windows' behavior.

**Decisions**

- aeos's own hook, the recovery hotkey Win+Ctrl+Alt+Backspace, a crash-guard threshold of 3 failed starts, and a required hook.
- The agent retries every 60 seconds even if the first hook installation failed. It keeps the previous hooks until both replacements succeed.
- A lone Win tap does nothing only with Win as the modifier. The hook swallows the Win key-up and sends `0xE8` before releasing Win, so Windows sees a combination instead of a tap. The same applies to Alt or Ctrl+Alt after one of their bindings, so a lone Alt release doesn't open an app's menu.
- Recovery turns the hook's handling off and runs `wakuc taskbar show`. Key handling returns at the next sign-in.
- The crash guard counts a start as failed when `wakuc status` doesn't report `error=none` within 120 seconds of the agent starting.

## Window Manager

Built with [phase 8](phase-8.md). The agent keeps nine workspaces per monitor, tiles their windows, and hides the windows of workspaces that aren't shown. waku runs with `--no-tiling`, so its own tiler never moves a window.

**How**

- One agent thread owns every window operation. It has a Win32 message loop, a hidden top-level window for display, power, session, and shutdown messages, and `SetWinEventHook` hooks for window create, destroy, show, hide, focus, minimize, move, resize, and cloak events. Callbacks only queue the event and wake the thread. Keys, drags, and pipe requests reach it through a channel.
- The layout and workspace logic lives in `aeos-agent-core` (`geometry.rs`, `layout.rs`, `tiling.rs`, `workspaces.rs`), so it is tested without Windows. The thread compares the planned frames and hidden set with the windows and applies only the difference.
- Windows are placed one at a time with `SetWindowPos` and `SWP_ASYNCWINDOWPOS`. `DeferWindowPos` is not used: it moves the whole batch or nothing, so one window that refuses blocks every other, and it waits for each window's thread, so a hung app stalls the agent. waku's tiler made the same choice.
- The agent checks window order every 100 ms while a shown workspace has both managed floats and tiles. Windows can change that order while the same window has focus. The agent moves at most one misplaced float per monitor on each check, just above the highest ordinary tile. It preserves keyboard focus and float order. The correction skips hidden, minimized, and always-on-top windows, and tiles that fill the monitor.
- Hidden workspaces are cloaked through `IApplicationViewCollection` and `IApplicationView::SetCloak`, the undocumented interface Explorer uses for virtual desktops. It runs in a single-threaded apartment. Cloaking was verified on Windows 11 build 26300.10253, by a test (`cargo test -p aeos-agent --lib -- --ignored cloak`) and by the installed elevated agent. When it fails, the call returns an error HRESULT, or the window has no view (`GetViewForHwnd` fails), for example while Explorer restarts. The agent then retries once with fresh COM objects.
- If cloaking still fails, the agent suspends workspace switching until it restarts. It gathers windows on the visible workspaces, tries to show hidden windows, and reports the error in `aeosctl windows` and Settings > Tiling. Tiling keeps working.
- Before hiding a window, the agent records its handle, process ID, process start time, and class in `%ProgramFiles%\aeos\hidden-<SID>.json`. Restoring a journaled window and reusing its assignment both check all three identity fields. For windows outside that journal, startup still checks the process ID and start time in `workspaces-<SID>.json`.
- Recovery skips closed windows and reused handles. If Windows cannot confirm a window's identity or show it, Aeos keeps its record for retry, tries the remaining windows, and reports the failure.
- Startup attempts to show every journaled window before applying the saved workspaces. Windows on inactive workspaces can be hidden again once startup recovery succeeds. A failed restore keeps workspace management off for that run.
- The agent saves the Windows sign-in time with the workspaces. A new sign-in starts each monitor on workspace 1. A restart during the same sign-in keeps the active workspaces. If either time is unavailable, the agent keeps the selections only if a saved window still matches. Apps already open at startup follow placement rules without switching workspaces.
- `aeosctl windows restore` gathers windows and suspends switching until the agent restarts. Uninstall and live `revert-all` request the same operation. Live and offline `revert-all` attempt window recovery before loading the Windows changes journal and report failures from both steps.
- Normal shutdown, sign-out, the recovery hotkey, and the crash guard also request window recovery. With keys disabled, startup attempts to show the journaled windows without starting the window manager.
- Display changes, work area changes, resume, and unlock refresh the monitors. Windows on a monitor that disconnects normally move to the same workspace numbers on a remaining monitor. While switching is suspended, they move to its visible workspace instead. Restarting Explorer also leaves recovered windows visible. A monitor that reconnects starts empty.
- The agent checks the visible waku bar on each monitor when the bar or work area changes. If Windows omits the bar from the work area, tiling starts below its lower edge. This leaves the Windows work area and fullscreen bounds unchanged.
- Focus moving to a window on a hidden workspace shows that workspace. For 300 ms after a shown window closes, hides, or minimizes, or after Aeos hides windows, that doesn't happen, so Windows' own focus changes don't switch workspaces.
- The agent tells the shell about changes with `wakuc call aeos workspacesChanged`, at most every 100 ms. The shell reads the state with `aeosctl windows --json` and sends switches, moves, and layout changes through `aeosctl windows`.
- Windows' virtual desktops are left alone. A window that another virtual desktop cloaks, or a minimized window, keeps its workspace but gets no tile.
- Prior art: GlazeWM's window events and its `IApplicationViewCollection` declarations. Nothing was copied from komorebi.

## Custom Shortcuts

Settings > Keys saves overrides in `keys.bindings` and app and command definitions in `shellActions`. The agent checks every override: the action must exist, the shortcut must parse and need Win, Ctrl, or Alt, no two actions may share it, and it can't be Win+L, Ctrl+Alt+Delete, or the recovery shortcut. If any check fails, the agent uses the defaults and reports why. An override may take a shortcut Windows owns. Settings asks first and names what Windows did with it.

The elevated agent never runs commands or starts apps. For an app or command shortcut it sends `wakuc call aeos runBinding <id>`, and the shell looks up the action and runs it as the user.

## Sign-In

The installer and Settings offer `skip-lock-screen` and `sign-in-background`. The first sets the NoLockScreen policy for the PC. The second uses the current account's lock screen image. The agent checks the edition and registry access first. See [phase 7](phase-7.md#apis-used) for the Windows APIs and verification limits.

Only the explicit setup action in Settings requests the native password dialog. A group apply skips `automatic-sign-in`. The agent checks the current local account and refuses existing automatic sign-in. It records the Winlogon account, domain, and enable flag in the machine journal. The password goes only to Windows. As with [Autologon](https://learn.microsoft.com/en-us/sysinternals/downloads/autologon), an administrator can recover it.

Revert, offline recovery, and uninstall disable Aeos automatic sign-in and delete its LSA secret. Uninstall does this even when keeping the other sign-in settings. A conflicting account prevents restoration. Aeos leaves Windows Hello alone.

## Changes by Phase

Each phase below has its own doc with scope, APIs, and decisions. [DEVELOPMENT.md](DEVELOPMENT.md#phases) has each phase's state.

- [Phase 4: Keys, Mouse, and Windows Panels](phase-4.md) (finished): keyboard remaps, mouse and pointer, window behavior, and Aeos panels on Windows' keys.
- [Phase 5: Debloat and Privacy](phase-5.md) (finished): AI, ads, web and cloud features, and tracking.
- [Phase 6: Theme Sync, Focus Border, and Wallpapers](phase-6.md) (finished): Windows' mode, accent, window frames, wallpaper, and lock screen follow the theme.
- [Phase 7: Sign-In, Hotkeys, and UI Cleanup](phase-7.md) (finished). Skip the lock screen on supported editions, show the lock screen picture at sign-in, and optionally sign in to a local account at startup.
- [Phase 8: Aeos Workspaces and Tiler](phase-8.md) moved workspaces and tiling into the agent's [window manager](#window-manager). The hook handles [custom shortcuts](#custom-shortcuts), and the shell runs apps and commands.
- [Phase 9: Hardening](phase-9.md) adds upgrade choices and carries forward the installed checks, starting with recovery.

## After 1.0

Not scheduled. After 1.0 these move to the planned-features doc. See [Releases](DEVELOPMENT.md#releases).

### Injection

- Hide title bars where an app allows it. Square corners and themed title bars moved to [phase 6](phase-6.md), which sets them with DWM attributes.
- Anything the phases couldn't do cleanly.
- **How:** aeos's own injector. The mod DLLs are Rust `cdylib`s, so no runtime is loaded into the target process, and they use a detour crate such as [retour](https://crates.io/crates/retour).
- **To settle first:** the detour crate (retour 0.4 is an alpha release, and 0.3.1 is the last stable one), how the injector loads the DLLs, and how antivirus software reacts to it.

### Shell Mode

Needs [phase 8](phase-8.md), because waku reads virtual desktops from Explorer, so they vanish when Explorer isn't running.

- aeos becomes the Windows shell for your account through the per-user `Shell` value under `HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon`, as Cairo does ([ManagedShell's EnvironmentHelper](https://github.com/cairoshell/ManagedShell/blob/master/src/ManagedShell.Common/Helpers/EnvironmentHelper.cs)). Explorer then doesn't start.
- aeos must take over what Explorer did: start the startup apps (Run keys, the StartupApproved lists and the Startup folders, see ManagedShell's [StartupRunner](https://github.com/cairoshell/ManagedShell/blob/master/src/ManagedShell.Common/SupportingClasses/StartupRunner.cs)), host the tray's service objects, and anything else Explorer hosts (check notifications first).
- The recovery hotkey starts `explorer.exe`.
- [ManagedShell](https://github.com/cairoshell/ManagedShell) (C# on WPF, Apache-2.0) is the main reference. WPF code can't be used from Rust, so its logic gets ported.

### Research Later

- A cursor theme that matches the aeos theme.
- Windows' sound scheme (for example "No sounds").
- Replacing Segoe UI as the system font.
