# Phase 6: Theme Sync, Focus Border, and Wallpapers

Status: finished. Some changes still need testing on Windows.

## Goal

Make Windows follow the Aeos theme, and ship wallpapers for each built-in theme. The Windows changes are optional and start unchecked on a new install.

## Scope

One group, Theme Sync. Each change is its own checkbox in the installer, under the group's checkbox, and its own control in Settings > Windows. Every change affects only your account.

| Change | What it does |
| --- | --- |
| Windows mode | Windows' dark or light mode follows the theme. `themes.js` gets a `light` flag per theme. Custom themes use their base theme's flag. |
| Accent color | Windows' accent color follows the theme's `accent`. |
| Transparency | Windows' transparency effects are off. |
| Focus border | The focused window's border uses the theme's `accent`. Other windows use the `border` role. |
| Square corners | Windows' rounded corners are square. |
| Themed title bars | Title bars use the theme's `bar` role, with `text` for the title. Apps that draw their own title bars keep them. |
| Wallpaper sync | A theme switch sets the theme's wallpaper on every virtual desktop. |
| Lock screen sync | The lock screen uses the same image. Windows shows it on the sign-in screen too. |

The bundled wallpapers come with every install. Settings > Wallpaper lists them beside the user's own images.

### Wallpapers

The build script downloads each image from a pinned commit, checks its SHA-256, and keeps it in `installer/build/wallpapers/`, the same way it handles the waku MSIX. The installer copies them to `%LOCALAPPDATA%\Programs\aeos\wallpapers\<family>\<theme>.png`. Dustveil's image lives in the repo at `wallpapers/dustveil/dunes.png`, because it is Aeos's own.

Each image is listed by its URL at a pinned commit, with the SHA-256 the build script checks.

| Theme | Image | SHA-256 |
| --- | --- | --- |
| Dustveil | `wallpapers/dustveil/dunes.png` in this repo | not needed |
| Catppuccin Mocha | [catppuccin_triangle.png](https://github.com/zhichaoh/catppuccin-wallpapers/blob/1023077979591cdeca76aae94e0359da1707a60e/minimalistic/catppuccin_triangle.png) | `d90fb89f6aa1c744ec8979ae6012a4017ace1c0502be2905f537a1a967fbdadd` |
| Catppuccin Latte | [mandelbrot_gap_lavender.png](https://github.com/zhichaoh/catppuccin-wallpapers/blob/1023077979591cdeca76aae94e0359da1707a60e/mandelbrot/mandelbrot_gap_lavender.png) | `b8941c5fd2404ee6d424600b75a4f2d011344d9a4f8ba53811df3b8ff0386531` |
| Gruvbox Dark | [gruv-abstract-maze.png](https://github.com/AngelJumbo/gruvbox-wallpapers/blob/a403bfce623a28ee3c2ead4e33f2f747a6bdaedc/wallpapers/minimalistic/gruv-abstract-maze.png) | `551667be7e34e449c0bf5cdae1ea05febcaf1a7f5b3250b8bf1f7aeb6a8d48ee` |
| Gruvbox Light | [clouds.png](https://github.com/AngelJumbo/gruvbox-wallpapers/blob/a403bfce623a28ee3c2ead4e33f2f747a6bdaedc/wallpapers/minimalistic/light/clouds.png) | `a75cca9ce5693738838aa0d152abfa481e6bdd7742d194990cf72880859f255d` |
| Dracula | [base.png](https://github.com/dracula/wallpaper/blob/f2b8cc4223bcc2dfd5f165ab80f701bbb84e3303/first-collection/base.png) | `257066e9d33d917a636aebea95ac77a4f162e142822d311830f2a094e2497a1b` |
| Rosé Pine | [block-wave-moon.png](https://github.com/rose-pine/wallpapers/blob/5231136a4c03c027bad61f9a9d775f23feb1e5d9/illustration/block-wave-moon.png) | `55e9cd3f6689e79854f007ea678287cd3922abef46bde1ea2faf6f8129913e51` |
| Rosé Pine Dawn | [block-wave-dawn.png](https://github.com/rose-pine/wallpapers/blob/5231136a4c03c027bad61f9a9d775f23feb1e5d9/illustration/block-wave-dawn.png) | `1bbe32f45349c64700cb60e28925d977d8db31b891bbd163f9c8bbbf453bcf62` |
| Tokyo Night | [lockscreen_00_3840x2160.png](https://github.com/tokyo-night/wallpapers/blob/9a72582d7505da9a28b2fd77c155fbf140f6c8f0/night/abstract/lockscreen_00_3840x2160.png) | `b3112974e0822baca43f0d01af37ec9c574b08b9bee4b1744b5f0750b346377a` |
| Tokyo Night Day | [lockscreen_00_3840x2160.png](https://github.com/tokyo-night/wallpapers/blob/9a72582d7505da9a28b2fd77c155fbf140f6c8f0/light/abstract/lockscreen_00_3840x2160.png) | `991e781fbc8e26b0aa4660756d73ebb8bd194233e339e4769986498c120f7303` |

## APIs Used

- **Mode:** `AppsUseLightTheme` and `SystemUsesLightTheme` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`. **Transparency:** `EnableTransparency` = 0 under the same key.
- **Accent:** `AccentPalette`, `AccentColorMenu` and `StartColorMenu` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent`, and `AccentColor`, `ColorizationColor` and `ColorizationAfterglow` under `HKCU\Software\Microsoft\Windows\DWM`. Microsoft's [MS-RDPERP](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-rdperp/bc6975ee-c630-4414-ba10-04eecbb6fccc) spec describes `AccentPalette` and `AccentColorMenu`. The palette holds eight colors: three lighter shades, the accent, three darker shades, and one more that Aeos leaves as Windows had it. Aeos computes the shades itself.
- After a mode, accent, or transparency change, the agent broadcasts `WM_SETTINGCHANGE` with "ImmersiveColorSet" through `SendMessageTimeoutW`.
- **Window frames:** `DwmSetWindowAttribute` with `DWMWA_BORDER_COLOR`, `DWMWA_WINDOW_CORNER_PREFERENCE` (`DWMWCP_DONOTROUND`), `DWMWA_CAPTION_COLOR`, and `DWMWA_TEXT_COLOR`, on each top-level window ([DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute), Windows 11 build 22000 and later). `DWMWA_COLOR_DEFAULT` and `DWMWCP_DEFAULT` restore Windows' own frame. Windows draws the border at its own width.
- **Wallpaper:** waku's `S.Wallpapers.setWallpaperAllDesktops` sets every virtual desktop ([waku wallpapers](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/src/features/wallpapers/design.md)). With `setLockScreen` on, waku also sets the lock screen through `LockScreen.SetImageFileAsync`, after Windows confirms the wallpaper. The agent's [manual wallpaper](os-changes.md#manual-wallpaper) commands still record the original.
- **Lock screen original:** `LockScreen.OriginalImageFile` ([Windows.System.UserProfile](https://learn.microsoft.com/en-us/uwp/api/windows.system.userprofile.lockscreen)) and Spotlight's `RotatingLockScreenEnabled` under `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager`.
- **Per-desktop wallpapers:** a virtual desktop with its own image has a `Wallpaper` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops\Desktops\{id}`.
- Prior art for the frame: GlazeWM's [native_window.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/native_window.rs), and komorebi's [window.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/window.rs) and [border_manager](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/border_manager) (read only).

### Undocumented

Checked on Windows 11 Education build 26300.

| What | What happens if it fails |
| --- | --- |
| Mode, transparency, and the accent values | Windows keeps its own look until the next sign-in or keeps it entirely. Status shows the change as not applied. |
| The "ImmersiveColorSet" broadcast making open apps redraw | Apps pick up the change when they restart. |
| `RotatingLockScreenEnabled` bringing Spotlight back | Settings opens Settings > Lock screen. |
| `VirtualDesktops\Desktops\{id}\Wallpaper` | Aeos can't tell that desktops have different images, and a revert sets one image on all of them. |

## Design Notes

### The Agent and the Shell

- The theme's colors depend on the theme, and only the shell can resolve custom themes. So the shell sends them: `aeosctl theme` carries the light flag and the `accent`, `border`, `bar`, and `text` colors. The shell sends it at startup and after every theme switch.
- The agent applies the theme to every recorded Theme Sync change. A change that is on keeps its original and gets new applied values. If a change is turned on before the shell has sent a theme, the record starts with nothing changed and the next theme fills it in.
- **Changed outside Aeos:** if you change one of these settings in Windows yourself, a theme switch leaves it alone and Settings says so. Turning the change off and on again records your value as the new original.
- The window frame changes run on their own agent thread, with WinEvent hooks for focus changes and newly shown windows. When one turns on, the agent sets every shown top-level window. Focus changes set the border, and newly shown windows get the frame. Their colors are saved in the record, so they survive an agent restart.
- Turning a frame change off returns every shown window to Windows' frame. The recovery hotkey leaves frames alone, since they don't affect input. If the agent stops, the frames stay until those windows close.

### Wallpaper

- With wallpaper sync on, switching themes sets the bundled image on every Windows virtual desktop. Lock screen sync applies that image to the lock screen too. A manual choice lasts until the next theme switch. This replaces phase 3's per-theme memory.
- Turning wallpaper sync on in Settings sets the theme's image at once. Turning it on in setup sets it when the shell starts, if Windows shows another image.
- Revert all, from Win+X or Settings > Windows, also turns off wallpaper and lock screen sync. Otherwise the next start would set the theme's image again.
- [Clean installation](phase-9.md#installer-upgrades) reads `look.wallpaperSync` and `look.lockScreenSync` from `settings.json`. Unchecking wallpaper sync requests restoration of the recorded desktop background while the old shell is running. Unchecking lock screen sync separately requests the original lock screen.
- Settings > Wallpaper's Apply also sets every desktop, and the lock screen with lock-screen sync on. Both use the same record. See [manual wallpaper](os-changes.md#manual-wallpaper).
- Wallpaper sync covers every virtual desktop. The agent records one original for all of them. Sync starts only while every desktop shows the same image. If they differ, Settings says so.
- Reverting while the shell runs restores the original on every desktop through waku. Revert-all with the shell stopped restores the current desktop only.
- A Phase 3 record for a single desktop still reverts as before.
- Turning sync off returns to Phase 3's manual Apply.
- The bundled images are part of the install. Uninstall removes them, and a wallpaper still set from them keeps Windows' own cached copy.

### Lock Screen

- The agent records the lock screen's original image and Spotlight's value before the first change.
- Revert restores a plain picture with `LockScreen.SetImageFileAsync`, then writes Spotlight's value back. Windows can't report the picture it shows in a form Aeos can compare, so this revert doesn't check the current value first.
- If Spotlight doesn't come back, or the original picture is missing, Settings > Wallpaper says why and offers a button for Settings > Lock screen.
- Turning lock-screen sync off restores the original lock screen.

## Done When

- Switching the Aeos theme updates Windows' mode, accent, wallpaper on every desktop, lock screen, and window frames without signing out.
- Each change turns off on its own and restores Windows' values.
- The installer ships every listed image, and each one matches its SHA-256.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled:
  - The border uses `DWMWA_BORDER_COLOR`. Unfocused windows use the `border` role.
  - Wallpaper sync is automatic and covers every virtual desktop. The lock screen uses the desktop image.
  - Images are bundled at build time, one per theme. Each family has a dark and a light image, except Dustveil and Dracula, which have no light theme.
  - Lock-screen revert writes Spotlight's value back, and opens Settings > Lock screen if that fails.
  - A setting changed outside Aeos is skipped, not overwritten.
- Settled at phase start: `DWMWA_WINDOW_CORNER_PREFERENCE`, `DWMWA_CAPTION_COLOR`, `DWMWA_TEXT_COLOR` and `DWMWA_BORDER_COLOR` work on other apps' windows. On build 26300 an unelevated process set all four on Character Map's window, and each call returned `S_OK`. So square corners and themed title bars moved here from [injection](os-changes.md#injection). Hidden title bars still wait for injection.
