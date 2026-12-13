# Windows Modification Track

Status: the agent, client, and installer build for x64 and ARM64. The local pipe and read-only status request have been tested on x64. System changes and recovery need a disposable Windows installation.

## Goal

Turn aeos from a bar into a full Windows desktop replacement, one opt-in change at a time. The track changes core parts of Windows: AI, ads and cloud features, privacy, keys and input, Explorer's own UI, theming, sign-in, and later workspaces, window decoration and even the shell itself.

The track runs beside [phases 1-3](decisions.md#phases). Each stage starts when what it depends on exists. The choices behind it are in [decisions.md](decisions.md#windows-track).

The README's [disclaimer](../README.md#disclaimer) explains these changes and their risks for people installing Aeos. Keep it in step with this doc.

## Rules for Every Change

- **Installation.** The normal install includes the required shell changes in the README. Optional groups such as "AI off" are unchecked. Running a development clone leaves those settings alone.
- **Recorded and revertible.** Before writing, the agent saves the original and intended values in `%ProgramFiles%\aeos\changes-<SID>.json`. It only restores a setting when the current value matches the recorded change. A conflict leaves the setting and the record intact.
- **Restore point.** Before the first machine-wide change in a session, the agent creates a System Restore point ([SRSetRestorePointW](https://learn.microsoft.com/en-us/windows/win32/api/srrestoreptapi/nf-srrestoreptapi-srsetrestorepointw)), labeled as made by Aeos. Windows allows one per 24 hours by default, so a second change the same day reuses the earlier point. Windows only creates restore points when System Protection is on for the system drive.
- **Uninstall asks per group** which changes to keep.
- **Windows 11 only.** Every change that relies on undocumented behavior is listed with the Windows build it was verified on and what happens if it fails, the way waku lists its [undocumented APIs](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/architecture.md).
- **Any method, injection last.** Documented APIs and settings come first, then undocumented registry values and window tricks. Code injection is allowed but only in [stage 7](#stage-7-injection).
- **No duplicate system panels.** Where Windows Settings already does the job (startup apps, Windows Update, power, default apps), aeos shows a button that opens the right page ([ms-settings URIs](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings-app)) or Control Panel applet.

## The Agent

A Rust program, `aeos-agent`, does everything QML and waku can't: system settings, keyboard hooks, window tricks, and later workspaces.

- **Stack:** stable Rust (edition 2024) with the MSVC toolchain, for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`. The agent is built and tested on Windows. Crates (versions checked 2026-12-12, all GPL-3.0-compatible):

  | Crate | Version | Use |
  | --- | --- | --- |
  | [windows](https://crates.io/crates/windows) | 0.101.0 | Microsoft's bindings for Win32, COM and WinRT ([windows-rs](https://github.com/microsoft/windows-rs)) |
  | [windows-registry](https://crates.io/crates/windows-registry) | 0.101.0 | registry changes |
  | [interprocess](https://crates.io/crates/interprocess) | 2.4.11 | blocking named pipes that take a security descriptor |
  | [clap](https://crates.io/crates/clap) | 4.6.10 | the command-line client |
  | [serde_json](https://crates.io/crates/serde_json) | 1.0.157 | the journal and settings, read with strict types (`deny_unknown_fields`) |

- **Threads:** plain threads, one per job, and no async runtime. A low-level hook is called on the thread that installed it, so the keyboard hook gets its own thread with a Win32 message loop (`GetMessageW`). COM objects created in a single-threaded apartment stay on their thread. The pipe server is one thread with blocking reads; it only sees a handful of requests.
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
  - DISM, which manages optional Windows features such as Recall, isn't in the `windows` crate. Declare the few `dismapi` functions needed in an `extern "system"` block, or run `dism.exe` as a fixed catalog step.
  - Pipe security is set by hand: build the security descriptor from an SDDL string that grants only your account (`ConvertStringSecurityDescriptorToSecurityDescriptorW`) and give it to the pipe.
  - Win32 calls are `unsafe`. Keep them in small wrapper functions inside `aeos-agent`, so the rest of the code stays safe.

### Prior Art

Other Windows tools solve the same problems. Read them for ideas. aeos writes its own code against the current `windows` crate and copies nothing.

| Project | License | How aeos uses it |
| --- | --- | --- |
| [GlazeWM](https://github.com/glzr-io/glazewm) | GPL-3.0, Rust | Ideas for the keyboard hook, window events and hiding windows. Not a dependency: its crates aren't published, need nightly Rust and use `windows` 0.52. Links below are pinned to commit `5709ad0`. |
| [komorebi](https://github.com/LGUG2Z/komorebi) | Komorebi License 2.0.0 (based on PolyForm Strict 1.0.0) | Read only. The license doesn't allow new works based on it, so never copy it, translate it line by line, or depend on it. It uses `windows` 0.62, close to aeos's version, so it shows current API usage well. Links below are pinned to commit `72aa4c9`. |
| [win-hotkeys](https://github.com/iholston/win-hotkeys) | MIT, Rust | A published crate for global hotkeys through a low-level keyboard hook. It can be a dependency, or vendored with its notice. |
| [ManagedShell](https://github.com/cairoshell/ManagedShell) | Apache-2.0, C# on WPF | The shell mode reference. Its logic can be ported. |

## Manual Wallpaper

[Phase 3](phase-3.md#wallpaper) adds an optional manual wallpaper change. The installer never applies it. The gallery and picker run in the shell. The agent accepts a wallpaper choice separately from the installer switches.

- `aeosctl prepare-wallpaper <path>` checks the choice and records the original and intended images. The agent reads the current wallpaper through `IDesktopWallpaper`. It requires one restorable local image across all monitors. Slideshows and mixed backgrounds are unsupported.
- The agent reads the 16-byte `CurrentVirtualDesktop` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops`. This undocumented value was readable on Windows 11 build 26300. An unknown desktop blocks the change.
- The shell disables waku's lock-screen sync, checks the desktop and image again, and applies the picture. `aeosctl confirm-wallpaper` verifies the result. The journal keeps the previous image during the change in case the shell exits.
- `aeosctl revert wallpaper`, revert-all, and uninstall restore the original only on the recorded desktop and only when the image still matches. Uninstall offers to keep the wallpaper. The agent never writes to the selected file.

## Stage 0: Agent Foundations

Lands with [phase 1](phase-1.md#installer).

**Scope**

- The agent: single instance (`CreateMutexW`), scheduled-task autostart, the named pipe (`interprocess`, with the security descriptor from [Known Gaps](#the-agent)), a check of who connected (`GetNamedPipeClientProcessId`), `aeosctl`, the `wakuc call` bridge.
- The change engine: catalog, journal, revert one, revert all, restore point (`SRSetRestorePointW`).
- It handles Snap Layouts, Snap Assist, window animations, and supported Win shortcuts. Leave banners on until notification delivery has been verified.
- Inno Setup installs the agent in Program Files and registers its elevated sign-in task. A temporary task runs the per-user setup without elevation. The first installer checked the generated bindings with `aeosctl check-keys` and omitted shortcuts Windows already owned, until stage 2 retired both. The uninstaller asks which changes to keep. Optional groups remain unavailable until implemented.

**Done When**

- Every phase 1 change applies, shows its status and reverts through the agent.
- "Revert all" works from the command line on a machine with aeos stopped.
- The `aeos-agent-core` tests pass.

**Decisions at Stage Start**

- The journal is a JSON object keyed by change name. Missing registry values are distinct from zero. The protected directory prevents ordinary processes from supplying recovery data to the elevated agent.
- `aeosctl status --json` reports recorded and applied states. Use `apply` or `revert` with `snap-flyout`, `snap-bar`, `snap-assist`, `animations` or `shortcuts`. The first three use Explorer Advanced values EnableSnapAssistFlyout, EnableSnapBar and SnapAssist. Shortcuts extend DisabledHotkeys. Animations use SystemParametersInfo. These are per-user changes. Registry effects still need verification after sign-in. Windows banners stay on until listener delivery is verified.
- Use `aeosctl revert-all` while the agent is running. With it stopped, run the installed `aeosctl revert-all --offline` from an elevated terminal as the same account. Test Safe Mode separately.
- If System Protection is off, pause machine-wide changes and ask the user to enable it before retrying.

## Stage 1: Debloat and Privacy

Needs stage 0. The settings toggles need the [phase 2 settings window](phase-2.md#settings-window); until then the installer and the command line apply them.

**Scope** (one checkbox per group)

- **AI off:** remove the Copilot app and free the Copilot key; turn off and remove Recall and Click to Do; turn off the AI features in Notepad, Paint, Photos and Snipping Tool; turn off Copilot in Edge.
- **Ads and suggestions off:** Start's recommendations, lock screen tips and Spotlight promotions, suggested content in Settings and the "finish setting up" nags, tips notifications.
- **Web and cloud off:** web results in Windows Search; Widgets, the news feed and Win+W; OneDrive (stop it starting, or uninstall it); Edge's default-browser prompts, startup boost and background running.
- **Privacy:** the `AllowTelemetry` policy set to 0 ([Policy CSP: System](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system)). Every edition accepts it: Home and Pro treat it as "Required", Enterprise and Education turn diagnostic data off. Also tailored experiences, the advertising ID, activity history and feedback prompts off.
- **How:** registry and policy values through `windows-registry`; Store apps (Copilot and others) removed with the WinRT `PackageManager`; optional features such as Recall through DISM (see [Known Gaps](#the-agent)).
- **Settings overlay "Windows" section:** the group checkboxes, "revert all", and buttons that open Windows Settings for startup apps, Windows Update, power and default apps. Windows blocks setting default apps from code, so that one can only be a button.

**Done When**

- Each group turns on and off cleanly, and a reboot doesn't undo it.
- Reverting a group restores the recorded values.

**Decisions at Stage Start**

- The exact registry values, policies and package removals, checked on the current Windows 11 build.
- What "uninstall" means for each app (remove for the current user, or for all users).

## Stage 2: Keys and Input

Needs stage 0. The agent installs a low-level keyboard hook ([LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)), which `wakukeys` doesn't have ([keymap: open points](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/keymap/design.md#open-points)). The stage has two parts. The keyboard core is built alongside [phase 2](phase-2.md). The rest follows later.

**Scope: Keyboard Core**

- **One owner for keys.** The agent's hook handles every binding, and waku runs with `--no-keys`. The hook is a required install change. It can override Windows' own Win shortcuts without an Explorer restart. The actions still go through `wakuc` and the shell.
- **The bindings** are the i3/Sway-style defaults listed in [KEYS.md](KEYS.md). The binding table lives in `aeos-agent-core`. The agent reads only the keys modifier from the settings JSON.
- **The Win key alone does nothing.** Tapping it no longer opens Start. Start stays reachable with Ctrl+Esc.
- **Crash guard:** if aeos fails to start 3 times in a row at sign-in, the agent turns off its key handling, so Windows stays usable.
- **Recovery hotkey:** Win+Ctrl+Alt+Backspace, handled by the agent, restores Explorer's taskbar and Start and stops aeos's key handling.
- **Retired with this part:** `keys.conf`, `wakukeys` and its sign-in task, `aeosctl check-keys`, and the `shortcuts` change. An upgrade reverts `shortcuts` through the journal before removing it from the catalog.

**Scope: Later**

- **Remaps**, done live by the hook (no reboot): Caps Lock to Escape or to Ctrl (one setting), and the Copilot key (it sends Win+Shift+F23) to the launcher.
- **Pointer and keyboard settings:** focus follows the mouse (Windows' "X-Mouse", `SPI_SETACTIVEWINDOWTRACKING` in [SystemParametersInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow)), mouse acceleration off, no Sticky Keys and Filter Keys prompts.
- **Window behavior:** Super+left-drag moves a window and Super+right-drag resizes it, from anywhere in the window; Aero Shake off; Windows' Alt+Tab shows windows only (no Edge tabs) until stage 3 replaces it; no maximizing or arranging when a window is dragged to a screen edge.

**How**

- aeos writes its own hook. win-hotkeys doesn't cover remaps, Super+drag or the recovery hotkey, and two low-level keyboard hooks in one process compete.
- One `WH_KEYBOARD_LL` hook (`SetWindowsHookExW`, `CallNextHookEx`) on the hook thread. The later part adds a `WH_MOUSE_LL` hook. Remaps use `SendInput`, the pointer settings `SystemParametersInfoW`, and Super+drag `SetWindowPos`.
- The hook callback only matches the key and queues the action. A worker thread runs `wakuc` with fixed arguments. The terminal starts through `wakuc call aeos`, because the agent never launches apps.
- Windows silently removes a low-level hook that takes longer than `LowLevelHooksTimeout` (at most 1000 ms), and the program can't tell. From this stage the hook owns every binding, so each decision in the hook stays far below that limit. win-hotkeys, for example, waits at most 250 ms. The hook thread also installs the hook again every 60 seconds.
- After a Win combination, the hook sends the unassigned virtual key `0xE8`, so Start doesn't open when Win is released.
- Prior art: GlazeWM's [keyboard_hook.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/keyboard_hook.rs) and [win-hotkeys](https://github.com/iholston/win-hotkeys).

**Done When**

- Every binding in [KEYS.md](KEYS.md) works, including over an admin window.
- A Win tap does nothing, and Ctrl+Esc opens Start.
- The recovery hotkey returns every key to Windows' behavior.

**Decisions at Stage Start**

- Settled for the keyboard core: aeos's own hook, the recovery hotkey Win+Ctrl+Alt+Backspace, a crash-guard threshold of 3 failed starts, and a required hook.
- The hook is installed again every 60 seconds.
- A lone Win tap does nothing only with Win as the modifier. The hook swallows the Win key-up and sends `0xE8` before releasing Win, so Windows sees a combination instead of a tap. The same applies to Alt or Ctrl+Alt after one of their bindings, so a lone Alt release doesn't open an app's menu.
- Recovery turns the hook's handling off and runs `wakuc taskbar show`. Key handling returns at the next sign-in.
- The crash guard counts a start as failed when `wakuc status` doesn't report `error=none` within 120 seconds of the agent starting.
- The rest of the key map (scratchpad and layout keys, if any).

## Stage 3: Explorer UI Replacements

Needs stage 2 and the panels from phases 1 and 2.

**Scope**

- Win+A opens aeos's quick settings, Win+N its notification center, Win+S its launcher.
- Win+X opens an aeos power-user menu (a new overlay).
- Alt+Tab opens an aeos window switcher, and Win+Tab an aeos overview of windows and workspaces. Both are new overlays that use waku's live window previews ([WindowThumbnail](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/shells.md#live-window-previews-windowthumbnail)).
- Hide Windows' volume and brightness flyout, so only aeos's OSD (phase 2) shows. Windows has no setting for this, so it uses a window trick, listed with the build it was verified on.
- Windows 11 shows the full classic right-click menu by default.
- **How:** `FindWindowW` and `ShowWindow` hide the flyout; the context menu is a registry value. komorebi's [windows_api.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/windows_api.rs) shows how to build an Alt+Tab window list (read only).

**Done When**

- Each replacement can be turned on and off on its own, and off restores Windows' own UI.

**Decisions at Stage Start**

- What the power-user menu holds.
- How the switcher orders windows (most recent, or by workspace).

## Stage 4: Theme Sync and Focus Border

Needs stage 0 and the [phase 2 theme picker](phase-2.md#settings-window).

**Scope**

- Windows' dark and light mode follow the aeos theme's variant. `themes.js` gets a `light` flag per theme for this.
- Windows' accent color follows the theme's `accent`.
- Extend the manual wallpaper picker so switching themes can also update the desktop and lock screen (waku's `S.Wallpapers` can set both; see [wakuc: wallpaper](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#wallpaper)).
- Windows' transparency effects off.
- **Focus border:** a border in the theme's accent color around the focused window.
- **How:** mode and accent are registry values, then a `WM_SETTINGCHANGE` broadcast with `SendMessageTimeoutW`. The border is either `DwmSetWindowAttribute` with `DWMWA_BORDER_COLOR` on the focused window (Windows' own thin border) or overlay windows drawn with Direct2D (any width). Prior art: GlazeWM's [native_window.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/native_window.rs), and komorebi's [window.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/window.rs) and [border_manager](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/border_manager) (read only).

**Done When**

- Switching the aeos theme updates Windows' mode, accent, wallpaper and the border without a sign-out.

**Decisions at Stage Start**

- Border method and width, and whether unfocused windows get a border too.
- Whether `DWMWA_WINDOW_CORNER_PREFERENCE` and `DWMWA_CAPTION_COLOR` work on other apps' windows, as `DWMWA_BORDER_COLOR` does. If they do, square corners and themed title bars move here from stage 7.

## Stage 5: Sign-In

Needs stage 0 (and stage 4 for the themed sign-in screen).

**Scope**

- **Skip the lock screen** and go straight to sign-in. Windows' policy for this only works on Enterprise and Education; the Home and Pro method is chosen at stage start.
- **Automatic sign-in** at boot. The password is stored as an LSA secret, the way Sysinternals [Autologon](https://learn.microsoft.com/en-us/sysinternals/downloads/autologon) does, not in plain text. It needs Windows' "only allow Windows Hello sign-in" setting turned off. It is less secure, and the settings say so.
- **Themed sign-in screen:** the sign-in screen shows the theme's lock screen wallpaper.
- **How:** `LsaOpenPolicy` and `LsaStorePrivateData` store the sign-in secret; the rest are registry and policy values.

**Done When**

- Each option works across a reboot and reverts cleanly.

**Decisions at Stage Start**

- The lock-screen method for Home and Pro.

## Stage 6: Aeos Workspaces and Tiler

Late in the track. Until then aeos relies on waku's tiler and Windows' virtual desktops.

**Scope**

- The agent owns workspaces and tiling, and waku runs with `--no-tiling`.
- Each monitor has its own workspaces.
- App rules: an app opens on its assigned workspace.
- Each workspace keeps its own layout.
- The bar's workspaces widget reads the agent instead of `S.Workspaces`. Windows' virtual desktops are no longer used.
- The journal records which windows the agent has cloaked, so the next start can uncloak them if the agent was killed. A cloaked window can't be told apart from one on another virtual desktop, so nothing else would bring it back.
- Monitors being added and removed, sleep and resume, and session lock and unlock are handled (`WM_DISPLAYCHANGE`, `WM_DEVICECHANGE`, `WM_POWERBROADCAST`, `WTS_SESSION_LOCK`).

**How**

- `SetWinEventHook` reports window events. `SetWindowPos` and `DeferWindowPos` place windows.
- Windows on other workspaces are hidden by cloaking them through the undocumented `IApplicationViewCollection` COM interface, listed with the build it was verified on, or by moving them off screen.
- Prior art: GlazeWM's [window_listener.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/window_listener.rs), [com.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/com.rs) and [platform_sync.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm/src/commands/general/platform_sync.rs); komorebi's [winevent_listener.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/winevent_listener.rs), [com](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/com), [cloaked.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/cloaked.rs) and [monitor_reconciliator](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/monitor_reconciliator) (read only).

**Done When**

- Daily use works without virtual desktops: switching, moving windows, rules and layouts survive a restart of aeos.

**Decisions at Stage Start**

- Cloaking or moving off screen for hidden windows.
- Which of waku's layouts to keep, and how to carry over your existing tiler settings.

## Stage 7: Injection

The last stage.

**Scope**

- Square window corners instead of Windows 11's rounded ones.
- Title bars of other apps in the theme's colors.
- Hide title bars where an app allows it.
- Anything earlier stages couldn't do cleanly.
- **How:** aeos's own injector. The mod DLLs are Rust `cdylib`s, so no runtime is loaded into the target process, and they use a detour crate such as [retour](https://crates.io/crates/retour).

**Decisions at Stage Start**

- The detour crate: retour 0.4 is an alpha release, and 0.3.1 is the last stable one.
- How the injector loads the DLLs, and how antivirus software reacts to it.

## Stretch: Shell Mode

Not scheduled. Needs stage 6, because waku reads virtual desktops from Explorer, so they vanish when Explorer isn't running.

- aeos becomes the Windows shell for your account through the per-user `Shell` value under `HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon`, as Cairo does ([ManagedShell's EnvironmentHelper](https://github.com/cairoshell/ManagedShell/blob/master/src/ManagedShell.Common/Helpers/EnvironmentHelper.cs)). Explorer then doesn't start.
- aeos must take over what Explorer did: start the startup apps (Run keys, the StartupApproved lists and the Startup folders, see ManagedShell's [StartupRunner](https://github.com/cairoshell/ManagedShell/blob/master/src/ManagedShell.Common/SupportingClasses/StartupRunner.cs)), host the tray's service objects, and anything else Explorer hosts (check notifications first).
- The recovery hotkey starts `explorer.exe`.
- [ManagedShell](https://github.com/cairoshell/ManagedShell) (C# on WPF, Apache-2.0) is the main reference. WPF code can't be used from Rust, so its logic gets ported.

## Research Later

- A cursor theme that matches the aeos theme.
- Windows' sound scheme (for example "No sounds").
- Replacing Segoe UI as the system font.
