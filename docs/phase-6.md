# Phase 6: Theme Sync, Focus Border, and Wallpapers

Status: planned. See [development](../DEVELOPMENT.md).

## Goal

Make Windows follow the Aeos theme, and ship wallpapers for each built-in theme. The Windows changes are optional and start unchecked.

## Scope

- Windows' dark and light mode follow the theme's variant. `themes.js` gets a `light` flag per theme for this.
- Windows' accent color follows the theme's `accent`.
- Windows' transparency effects off.
- **Focus border:** the focused window's border uses the theme's `accent`. Unfocused windows use the theme's `border` role.
- **Wallpaper sync:** switching themes sets the wallpaper to that theme's default image. The lock screen uses the same image.
- **Bundled wallpapers:** each theme family ships its own images. Settings > Wallpaper lists them beside the user's own.

### Wallpapers

The build script downloads each image from a pinned commit, checks its SHA-256, and keeps it in `installer/build/`, the same way it handles the waku MSIX. The installer copies them to `%LOCALAPPDATA%\Programs\aeos\wallpapers\<family>\`. Dustveil's image lives in the repo at `wallpapers/dustveil/`, because it is Aeos's own.

Only images whose license allows redistribution are used. The installer keeps each source's license notice beside its images.

| Theme | Image | Source | License |
| --- | --- | --- | --- |
| Dustveil | `dunes.png` | this repo | GPL-3.0, with the rest of Aeos |
| Catppuccin Mocha | `minimalistic/catppuccin_triangle.png` | [zhichaoh/catppuccin-wallpapers](https://github.com/zhichaoh/catppuccin-wallpapers/blob/1023077979591cdeca76aae94e0359da1707a60e/minimalistic/catppuccin_triangle.png) | MIT |
| Catppuccin Latte | `mandelbrot/mandelbrot_gap_lavender.png` | [zhichaoh/catppuccin-wallpapers](https://github.com/zhichaoh/catppuccin-wallpapers/blob/1023077979591cdeca76aae94e0359da1707a60e/mandelbrot/mandelbrot_gap_lavender.png) | MIT |
| Dracula | `first-collection/base.png` | [dracula/wallpaper](https://github.com/dracula/wallpaper/blob/f2b8cc4223bcc2dfd5f165ab80f701bbb84e3303/first-collection/base.png) | MIT |
| Rosé Pine | `illustration/block-wave-moon.png` by ng-hai | [rose-pine/wallpapers](https://github.com/rose-pine/wallpapers/blob/5231136a4c03c027bad61f9a9d775f23feb1e5d9/illustration/block-wave-moon.png) | CC0-1.0 |
| Rosé Pine Dawn | `illustration/block-wave-dawn.png` by ng-hai | [rose-pine/wallpapers](https://github.com/rose-pine/wallpapers/blob/5231136a4c03c027bad61f9a9d775f23feb1e5d9/illustration/block-wave-dawn.png) | CC0-1.0 |
| Tokyo Night | `night/abstract/lockscreen_00_3840x2160.png` | [tokyo-night/wallpapers](https://github.com/tokyo-night/wallpapers/blob/9a72582d7505da9a28b2fd77c155fbf140f6c8f0/night/abstract/lockscreen_00_3840x2160.png) | MIT |
| Tokyo Night Day | `light/abstract/lockscreen_00_3840x2160.png` | [tokyo-night/wallpapers](https://github.com/tokyo-night/wallpapers/blob/9a72582d7505da9a28b2fd77c155fbf140f6c8f0/light/abstract/lockscreen_00_3840x2160.png) | MIT |

SHA-256 of each file at the pinned commit:

| Image | SHA-256 |
| --- | --- |
| Catppuccin triangles | `d90fb89f6aa1c744ec8979ae6012a4017ace1c0502be2905f537a1a967fbdadd` |
| Catppuccin Mandelbrot lavender | `b8941c5fd2404ee6d424600b75a4f2d011344d9a4f8ba53811df3b8ff0386531` |
| Dracula base | `257066e9d33d917a636aebea95ac77a4f162e142822d311830f2a094e2497a1b` |
| Rosé Pine block wave moon | `55e9cd3f6689e79854f007ea678287cd3922abef46bde1ea2faf6f8129913e51` |
| Rosé Pine block wave dawn | `1bbe32f45349c64700cb60e28925d977d8db31b891bbd163f9c8bbbf453bcf62` |
| Tokyo Night abstract night | `b3112974e0822baca43f0d01af37ec9c574b08b9bee4b1744b5f0750b346377a` |
| Tokyo Night abstract light | `991e781fbc8e26b0aa4660756d73ebb8bd194233e339e4769986498c120f7303` |

Notes on the sources, as of 2026-12-13:

- **Catppuccin:** the source is an MIT copy of the Catppuccin org's old wallpapers repo. Both picks are drawn shapes in the Catppuccin palette, not photos or outside art.
- **Gruvbox:** no image yet. The suggested source, [AngelJumbo/gruvbox-wallpapers](https://github.com/AngelJumbo/gruvbox-wallpapers), has no license, so its images can't be bundled.
- **Dracula:** only one image. The repo is MIT, but its README says some material came from Freepik, Unsplash, and Shutterstock. `base.png` is from the first collection, which its author, kajwski, posted as original work. The other images may be stock-based, so none was picked.

## APIs Used

- Mode and accent are registry values, followed by a `WM_SETTINGCHANGE` broadcast with `SendMessageTimeoutW`.
- The border uses `DwmSetWindowAttribute` with `DWMWA_BORDER_COLOR` on each window. Windows draws it at its own width.
- waku's `S.Wallpapers` can set the desktop and the lock screen ([wakuc: wallpaper](https://github.com/JanDeDobbeleer/waku/blob/v0.13.4/docs/wiki/wakuc.md#wallpaper)). The agent's [manual wallpaper](os-changes.md#manual-wallpaper) commands still record the original.
- Prior art for the border: GlazeWM's [native_window.rs](https://github.com/glzr-io/glazewm/blob/5709ad0a3c7c386bbc3e38166a865ffc12937515/packages/wm-platform/src/platform_impl/windows/native_window.rs), and komorebi's [window.rs](https://github.com/LGUG2Z/komorebi/blob/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/window.rs) and [border_manager](https://github.com/LGUG2Z/komorebi/tree/72aa4c97ade72b802a008bdba4bf59cca04df665/komorebi/src/border_manager) (read only).

## Design Notes

- Each theme has one default image, listed above. Switching themes always sets the desktop and lock screen to the new theme's default, even if the user picked another image before. Settings > Wallpaper can still set any image until the next theme switch. This replaces Phase 3's per-theme memory.
- A theme without a default image (Gruvbox for now) leaves the current wallpaper alone.
- Turning sync off returns to Phase 3's manual Apply.
- The lock screen change is recorded and reverted like the desktop change.
- The bundled images are part of the install. Uninstall removes them, and a wallpaper still set from them keeps Windows' own cached copy.

## Done When

- Switching the Aeos theme updates Windows' mode, accent, wallpaper, lock screen, and the border without signing out.
- Each change turns off on its own and restores Windows' values.
- The installer ships every listed image, and each one matches its SHA-256.
- `tools/dev.sh check` passes.

## Decisions at Phase Start

- Settled: the border uses `DWMWA_BORDER_COLOR`. Unfocused windows use the `border` role. Wallpaper sync is automatic. The lock screen uses the desktop image. Images are bundled at build time, 2 per family.
- Still to settle:
  - Images for Catppuccin, Gruvbox, and a second Dracula image.
  - Whether `DWMWA_WINDOW_CORNER_PREFERENCE` and `DWMWA_CAPTION_COLOR` work on other apps' windows. If they do, square corners and themed title bars move here from [injection](os-changes.md#injection).
