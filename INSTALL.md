# Install

- [Disclaimer](#disclaimer): what Aeos changes in Windows, and the risks to know upfront
- [Installing](#installing): step-by-step setup instructions
- [Upgrades](#upgrades): installing new versions, automatic updates, and `aeosctl update`
- [Undoing Changes](#undoing-changes): emergency recovery and uninstalling

If you want to run Aeos from a local Git clone or build the installers yourself, see [Development](docs/DEVELOPMENT.md).

## Disclaimer

> [!CAUTION]
> Aeos modifies how Windows behaves. It replaces parts of the desktop interface, runs a background helper with administrator rights, and can optionally change system settings, remove built-in apps, and create System Restore points. Deeper changes like code injection and replacing Explorer as your shell are planned for after 1.0. Please read this section before installing, and use Aeos at your own risk.

This guide reflects the latest code, so some details may differ slightly from your installed version. Check the [changelog](CHANGELOG.md) to see what shipped in each release.

### Default Changes

Here is what happens during a standard installation:

- **Taskbar and bar:** The Windows taskbar is hidden and replaced with the Aeos bar, which reserves its own strip at the edge of your screen. This is handled by waku (the engine Aeos runs on), which brings the Windows taskbar back whenever it exits.
- **Window tiling and workspaces:** The Aeos agent tiles your windows and gives each monitor nine workspaces. Windows on inactive workspaces are hidden using the same undocumented Windows interface that Explorer uses for virtual desktops, while leaving Windows' own virtual desktops untouched. The agent records every window before hiding it so it can restore them later.
- **Floating windows on tiled workspaces:** When a floating window shares a workspace with visible tiled windows, the agent temporarily pins it as Always on Top so it doesn't disappear behind your tiles when focus changes (which means it can sit over other apps and dialogs). Fullscreen apps always take priority on their monitor. Switching to the Float layout or minimizing the last tiled window removes Aeos's pins on that workspace, and recovery only unpins windows that Aeos pinned itself.
- **Bundled components and auto-recovery:** Setup installs waku and the Iosevka NF font, and configures Aeos to launch at sign-in. If the shell or helper crashes, freezes, or fails to start, Aeos restarts it automatically. If it has to restart twice without staying healthy for at least 60 seconds in between, Aeos steps aside, returns you to Windows, and shows a window explaining what went wrong—it stays off until you start it again or sign back in. If Windows Explorer stops, Aeos restarts it (the bar may blink out briefly). Upgrades also update waku if Aeos installed it, and create a temporary elevated scheduled task that can [roll back the upgrade](#upgrades) at sign-in if something goes wrong. Aeos keeps local [logs](#logs) on your PC, which you can turn off anytime.
- **Background tasks and privileges:** The Aeos helper is installed in `%ProgramFiles%\aeos` and starts at every sign-in via a scheduled task with administrator rights (no UAC prompt) so it can apply and undo Windows changes. A second task, **Aeos shell**, runs `aeos-shell.exe` without administrator rights to launch and monitor the shell. A third task, **Aeos desktop**, restarts Explorer during recovery if `aeos-shell.exe` can't.
- **Keyboard shortcuts:** The agent monitors global keyboard input to power Aeos's shortcuts (see [docs/KEYS.md](docs/KEYS.md)). If you choose `Win` as your modifier key, tapping the Windows key on its own won't open the Start menu anymore—use `Ctrl+Esc` instead.
- **Notifications:** Windows continues showing standard app banners by default, while the Aeos bell reads from Windows' notification history.
- **Per-user vs. system-wide tweaks:** Everything enabled by default only affects your user account. Some optional tweaks apply to every account on the PC. Any tweaks you pick during setup are applied right away; after that, Windows asks for administrator approval whenever you turn on a new one (turning a tweak off never prompts). Before making its first system-wide change, the agent creates a System Restore point. If System Protection is turned off for your Windows drive, setup and Settings ask before enabling it—if you decline, Aeos skips those tweaks (silent installs never turn System Protection on). Aeos will never turn System Protection back off later, since doing so wipes existing restore points.

### Wallpaper and Weather

In **Settings > Wallpaper**, clicking **Apply** sets that image across all of your virtual desktops. If wallpaper sync is enabled, switching themes also applies the new theme's wallpaper—even if the color palettes match. Either action overrides whatever wallpaper you had set in Windows, though any custom picture you pick afterward stays put until you change themes again.

Before making its very first wallpaper change, Aeos saves your current desktop's picture or solid color. Clicking **Restore original** applies that saved wallpaper to every desktop (so if you originally had different pictures on different virtual desktops, you'll need to re-set the others manually). If you originally used a slideshow or per-monitor wallpapers, or if the original image file is no longer there, Aeos falls back to the default Windows 11 wallpaper. Uninstalling does the same unless you choose to keep your Windows changes—so keep your original wallpaper file on disk if you want to be able to restore it.

**Sync lock screen with wallpaper** only works if your lock screen is set to Windows Spotlight or a local image that Aeos can restore; otherwise, Aeos updates only your desktop wallpaper and leaves the lock screen untouched. Again, keep the original file available—if it's deleted, restoring falls back to the default Windows 11 image. Because Windows applies lock screen changes separately, you can click **Lock screen settings** after syncing to verify how it looks in Windows Settings.

Weather is disabled until you pick a location. Searching for a city or postal code sends that query to Open-Meteo, and once selected, Aeos fetches forecasts for those coordinates every 30 minutes (or sooner after a failed request). Clearing your location stops those requests immediately.

### Updates

Automatic updates are off by default unless you enable them during setup or in **Settings > Updates**. Aeos only contacts GitHub on the schedule you pick, or when you manually check for updates, download a build, or view release notes. GitHub sees your IP address just as it would in a browser, and Aeos sends nothing else about you or your PC. Downloaded installers and update records are stored in `%LOCALAPPDATA%\aeos\update` until you install the update or uninstall Aeos.

Before launching an update, Aeos verifies that the release is signed with its own key and that the installer checksum matches. You'll still see an "unknown publisher" warning in the Windows administrator prompt because the installers aren't signed with a paid Windows code-signing certificate.

### Logs

Both the shell and the agent write logs to `%LOCALAPPDATA%\aeos\logs`, capped at 20 MiB each (including rotated copies). Aeos never uploads or shares these logs automatically.

| Level | What gets logged |
| --- | --- |
| Disabled | Stops writing new entries. Existing log files stay on disk until you delete them. |
| Basic *(default)* | Startup, pause, and failure events for Aeos, shortcuts, and workspaces; your Windows version, monitor layout, and which Windows settings Aeos changed; plus the names of apps that have system tray icons. |
| Detailed | Everything in Basic, plus every request sent to the agent, which Aeos shortcuts you press, when windows open, close, or move between workspaces (with program names and window classes), how long it takes to switch workspaces, hide or show windows, and change focus, and details on any invalid window rules or custom shortcuts. |

Neither level logs window titles, general typing, passwords, or notification contents. Both levels can include file paths, which contain your Windows username.

You can change the log level in **Settings > Logs**. The agent picks up the change right away, while the shell's log setting takes effect the next time you sign in (since waku only reads it at startup). If Aeos can't update the startup task, click **Retry** to apply your choice.

If you're filing a bug report, click **Save logs** in **Settings > Logs** or run `& "$env:ProgramFiles\aeos\aeosctl.exe" logs` in PowerShell. This saves a zip archive in your Downloads folder containing `agent.log`, `shell.log`, `waku.log` (with up to three older copies of each), a status report, build and update metadata, and any available setup logs (which list the options you chose during setup). Give the files a quick look before sharing them publicly.

### Optional Tweaks

All optional Windows tweaks start unchecked on a fresh install, and [upgrades](#upgrades) preserve whatever you previously chose. The first ten groups are available in both the installer and **Settings > Windows**; automatic sign-in is configured separately inside Settings. Any option marked "all accounts" affects everyone who uses the PC.

In **Settings > Windows**, **Apply all** tells you if any settings were skipped and why, and reports any failures separately. **Revert all** attempts to undo every recorded change and lists anything it couldn't restore.

| Area | What Aeos can change |
| --- | --- |
| Keyboard remaps | Makes `Caps Lock` act as `Escape` or `Ctrl`, or maps the `Copilot` key to open the launcher. |
| Mouse and pointer | Turns on focus-follows-mouse (with optional delay and auto-raise; paused automatically while Aeos moves windows under a stationary cursor until you move the mouse again). Can also disable mouse acceleration and the Sticky Keys / Filter Keys shortcut prompts. |
| Window behavior | Lets you move and resize windows by holding `Mod` and dragging (which requires the agent to watch mouse input; dragging a tiled window floats it). Also turns off Aero Shake, edge snapping, Snap Layouts flyout, the Snap bar, Snap Assist, and window minimize/restore animations, and limits Windows' `Alt+Tab` to open windows. |
| Aeos panels | Replaces Windows notification banners with Aeos pop-ups; uses Aeos for `Alt+Tab` and (when `Win` is your modifier) `Win+A`, `Win+N`, `Win+X`, and `Win+Tab`; restores the classic full right-click menu. *(Planned: hiding Windows' volume and brightness flyout.)* |
| AI | Removes the Copilot app for your account; disables Recall and deletes its files and snapshots (all accounts); turns off Click to Do and AI features in Paint, Notepad, and Edge. App removals always ask first—a removed app can only be restored if Windows still has a copy or via the Microsoft Store. |
| Ads and suggestions | Turns off Start menu recommendations, suggestions in Settings, setup reminders, Windows tips, and lock screen tips. |
| Web and cloud | Disables web results in Search, Widgets and its news feed, and Edge prompts/background processes; removes Widgets for your account; stops OneDrive from auto-starting or uninstalls it. Note that uninstalling OneDrive can disrupt sync and online-only files, and Aeos cannot reinstall it for you. |
| Privacy | Sets Windows diagnostic data to its lowest allowed level and disables tailored experiences, the advertising ID, feedback prompts, and activity history. |
| Theme sync | Matches Windows dark/light mode, accent color, focus borders, and title bars to your Aeos theme (disabling automatic accent color while active, and restoring it later if it was on; apps that draw custom title bars keep their own colors). Can also square window corners (including Aeos's own), disable transparency, and sync wallpaper across desktops and optionally the lock screen. Clicking **Restore original** turns off sync. Aeos generally leaves later manual Windows changes alone, can't compare lock screen images before restoring, and if the agent stops, already-open windows keep their frame styling until closed. |
| Sign-in | Skips the lock screen on Pro, Education, and Enterprise editions (all accounts). You can also set up automatic sign-in for your current local account in **Settings > Windows**. |
| Code injection *(after 1.0)* | Injects code into Explorer and other programs to hide title bars and adjust similar UI details. |
| Shell replacement *(after 1.0)* | Runs Aeos instead of Explorer as your Windows desktop shell. |

> [!NOTE]
> Some system tweaks aren't supported on Windows 11 Home.

#### How Aeos Notification Pop-ups Work

To show notifications below the Aeos bar, turn on **Aeos notification pop-ups** under **Settings > Windows > Aeos Panels** and make sure Windows notifications and notification history stay enabled. Aeos turns off standard Windows banners for registered apps and displays pop-ups even for apps whose banners were previously muted (though a brand-new app's very first notification may still appear as a Windows banner). Click a pop-up to open it, close it to dismiss it, or let it time out to keep it in the notification bell.

Behind the scenes, the shell keeps one `aeosctl.exe` watcher running to detect agent disconnects, and when pop-ups are on, the agent uses that connection after each notification to confirm the shell can still display them.

Whenever you turn pop-ups off, uninstall, trigger recovery, or revoke notification access, the agent restores your previous Windows banner settings. If the shell crashes or closes, it restores them right away; if the shell freezes, the agent catches it on the next notification and restores banners about 16 seconds later (in the meantime, messages still land in Windows notification history). If the agent itself stops, use the [recovery steps](#undoing-changes) below.

### Risks

> [!WARNING]
> - **Windows updates can break things:** Some features depend on undocumented Windows internals, so a Windows update could change or break how they work.
> - **Windows can stay hidden after a crash:** If the agent stops unexpectedly or can't identify a window during recovery, that window might remain hidden. Aeos keeps unresolved records so you can [retry recovery](#undoing-changes).
> - **Removed apps aren't always easy to restore:** You can usually reinstall removed apps from the Microsoft Store or `winget`, but they may not come back with your previous settings or data.
> - **Administrator privileges:** Although the helper only accepts a fixed set of commands, it runs with full control over your PC—other programs running under your account could ask it to change your own account's settings without a UAC prompt.
> - **Automatic sign-in security:** Enabling automatic sign-in lets anyone who turns on your PC access your account. Windows stores the password as an LSA secret, which administrators can recover. Aeos does not modify Windows Hello.
> - **Code injection (planned):** Injecting code can crash apps and may trigger antivirus or anti-cheat software. Avoid using it on any PC where a warning or ban would be an issue.
> - **Shell replacement (planned):** Replacing Explorer turns off Explorer's desktop features. If Aeos fails to start, you'll need the recovery shortcut or Task Manager to bring Explorer back.

### Before Installing

> [!TIP]
> - Test Aeos in a virtual machine first if you're unsure how it fits your workflow.
> - Back up your important files—System Restore points don't protect personal data.
> - Turn on System Protection for your Windows drive if you'd like to create your own restore point beforehand (fresh Windows installs often have it disabled).
> - Only enable the optional tweaks you actually want and understand; everything starts off by default.

## Installing

1. Download the installer for your PC from the [releases page](https://github.com/aileks/aeos/releases). Most PCs use `x64`. For a fresh install, pick a file that does **not** have `update` in its name.
2. Sign in to the administrator account you plan to use Aeos with. If `waku` or `wakukeys` is already running, close it first.
3. Run the installer. Windows will show an "unknown publisher" warning because the installers aren't signed with a Windows code-signing certificate.

Setup walks through each step on screen and launches the shell as soon as it finishes. After a fresh or clean install, the final screen offers to restart your PC so every change takes full effect. Click **View log** on that page if you want to inspect the full log (it's saved in your temp folder as `Setup Log <date> #<number>.txt`).

Setup will stop early if it detects existing waku startup tasks or another program's scheduled task using a name Aeos needs. If you already have a different version of waku installed, setup stops and gives you a link to download the matching version.

If an optional Windows tweak fails, setup still finishes and shows you what failed and why so you can retry it later in **Settings > Windows**. If the installation itself fails, setup rolls back its changes cleanly so you can try again.

### Settings From an Earlier Installation

If `%LOCALAPPDATA%\aeos\settings.json` is still around from a previous install, setup gives you two options:

- **Import my settings:** Keeps your previous preferences, skips the rest of the setup choices, and reapplies the Windows tweaks you kept when you uninstalled. Importing will never re-remove apps or modify settings for all accounts.
- **Start with new settings:** Discards your old preferences and lets you pick everything fresh.

## Upgrades

Run the new installer from the same Windows account that originally installed Aeos. Leave both the agent and the shell running so setup can read your current settings and restore your wallpaper cleanly—it will restart both during the upgrade.

If you're in the middle of editing a day note in Calendar, click **Save** before upgrading (Calendar also auto-saves two seconds after you stop typing). Switching dates keeps drafts, but restarting the shell discards unsaved edits.

Each release includes two installers for x64 and two for ARM64. The smaller `update` installers (around 4 MB) only work on PCs that already have Aeos installed—they skip waku, Iosevka NF, and the wallpapers. If your installed versions of those assets don't match what the new release needs, setup stops before changing anything and asks you to grab the full installer instead.

### How Safe Rollback Works

Before touching your current installation, setup backs it up to `%ProgramFiles%\aeos\upgrade` and creates a temporary scheduled task called **Aeos recovery** (this needs at least 500 MB of free disk space). Setup then installs the new version and verifies that it starts cleanly—which also turns Aeos back on if you had previously returned to Windows. If a startup check fails, setup retries for about 15 seconds. Once everything succeeds and your Windows tweaks are applied, setup cleans up both the backup and the temporary task.

If setup is interrupted or your PC restarts mid-upgrade, recovery automatically runs the next time you sign in or re-run the installer, whichever happens first:

- **Before startup checks pass:** Recovery restores your previous version of Aeos, its waku version, your settings, and your startup tasks. Your workspaces, tasks, day notes, timer data, and record of Windows changes all stay intact.
- **After startup checks pass:** Recovery keeps the new version and finishes any pending Windows tweaks. It asks again before removing any remaining apps or features—choose **No** to skip those removals permanently.

If recovery itself fails, setup keeps the backup and tries again at your next sign-in. Check `%ProgramFiles%\aeos\setup.log` to see what went wrong, and press `Win+Ctrl+Alt+Backspace` if any windows are missing.

### Custom Files and Upgrade Modes

Upgrades leave any custom files you added under `%LOCALAPPDATA%\Programs\aeos` alone. If you edited a bundled file or added something that conflicts with the new release, check `%LOCALAPPDATA%\aeos\shell-backup` for your saved copy before making more edits (subsequent backups are numbered, like `shell.qml.2`).

When upgrading, you can choose between two modes:

- **Keep my settings *(default)*:** Skips the modifier, layout, font, theme, and Windows tweak screens. If you haven't chosen an update preference yet, setup asks. Silent upgrades always use this mode and leave automatic updates off until you turn them on.
- **Clean installation:** Resets all Aeos preferences—including your theme, custom shortcuts, and tiling rules—while keeping your tasks, day notes, and timer data. You get to pick your modifier, layout, font, theme, update behavior, and Windows tweaks again.

Clean installation pre-checks your current options by reading wallpaper and lock screen sync from your preferences and checking which recorded Windows tweaks are still active. If setup can't read your current choices, start the agent and try again, or switch to **Keep my settings**.

Unchecking an option restores its original value wherever possible. Any newly selected app removals ask for confirmation first. Keep in mind that restoring a removed app may require the Microsoft Store, and Aeos can't reinstall OneDrive. Settings configured outside the installer (like automatic sign-in) aren't touched. Setup only applies Windows tweaks after the new version passes its startup checks, so a failed upgrade never leaves half-applied tweaks behind. If any individual tweak fails, setup tells you what failed and why.

*Note for older versions:* Releases through `1.0.0-rc` turned off the Snap Layouts flyout, the Snap bar, Snap Assist, and window animations by default. Upgrades leave them off, and you can re-enable them anytime in **Settings > Windows > Window Behavior**. Upgrading from the very first release also cleans up the obsolete `keys.unavailable` setting, undoes its Explorer shortcut changes, and removes `keys.conf` along with the old `wakukeys` task.

### Automatic Updates

You can choose how Aeos handles updates during installation or in **Settings > Updates**:

| Choice | What Aeos does |
| --- | --- |
| Disabled | Doesn't check on its own, though you can still check, download, and install manually. |
| Download only | Checks for and downloads updates in the background, then notifies you so you can start setup whenever you're ready. |
| Automatic install | Checks for and downloads updates, then prompts you before launching setup (Windows still asks for administrator approval). |

A few details about how channels and prompts work:

- **Channels:** **Stable** offers final releases; **Beta** adds betas and release candidates; **Nightly** adds daily builds from `main` between releases and always checks daily. Aeos always picks the newest build available on your chosen channel, and installing a Nightly build switches you to the Nightly channel.
- **Moving from Beta/RC to Stable:** Release candidates and earlier betas only receive final releases once you're on Stable. Click **Switch to Stable** when prompted, or pick **Stable** in **Settings > Updates** (click **Check now** first if it isn't listed yet).
- **No downgrades:** After switching channels, Aeos waits until the new channel has a build newer than the one you're running—it will never offer to downgrade.
- **Release notes and skipping:** Click **What's new** in **Settings > Updates** to view changes in an available update (or in your current version if you're up to date). You can postpone an update or skip a specific version; skipped versions remain available in Settings if you change your mind.
- **Safety and timing:** If a downloaded build changes while the install prompt is open, Aeos asks you to confirm before starting setup. Update pop-ups stay out of the way while Do Not Disturb or a fullscreen app is active. If an upgrade recovery is still pending, Aeos holds off on installing new updates and explains how to finish setup first. If an upgrade rolls back to your previous version, Aeos lets you know, skips that build automatically, and shows the reason in **Settings > Updates** with an option to retry.
- **Development builds:** Local development builds and trials never auto-update.

### Updating With aeosctl

You can also manage updates from PowerShell—these commands work even when the shell and agent aren't running:

| Command | What it does |
| --- | --- |
| `aeosctl update check` | Checks for a newer version without downloading anything. |
| `aeosctl update download` | Downloads and verifies the latest update, picking the smaller update installer if compatible or the full installer otherwise. |
| `aeosctl update install` | Asks for confirmation, then launches setup with administrator rights, restarting Aeos while keeping your settings. |

Because `aeosctl` isn't on your `PATH`, call it with its full path in PowerShell—for example, `& "$env:ProgramFiles\aeos\aeosctl.exe" update check`. Pass `--json` for machine-readable output in scripts. Scripted installs also require `--confirm`, and Windows will still show the administrator UAC prompt.

These commands follow the channel selected in **Settings > Updates** and share its download cache, but they work regardless of your automatic update mode and ignore skipped versions. If a previous upgrade rolled back, the next `update check` tells you why. If you installed waku manually and an update requires a different waku version, install that version first.

## Undoing Changes

If anything goes wrong—or you just want to step back to standard Windows—you have several options:

- **Automatic recovery:** If Explorer or part of Aeos crashes or freezes, Aeos tries to recover automatically. A notification in the upper-right corner of your primary monitor tells you what stopped, what Aeos is doing, and when your desktop is ready (it appears even during Do Not Disturb or when Aeos notification pop-ups are off). If anything still can't be restored, a dialog gives you buttons to **Retry**, **Return to Windows**, or **View Logs**. If the shell fails to start at sign-in after two restarts, Aeos automatically returns you to Windows for that session.
- **Workspace recovery and status checks:** After a workspace glitch, Aeos tries to unhide windows and resume switching on its own. You can check the agent and shell anytime with `& "$env:ProgramFiles\aeos\aeosctl.exe" status` in PowerShell (or run `aeosctl config` to inspect Windows settings).
- **Emergency shortcut (`Win+Ctrl+Alt+Backspace`):** Press this anytime to return to Windows immediately without signing out. It closes the Aeos shell, turns off shortcuts, tiling, workspaces, and pop-ups, starts Explorer if needed, reveals hidden windows, and restores your taskbar and auto-hide setting while keeping your apps open. Notifications show the progress, followed by a window offering **Restart Aeos**, **Stay in Windows**, or **View Logs** (closing the window leaves you in Windows). If anything didn't come back, the window lists it with a **Retry** button—or you can press the shortcut again.
- **If the shortcut doesn't respond:** Press `Ctrl+Shift+Esc` to open Task Manager, click **Run new task**, and run `"%ProgramFiles%\aeos\aeos-shell.exe" recover`. This works even if both the agent and shell have crashed.
- **Starting Aeos again:** Click **Restart Aeos** in the recovery window, or run `& "$env:ProgramFiles\aeos\aeos-shell.exe" start` in PowerShell—no sign-out needed.
- **If `aeos-shell.exe` is missing or damaged:** Launch `explorer.exe` from Task Manager, then run `& "$env:ProgramFiles\aeos\aeosctl.exe" windows restore` in PowerShell. If your taskbar stays stuck on auto-hide, turn it off in **Windows Settings > Personalization > Taskbar**.
- **Unhiding windows without changing other settings:** Run `& "$env:ProgramFiles\aeos\aeosctl.exe" windows restore` in PowerShell. This gathers all windows onto your visible workspaces and pauses workspace switching until the agent restarts.
- **Reverting all recorded Windows tweaks:** Run `& "$env:ProgramFiles\aeos\aeosctl.exe" revert-all`. If the agent isn't running, open PowerShell as administrator under the installing account and add `--offline`. *(Note: Safe Mode recovery has not been tested.)*
- **Using System Restore:** Run `rstrui.exe` to roll back to a restore point. Keep in mind this reverts system settings, the registry, and installed programs—including changes made by other apps since that point.

### Uninstalling

The standard uninstaller lists every Windows tweak Aeos made and asks whether you want to keep them, then asks whether to keep your Aeos preferences. Regardless of your choices, it always restores hidden windows, brings back Windows notification banners, and disables Aeos's automatic sign-in (deleting the saved password). It runs through every cleanup step even if one fails—if anything does fail, Aeos stays installed and shows you what went wrong so you can retry. If an earlier return to Windows was interrupted, uninstall finishes that first.

- **Silent uninstall (`/SILENT` or `/VERYSILENT`):** Runs with no prompts, reverts all Windows tweaks, and keeps your Aeos settings. If any step fails, Aeos stays installed—pass `/LOG` to write the details to a log file.
- **Pending upgrade recovery:** If an interrupted upgrade still needs to roll back, uninstall restores the previous version first and asks you to run uninstall again. If startup checks already passed, uninstall discards any unfinished upgrade choices and asks about changes that were already applied. You can also retry an interrupted uninstall even if it already removed waku.
- **Missing installation receipt and leftover data:** Uninstall stops if it can't verify `%LOCALAPPDATA%\aeos\installation.json`—restore that file from a backup of the same installation and try again. Your tasks, day notes, and timer data remain in `%LOCALAPPDATA%\aeos` even if you delete your preferences. If you choose to keep your wallpaper, uninstall keeps its image file. Deleting your preferences also removes temporary settings files and preference backups, and uninstall always removes Aeos logs.

> [!IMPORTANT]
> Undoing changes is best-effort. If Windows, another app, or you modified the same setting after Aeos did, Aeos may not be able to restore the exact original value. Undoing an app removal reinstalls the app when possible, but it cannot recover the app's earlier settings or data.
