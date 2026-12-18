# Decisions

Choices made while planning Aeos through 1.0 (2026-12-14), with the reason for each. When a decision changes, edit it here and in every doc it affects.

## Phases

- **Phase 0: structure and docs.** Repo layout, theme wiring, a minimal bar, lint, these docs.
- **Phase 1: daily driver.** The minimum to replace the Windows taskbar day to day. Windows notification banners stay on by default ([Notifications](#notifications)).
- **Phase 2: polish.** Settings UI and the gaps phase 1 leaves. Phase 3 moved the settings window into Central Command. Reason: one movable window keeps editing possible while switching apps.
- **Phase 3: extras.** Nice-to-haves. Phase 6 replaced the wallpaper remembered per theme with a bundled wallpaper per theme. Reason: a theme switch should always look right ([Wallpaper](#wallpaper)).
- **Phase 3.5: shell polish.** Regional formats, the notification popup, and motion.
- **Phase 4: keys, mouse, and Windows panels.** Hiding Windows' volume and brightness flyout is not built. Reason: no flyout window was found on build 26300, so it waits for a way to find it.
- **Phase 5: debloat and privacy.**
- **Phase 6: theme sync, focus border, and wallpapers.** Square corners and themed title bars moved here from code injection. Hiding title bars still waits for injection. Reason: DWM attributes change corners and title bar colors on other apps' windows (checked on build 26300), but none hides a title bar.
- **Phase 7: sign-in, hotkeys, and UI cleanup.** Cold boots exercise both sign-in and shortcut handling. Automatic sign-in requires a local account with a password and an explicit prompt in Settings to prevent unattended setup.
- **Phase 8: Aeos workspaces and tiler.** Build workspaces and tiling first, then custom hotkeys and the Keys and Windows pages. Keep them in one phase so the editor can use the agent's final set of window actions. Windows are placed with `SetWindowPos` alone, without `DeferWindowPos` ([Windows Changes](#windows-changes)). The launcher additions ([Launcher](#launcher)) and the Default layout name came in during the phase, from daily use.
- **Phase 9: hardening.** Phase 9 starts with the remaining recovery checks. It covers upgrades, button styling, motion, notification research, and build-only CI. Record bugs and evidence separately from the fixes so the maintainer can review them first. Record missing hardware checks without holding up the phase. Phase 9 finished with its installed checks and [known issues](KNOWN_ISSUES.md) still open. They move to the beta week. Reason: daily use of the beta covers most of those checks, and the beta week already ends in a round of fixes.
- **1.0** is the feature-complete version. The [release schedule](DEVELOPMENT.md#releases) starts after phase 9. Both x64 and ARM64 ship. Keep the versioned beta separate so a development build never becomes a release by accident ([Releases](#releases)).
- **After 1.0** a planned-features doc tracks what comes next. Code injection, shell mode, and the research items wait until then. Reason: documented and registry-based changes survive Windows updates better, so they come first, and shell mode needs phase 8's workspaces, because waku reads virtual desktops from Explorer.

Reason: splitting by readiness means aeos becomes usable as early as possible. Phases 4 to 8 used to be stages of a separate Windows track. One numbered sequence shows the whole path to 1.0 in one place.

## Platform and Engine

- **Windows 11 only, on waku.** aeos targets waku directly (`import waku`, `waku.services`). No other operating systems, no Quickshell compatibility, and no Windows 10.
- **Pinned waku version.** `installer/WAKU_VERSION` names the release; lint and the installer use it. Reason: the QML is checked against that release's type files ([waku releases](https://github.com/JanDeDobbeleer/waku/releases)).
- **Tiler: waku's built-in tiler** until phase 8, driven by keys through `wakukeys` and a `keys.conf` in phase 1, and through the agent's keyboard hook from phase 2. Reason: it is waku's default and what waku-ports use ([tiling design](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/tiling/design.md), [wakukeys](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakukeys.md)).

## Theme and Look

- **A theme is a set of colors only.** Fonts and sizes are not part of it.
- **Colors are named by role** (`bar`, `surface`, `hover`, `selection`, `text`, `accent`...), and every theme sets every role. Reason: themes can be swapped, and a role can be overridden on its own. The list is in `Colors.qml`.
- **The color singleton is `Colors`**, not `Theme`. Reason: `Theme` is waku's own singleton, and two types with one name clash in any file that imports both.
- **Built-in themes:** Dustveil (the default), Catppuccin, Rosé Pine, Tokyo Night, Gruvbox and Dracula. Each ships its main dark variant, plus its light variant where one exists (Latte, Dawn, Day, Gruvbox Light). Dracula ships without its light variant, Alucard. Reason: the maintainer's choice. No more than five themes besides Dustveil. They live in `modules/Aeos/Theme/themes.js`, with values from each theme's official palette.
- **The installer asks for a built-in theme.** Dustveil is selected first. Settings can change it later.
- **Custom colors** (phase 2): pick a built-in theme, override single roles, and save the result as a named custom theme. Reset returns to the theme's colors. The theme data is in place from phase 0; the picker and custom colors come with the phase 2 settings window. Custom colors are edited as hex values with a swatch.
- **Sizes are waku's own defaults** (ThemeSpec and Panel), kept in `Tokens.qml`, except corner radii. Reason: themes define none, and waku's defaults are documented values rather than new ones.
- **The bar is 30 px high** instead of waku's 40. Reason: the maintainer's choice.
- **Corners follow Windows.** Aeos uses the [Windows 11 corner radii](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry): 8 px for windows, flyouts, and cards, and 4 px for buttons, fields, and list items. Progress bars and calendar days are fully round. With the Square window corners change on, every Aeos corner is square. The shell reads that change from `aeosctl status`, so corners stay rounded when the agent is unavailable. The bar stays square like the taskbar. waku's tooltips keep their own 4 px corners. Reason: the maintainer's choice, so Aeos matches the windows around it.
- **Bar background:** the theme's `bar` role, opaque, no Windows backdrop. In Dustveil it is a shade darker than the main background, so the bar stands apart from the wallpaper.
- **Text font:** Iosevka NF by default. Qt treats plain Iosevka as a separate family and may fall back to Tahoma. The settings window (phase 2) and the installer let you pick any installed font.
- **Icons:** Segoe Fluent Icons, waku's default icon font ([Microsoft docs](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font)). Reason: ships with Windows 11; nothing to install.
- **Monitors:** a setting. Default: a bar on every monitor.
- **Maximized windows:** keep waku's auto-hide with no excluded applications. Start with mainStack, an 8 px gap, and a 0.5 ratio.
- **Central Command floats by default.** waku skips its own windows. A rule matching `waku.exe` and the exact window title also covers Central Command from a separate trial process.
- **Buttons.** Give standalone actions a visible fill and outline so users can find them before hovering. Keep bar controls, navigation, and list rows flat at rest to save space. Show hover, press, selection, and keyboard focus where applicable. CPU and memory only show readings and tooltips.
- **Motion.** Use 150 ms for fades and slides. Only the changing page should move. Repeating a reveal while it runs should leave it in progress. Turning Motion off in Settings > Look finishes the reveal immediately. Use color changes on press because scaling text made rapid clicks jump. Windows minimize and restore animations are a separate agent setting.
- **The look of reference screenshots is not copied**; only the ideas behind them are used.

## Bar

- **Layout:**
  - Left: launcher button, Central Command button, workspaces, media.
  - Center: the focused window's title.
  - Right: tray, status icons, weather, clock, notification bell, power button.
- **Tray:** a down chevron opens a flyout with every tray icon, like the Windows 11 tray. Icons can't be pinned to the bar. Reason: the maintainer's choice. It keeps the bar narrow and needs no saved state.
- **Media** is capped at half the popup width (180 px), so long titles don't crowd the bar. Reason: the maintainer's choice.
- **Running apps** are off by default. When turned on: one icon per app (grouped), only windows on the current virtual desktop and this monitor, window title in a tooltip.
- **Stubs:** a planned widget that isn't built yet shows a shared "Not implemented yet" placeholder. This starts in phase 1. Reason: the bar can list everything planned from the start, and each widget is filled in later.
- **Widgets can be turned on and off** in settings (phase 2) and from the central command (phase 3). In the settings window they are arranged with buttons, not drag and drop.
- **Quick settings** (phase 2) is its own bar widget, `quick`. The volume, network and Bluetooth popups stay separate.

## Keys

- **Scheme:** i3/Sway-style defaults with Super (the Win key): Super+Enter terminal, Super+D launcher, Super+1-9 workspaces, Super+arrows to focus, with Shift to move, and Super+J/K for the next and previous window. **Super+Q closes a window** (no Shift). The full table is in [KEYS.md](KEYS.md).
- **Modifier:** Win by default. The installer asks for it (phase 1) and settings can change it (phase 2).
- **Tapping Win alone does nothing** when Win is the modifier. Ctrl+Esc still opens Start.
- **One place builds the bindings.** In phase 1 the shell wrote `keys.conf` from its settings; from phase 2 the agent's table does. The installer only stores the chosen modifier in settings. Reason: the installer and the settings window cannot disagree.
- **One owner for keys from phase 2:** the agent's keyboard hook takes over every binding and waku runs with `--no-keys`. Reason: the hook can override Windows' own Win shortcuts and do what `wakukeys` can't (remaps, Win tap, Alt+Tab, Super+drag).
- **The keyboard hook is required.** It shipped with phase 2. Reason: Windows owns many Win shortcuts that `RegisterHotKey` can't take, and one setup is simpler to keep working than two.
- **The binding table lives in the agent** (`aeos-agent-core`). The keyboard hook retired `keys.conf`, `wakukeys`, and `aeosctl check-keys` in phase 2. The agent validates the modifier, custom bindings, and action IDs. Command lines stay in the shell so the agent cannot launch them with administrator rights.
- **Custom hotkeys** (phase 8) rebind built-in actions, launch apps, and run commands. They are edited in Settings > Keys. The agent reads them from settings with strict parsing. A shell action is only an id: the agent asks the shell to run it, and the shell launches through waku. Reason: phase 8 changes most key actions anyway, and the elevated agent must never run commands or launch apps.
- A custom binding can replace a Windows shortcut such as Win+E after Settings names the Windows action and asks for confirmation. This makes the lost shortcut clear before saving. Win+L, Ctrl+Alt+Del, and recovery stay protected.
- Each action has one editable shortcut. Only defaults should follow Mod so changing it preserves recorded combinations. Recording the current default removes the override, so the shortcut follows Mod. Optional panel shortcuts stay separate because they have their own Windows toggles.
- **Settings.** Keys and Windows get categories and page-wide search in phase 8 so users can browse or find a specific control. Tiling gets its own page for layout, gap, ratio, and float, ignore, and workspace rules so editing them no longer requires JSON.
- **aeos writes its own hook** instead of using win-hotkeys. Reason: win-hotkeys doesn't cover remaps, Super+drag or the recovery hotkey, and two hooks in one process compete.
- **The hook tracks modifiers from the key events it sees**, not `GetAsyncKeyState`. It also handles keys other programs send, and skips only the keys Aeos sends. Win key-ups always reach apps, so the mask key that keeps Start closed is sent while the hook handles the Win key-up. Keys sent from inside a hook reach Windows before the key being handled. Reason: Emacs swallows Win in its own hook and sends Win combinations again with `SendInput`, so Windows never records the held Win and Emacs waits for the key-up. Any program can now trigger Aeos shortcuts by sending keys.
- **The hook is installed once** and tried again only after a failed installation. Reason: reinstalling reorders it against other programs' hooks. PowerToys, GlazeWM, and AutoHotkey also install once.
- **Recovery hotkey:** Win+Ctrl+Alt+Backspace. Reason: hard to press by accident, and Windows doesn't use it.
- **Agent recovery.** A shell reload cannot restart a crashed agent. Task Scheduler retries three times, one minute apart. The shell reports an outage and recovery once each. Settings > Keys can restart the hooks in a running agent. Neither restart overrides the recovery shortcut or crash guard during the same sign-in.
- **The default bindings are listed in [KEYS.md](KEYS.md)**, updated with every change to a binding.
- Modifier+Shift+N opens notifications, Modifier+Shift+E opens power and Modifier+Shift+R reloads the shell. Leave unavailable keys unbound.
- **Tiler bindings** (phase 4): Mod+Shift+Space float, Mod+[ and Mod+] for the next and previous layout, Mod+Minus and Mod+Equals for the main area, Mod+J and Mod+K for next and previous focus, and Mod+arrows to focus by direction. Aeos takes Win+Shift+Space, Win+Minus and Win+Plus. Reason: J and K follow the stack order in every layout, which suits the default main and stack layout, and dropping H and L leaves Win+L with Windows without a gap in the set. Win+N and Win+P stay free for the notification popup and projection.
- **Mod+J/K and Mod+Shift+J/K** follow each layout's tile order and wrap (phase 8). Before phase 8 the agent worked around waku's tiler, which sometimes skipped Terminal windows and only offered directional swaps. Reason: the agent now owns the tiles, so the order is the one it places them in.
- **Invalid custom shortcuts turn all of them off** (phase 8). The agent uses the defaults and Settings shows why. Reason: a partly applied set could leave an action on a shortcut the user moved elsewhere.
- **No scratchpad.** The maintainer ruled it out for Aeos, including after 1.0.

## Notifications

- **Notification center and toasts.** A scrollable popup opens under the bell like other bar widgets. The launcher and shortcut use the primary bar or the first available bar. Timer alerts use a separate Aeos toast and a Windows sound.
- Notification research in phase 9 found that the listener can miss a message withdrawn before the next read. Test delivery against Windows history before suppressing banners.
- **Beta 2** adds optional notification pop-ups under Aeos Panels, independent of Win+N. Include all senders that use Windows history, even those with banners already off. This lets users replace app banners with one choice. The agent records and restores per-app banner settings so history and notification sounds keep working. Aeos respects Do Not Disturb and the Windows display duration. Pop-ups appear below the bar on the primary monitor at the right. Click to open, close to dismiss, or let the message time out to keep it in the bell.

## Launcher

- Ctrl+N and Ctrl+P select results. Ctrl+G dismisses the launcher. These shortcuts stay local to the search field so other apps and normal Windows text editing keep their shortcuts.
- Run as admin and Ctrl+Shift+Enter request elevation through waku for supported apps. Keep this separate from ordinary launches so Enter, app shortcuts, and typed commands cannot request elevation by mistake.

- Phase 1: installed apps only.
- Phase 2: shell actions (power, settings, and so on) and a run command. `>` runs the rest of the line hidden through `S.Shell.command`; `>>` runs it in Windows Terminal.
- Phase 3 adds automatic arithmetic results. Enter copies the result. Command prefixes keep priority.
- Steam games are listed from the `.url` shortcuts Steam puts in the Start Menu's Steam folder, and open through their `steam://rungameid/` link. Reason: waku's app list reads only `.lnk` shortcuts and Store apps. Drop this once waku reads `.url` shortcuts.
- Start Menu apps whose name contains "uninstall" without starting with it, such as BCUninstaller, are listed from both Start Menu folders and open their shortcut. Reason: waku 0.13.4 hides every shortcut with "uninstall" anywhere in its name. They show a generic icon, because waku's icons only cover the apps it lists. Drop this once waku only hides names that start with "Uninstall".

## Settings and Data

- Name the feature and show what clicking the button will do. For example, Disable beside Web results in Search applies the Aeos change. Enable restores the recorded setting. This avoids double negatives. Keep account scope visible even when a label wraps.

- **Defaults** are a JSON file committed in the repo.
- **Your changes** are stored as overrides in `%LOCALAPPDATA%\aeos\settings.json`, outside git.
- **Reset to defaults** deletes the overrides. Reason for the split: defaults stay versioned, and reset is simple.
- **Central Command** extends the phase 2 settings window. One movable window keeps editing possible while switching apps. Settings stays a separate page with its own sections. Mod+Shift+C and the default bar button toggle the last page. Mod+Comma goes straight to Settings.
- **Central Command's icon** is set by the agent with `WM_SETICON` when the window appears. Reason: waku's `FloatingWindow` has no icon property. The taskbar may still show waku's icon.
- **Home cards** use a centered grid. Users can hide and reorder them or restore the layout without losing shortcuts.
- **Date and time formats** follow the Windows locale by default. Separate Look preferences override them. Keep local dates and 24-hour due times stable in storage so display changes preserve task order and day notes.
- **Tasks and notes** share the calendar. One plain-text note per day, no due-time reminders. The focus timer waits for an explicit start after a break or focus period.
- **Tasks, day notes and timer state** are aeos JSON files in `%LOCALAPPDATA%\aeos\`.
- **Calendar:** aeos tasks and notes only. No outside calendar feed.
- **App shortcuts and links** are edited in the settings UI and stored with the settings.

## Outside Services

- **Weather.** [Open-Meteo](https://open-meteo.com/en/docs) is the only outside service. Search on submission only. No IP lookup. Refresh every 30 minutes after selection. Default to locale units with an override. The bar popup and Home card share current conditions, including humidity and wind. Only Home shows the next five days. Both use the same request.

## Windows Changes

- **Windows changes are part of the phase sequence** (phases 4 to 8). They used to be a separate track of stages. Reason: one sequence shows the whole path to 1.0.
- **Installation includes the required shell changes.** Optional groups start unchecked. Store original and applied values in a protected per-account journal beside the agent. Leave externally modified values alone. Pause machine-wide changes if System Protection cannot provide a restore point.
- **Methods:** anything, including code injection, but injection comes after 1.0. Reason: documented and registry-based changes survive Windows updates better, so they come first.
- **Injection** (after 1.0) uses aeos's own injector, with the mod DLLs written in Rust.
- **A Rust agent** (stable Rust, Microsoft's `windows` crate) does what QML and waku can't. It arrives with the phase 1 installer, so one owner applies and reverts every Windows change from the start. Reasons for Rust: no garbage collector runs under the keyboard hook (Windows silently removes a hook that takes longer than `LowLevelHooksTimeout`, at most 1000 ms, and the program can't tell); COM works directly; injected DLLs carry no runtime into other processes; plain structs and functions fit the project's style; and the main Windows tiling window managers (GlazeWM, komorebi) are Rust, so there is prior art.
- **The agent is built and tested on Windows only**, with the MSVC toolchain, for x64 and ARM64.
- **Plain threads, no async runtime.** Reason: the keyboard hook needs its own thread with a message loop, COM objects must stay on their thread, and the pipe only sees a few requests.
- **Two programs:** `aeos-agent.exe` (the running agent, no console window) and `aeosctl.exe` (the console client QML and terminals use). Reason: a program without a console can't print to a terminal, and "revert all" must work from one.
- **Prior art is for ideas only.** GlazeWM (GPL-3.0) can be read freely. komorebi's license doesn't allow works based on it, so it is read only: never copied, translated line by line, or used as a dependency.
- **The agent runs elevated as you**, started at sign-in by a scheduled task with highest privileges. Not a SYSTEM service. Reason: services run in session 0 and can't hook your keyboard, manage your windows or change your per-user settings; elevated, the agent's hooks also work over admin windows.
- **The agent never launches your apps**; launches go through waku. Reason: anything it starts would run elevated.
- **The agent lives in `%ProgramFiles%\aeos`** and accepts only its fixed catalog of changes. Reason: an elevated program must not be replaceable or steerable by ordinary user-level code.
- **Toggles live in the aeos settings window.** No separate settings app.
- **No duplicate system panels.** Startup apps, Windows Update, power and default apps get buttons that open Windows Settings.
- **Safety nets:** revert all, a System Restore point before the first machine-wide change in a session, a crash guard that turns off the UI replacements after repeated failed starts, and a recovery hotkey.
- **Phase 4 changes are all opt-in**, in four groups: keyboard remaps, mouse and pointer, window behavior, and Aeos panels. Each change is its own installer checkbox, under its group's checkbox, and its own toggle in Settings. Phase 5 uses the same model.
- **Aeos panels:** Alt+Tab opens aeos's window switcher. With Win as the keys modifier, Win+A, Win+N, Win+X and Win+Tab open aeos's own panels; with Alt or Ctrl+Alt, Windows keeps those keys. The launcher stays on Mod+D, so Win+S stays with Windows; the classic context menu is on. Hiding Windows' volume and brightness flyout stays planned: no flyout window was found on build 26300, so it waits for a way to find it. File Explorer stays the file manager.
- **Win+X** holds Windows' admin tools, Aeos tools (reload, agent status, revert all, Settings), and Windows Settings shortcuts. Power actions stay in the power menu.
- **Alt+Tab** lists windows most recently used first, across all workspaces, as live thumbnails. Hold Alt to cycle, release to switch. **Win+Tab** shows a grid of every workspace with live thumbnails, and dragging a thumbnail to another workspace moves the window.
- **Caps Lock** becomes Escape or Ctrl; the installer picks Escape. **Super+drag** uses the keys modifier. A move floats a tiled window, and a resize keeps it tiled. **Focus follows the mouse** without raising by default. Raising and the hover delay are separate changes in the same group, set in Settings > Windows or Settings > Tiling. Apply all leaves both alone, and the delay keeps the original Windows value so it can be restored.
- **Aeos keeps floating windows above ordinary tiles** on their workspace. The agent checks the window order because Windows can reorder windows while focus stays put. Corrections preserve focus and the order of the floats.
- **Hook-only changes** such as remaps, Mod+drag, and panel keys are journal entries. That keeps their recovery and upgrade behavior consistent with other Windows changes.
- **App removal** (phase 5) is for the current user only and asks first, with Cancel as the default. Reverting registers the app again when Windows still holds it, or opens its download or Store page. Aeos never downloads or runs installers. OneDrive is one setting: stop it starting, or uninstall it. The uninstall never runs in the elevated agent, because OneDriveSetup.exe lives where any of your programs can replace it. The installer's unelevated user setup runs it, and Settings opens Installed apps.
- **Recall** is turned off with its `AllowRecallEnablement` policy, not DISM. Reason: it is documented, removes Recall's files, and avoids long servicing inside the agent.
- **Phase 5 methods:** ads use the per-user values Windows Settings writes, because Microsoft's ad and Spotlight policies only work on Enterprise and Education. Policies are written on every edition, Home included, and each is listed with the build it was verified on. Edge changes are offered only when Edge is installed.
- **Changes that affect all accounts** are recorded once, in `%ProgramFiles%\aeos\changes-machine.json`. Reason: per-account records could hold different originals for the same setting.
- **Theme sync:** Windows' dark/light mode, accent color, wallpaper and lock screen follow the aeos theme; transparency off. The lock screen uses the desktop image. Square corners and themed title bars use DWM attributes, which work on other apps' windows (checked on build 26300). Hidden title bars wait for injection.
- **The shell sends the theme** to the agent (`aeosctl theme`), because only the shell can resolve custom themes. The agent applies it to every recorded Theme Sync change and keeps each original. A setting changed in Windows is skipped, not overwritten. Reason: the same rule as every other revert, which only restores what still matches the record.
- **Focus border:** `DWMWA_BORDER_COLOR` in the theme's `accent` on the focused window and its `border` role on the others. Reason: Windows draws it, so no extra windows have to track every move. The agent sets both windows again four times in the 600 ms after a focus change. Reason: some apps, such as Electron apps, reset their own border about 20 ms after gaining or losing focus (seen on build 26300).
- Sign-in options start off. Skip the lock screen only on supported editions. The sign-in background uses the existing lock screen picture so the wallpaper still has one owner.
- Only Settings offers automatic sign-in, for the current local account. The agent displays the Windows prompt so no password crosses the pipe. Group actions and the installer cannot enable it. Uninstall removes the saved password.
- **Workspaces.** In phase 8 the agent replaces waku's tiler and Windows virtual desktops for window management. Cloaking lets each monitor switch independently among workspaces 1 to 9. Keyboard switches use the focused window's monitor, falling back to the pointer. The bar controls its own monitor.
- Sending a window leaves the current workspace active so work can continue there. Follow a newly opened app to its assigned workspace so it is ready to use. When a monitor disconnects, keep its windows together by workspace number on a remaining monitor. Reconnecting leaves them where the user is working.
- **Window recovery.** Cloaking through `IApplicationViewCollection` preserves window state and was verified on build 26300.10253. Record windows before hiding them. Check process ID, process start time, and class before showing a journaled window or reusing its assignment. Startup shows journaled windows before resuming saved workspaces. If cloaking fails, suspend switching and try to show every hidden window. Revert-all attempts window recovery before reading the Windows changes journal so a read failure cannot block it.
- **One agent thread owns every window operation**, and the layout and workspace logic lives in `aeos-agent-core`. Reason: Windows' window calls are not safe to mix across threads, and the logic can be tested without Windows.
- **Windows are placed one at a time** with `SetWindowPos` and `SWP_ASYNCWINDOWPOS`, not `DeferWindowPos`. Reason: `DeferWindowPos` moves a batch all or nothing, so one window that refuses blocks the rest, and it waits for each window's thread, so a hung app would stall the agent. waku's tiler made the same choice.
- **The agent saves workspace state** (assignments and per-workspace layouts) beside its journal, separate from settings. Reason: settings hold the user's defaults, and the state changes with every switch.
- **The elevated agent never runs shortcut actions.** For an app or command shortcut it calls `runBinding <id>` in the shell, which runs it as the user. Reason: anything the agent starts would run elevated.
- **Layouts.** Each workspace keeps its choice of main and stack, BSP, monocle, columns, or float. Float leaves windows where the user or the app puts them, for people who want the shell without tiling. Its windows stay tiles, so another layout arranges them again. When the default or any workspace uses float and Snap at screen edges is off, the Tiling page warns about it. The installer asks for the default layout, with main and stack selected first. Mod+F toggles fullscreen over the bar without changing that choice. Monocle keeps the bar visible. For retired layouts, use main and stack with a notice and preserve the saved value until edited so an upgrade never silently rewrites the user's choice.
- **Workspace at sign-in.** Start every monitor on workspace 1 at a new Windows sign-in. Keep the active workspaces when the agent restarts during that sign-in so a crash or upgrade does not move the user away from their work.
- The main and stack layout is labeled Default in the shell. Its setting value stays `mainStack`. Reason: the maintainer prefers the shorter name, and keeping the value leaves saved settings working.
- **Shell mode** (aeos instead of Explorer) comes after 1.0.
- **Research after 1.0:** cursor theme, sound scheme, system font.

## Installer

- **An Inno Setup `.exe`**, built in phase 1 ([Inno Setup](https://jrsoftware.org/isinfo.php)). Its compiler runs on Windows. It runs as admin, because it installs the elevated agent.
- **What it does:**
  - Installs the waku MSIX for `WAKU_VERSION`. The MSIX is bundled and its SHA-256 checked when the installer is built.
  - Installs Iosevka NF for the current user if missing.
  - Copies the shell to `%LOCALAPPDATA%\Programs\aeos`, which becomes the config home, and runs `wakuc startup enable --config-home` there ([wakuc: startup](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#startup)).
  - Starts the shell at sign-in with a diagnostics log at `%LOCALAPPDATA%\aeos\waku.log` ([waku: diagnostics log](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/logging.md)). waku rotates it at 5 MiB and keeps three old files. Reason: without a log, a shell that exits leaves no trace. Uninstall deletes the logs.
  - Installs the agent to `%ProgramFiles%\aeos` and registers its sign-in task.
  - Asks for the modifier and font on a new install or an explicit clean installation.
  - Records the old values before disabling Snap Layouts, Snap Assist, and window animations.
  - Starts with optional groups unchecked on a new install. Normal and silent upgrades keep existing choices without asking for them again.
  - Offers Clean installation during interactive upgrades. Reset preferences, keep tasks, notes, and timer data, and offer the current installer choices again. Read the agent and the saved sync settings because choices can change between installs. Restore only options the user unchecks. A matching Windows setting without an Aeos record has no original for Aeos to restore.
- Uninstall always requests window recovery, banner restoration, and reversal of Aeos automatic sign-in. It stops on failure or without a matching receipt because the receipt identifies what Aeos owns. Only rollback of a failed new install can proceed without a matching receipt. Setup can fail before saving one.
- Uninstall tolerates group restore failures only when every failure names the Copilot or Widgets app. Windows may no longer have the package. Clean installation reports every failed restore and continues with the other choices.
- **Development** uses the [trial flags](../README.md#first-run) to keep the Windows taskbar visible and leave waku's own keys and tiler off.

## Tests

- `tools/lint.sh` (qmlformat and qmllint) and unit tests for pure logic, run locally.
- The agent's `aeos-agent-core` crate has unit tests (`cargo test`) that check the change logic without touching the system. They run on Windows.
- GitHub Actions runs only for version tags and manual runs, not for pull requests or pushes to main. It runs the local checks and builds both installers on Windows. Keeping the builds in one job lets both reuse the same verified wallpapers. Tags build release installers ([Releases](#releases)), and manual runs build DEV installers. Reason: the maintainer runs the checks locally before pushing.

## Releases

- **Known issues** lists open problems. Record verified fixes in `docs/release-notes/unreleased.md` before removing them from the list. Keep results and pending checks in the local, Git-ignored `docs/CHECKS.md` so `DEVELOPMENT.md` stays focused on progress and the roadmap to 1.0.
- **Strict [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html).** The `[workspace.package]` version in `agent/Cargo.toml` is the Aeos version. Reason: one version for the whole project, which the shell, agent, and installer always ship together, kept where Cargo already needs it.
- **Number each beta.** The published `1.0.0-beta` counts as Beta 1. Continue with `1.0.0-beta.2`, `1.0.0-beta.3`, and so on. Each version has a permanent tag, release, notes, and installers so testers can identify the exact build they used.
- **Publish one RC.** After `1.0.0-rc`, track every report in [KNOWN_ISSUES.md](KNOWN_ISSUES.md). The maintainer fixes and tests on local branches and pushes verified fixes to main. A local build must pass every reported case before `1.0.0`. This makes bug resolution the release criterion.
- **Automatic updates come before the RC.** How they work is not decided yet. Reason: the maintainer's choice.
- **Settings show the Aeos version.** The installer writes `version.txt` to the shell folder: the full version for a release, or `DEV` with the short commit hash. A clone without the file asks git. Reason: a dev shell can talk to an installed agent of another version, so the shell carries its own.
- **Release installers show a short label.** The wizard shows "Aeos Beta 2" for `-beta.2`, "Aeos RC" for `-rc`, and the full final version. Installed apps and file properties show the full version so testers can report it.
- **Development installers stay DEV.** Only `tools/dev.sh installer --release` uses the Aeos version, and its file name includes the version. Reason: a development build never becomes a release by accident.
- **Pushing a new `v<version>` tag** builds both installers and drafts a GitHub release. Suffixes mark prereleases. The build checks the tag against `agent/Cargo.toml` and requires `docs/release-notes/<version>.md`. A retry can complete a draft's missing uploads. A beta release is titled "Aeos Beta <number>", such as "Aeos Beta 2". The RC is titled "Aeos RC", and a final release "Aeos <version>". Tag messages follow the same pattern in lowercase: "release beta 2", "release rc", and "release <version>". Reason: the maintainer's choice, matching the installer label. The maintainer publishes the draft after checking the installers and notes.
- **Icon:** a white letter A on a black rounded square, in `icons/aeos.svg`. `tools/icon.py` renders it to `icons/aeos.ico`. The installer, the Installed apps entry, `aeos-agent.exe`, and `aeosctl.exe` use it. The agent embeds it with the [embed-resource](https://crates.io/crates/embed-resource) crate (MIT). Reason: the maintainer chose a plain monochrome mark that works on light and dark backgrounds.

## Wallpaper

Phase 3 added a manual Apply. The agent records the original for recovery. Phase 6 added automatic sync and the lock screen.

- **Bundled wallpapers** (phase 6): one image per theme, so a dark and a light image per family, except Dustveil and Dracula, which have no light theme. They come from sources published for download. Only their URLs are kept; no license notices. The build script downloads them from pinned commits and checks each SHA-256, like the waku MSIX. They install to `%LOCALAPPDATA%\Programs\aeos\wallpapers\<family>\`. Reason: offline installs, and a broken source can't break an install.
- **Dustveil's wallpaper** is Aeos's own and lives in the repo at `wallpapers/dustveil/`.
- **Wallpaper follows the theme only when wallpaper sync is on.** A theme change replaces any manual choice on every Windows virtual desktop. The lock screen follows only if its own sync option is on. Using the bundled image on each switch keeps the background consistent with the selected theme. Revert all in the shell turns both sync options off, so a restored wallpaper stays.
- **Wallpaper sync starts only while every virtual desktop shows the same image**, so one recorded original covers them all. Revert-all with the shell stopped restores the current desktop only, because setting every desktop goes through waku.
- **Lock-screen revert** restores a plain picture, or writes Spotlight's value back. If Spotlight doesn't return, Settings opens Settings > Lock screen. Reason: no single file brings Spotlight or a slideshow back.
