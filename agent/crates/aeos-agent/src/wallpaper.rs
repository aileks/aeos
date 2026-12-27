use crate::{Result, catalog};
use aeos_agent_core::Value;
use std::{path::Path, thread, time::Duration};
use windows::{
    Win32::{
        System::Com::*,
        UI::{
            Shell::*,
            WindowsAndMessaging::{
                SPI_GETDESKWALLPAPER, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
                SystemParametersInfoW,
            },
        },
    },
    core::{GUID, HSTRING, PCWSTR},
};
use windows_registry::CURRENT_USER;

const VIRTUAL_DESKTOPS: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";
const DESKTOPS: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops\Desktops";

/// The recorded original when Aeos can't save what the desktop shows. Never a path.
pub const WINDOWS_DEFAULT: &str = "Windows default";

/// Aeos couldn't put the current background back.
#[derive(Debug)]
pub struct NotRestorable(pub(crate) &'static str);

impl std::fmt::Display for NotRestorable {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for NotRestorable {}

fn with_desktop<T>(action: impl FnOnce(&IDesktopWallpaper) -> Result<T>) -> Result<T> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }
    let result = (|| {
        let desktop: IDesktopWallpaper =
            unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)? };
        action(&desktop)
    })();
    unsafe {
        CoUninitialize();
    }
    result
}

pub fn local_image(path: &str) -> Result<String> {
    let path = path.replace('/', "\\");
    let bytes = path.as_bytes();
    if !matches!(bytes, [b'a'..=b'z' | b'A'..=b'Z', b':', b'\\', ..])
        || path[2..].contains([':', '\0'])
        || path.split('\\').any(|part| matches!(part, "." | ".."))
        || !matches!(
            Path::new(&path)
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str(),
            "jpg" | "jpeg" | "png" | "bmp" | "webp"
        )
    {
        return Err("Choose a local JPG, PNG, BMP, or WebP image".into());
    }
    Ok(path)
}

/// The current virtual desktop, or zeros if Windows hasn't recorded one. A new account has no
/// `CurrentVirtualDesktop` value until it uses virtual desktops.
fn desktop_id(key: &str) -> Result<[u8; 16]> {
    let id = CURRENT_USER
        .open(key)
        .and_then(|key| key.get_bytes("CurrentVirtualDesktop"));
    let Some(id) = catalog::optional(id)? else {
        return Ok([0; 16]);
    };
    id.try_into()
        .map_err(|_| "Cannot identify this virtual desktop".into())
}

/// Windows has no wallpaper path for a solid color. It also has none for different pictures on each
/// monitor when asked for one path, so this asks for the user's setting instead.
fn is_solid_color() -> Result<bool> {
    let mut path = [0u16; 260];
    unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            path.len() as u32,
            Some(path.as_mut_ptr().cast()),
            Default::default(),
        )?;
    }
    Ok(path[0] == 0)
}

/// The wallpaper on this virtual desktop. An empty path is a solid color.
pub fn current() -> Result<Value> {
    let id = desktop_id(VIRTUAL_DESKTOPS)?;
    with_desktop(|desktop| unsafe {
        let status = desktop.GetStatus()?;
        if status.contains(DSS_DISABLED_BY_REMOTE_SESSION) {
            return Err("Windows hides the wallpaper in this remote session".into());
        }
        if status.contains(DSS_SLIDESHOW) {
            return Err(NotRestorable("Cannot restore a slideshow").into());
        }
        // A null monitor ID only returns a path when all monitors share one image.
        let raw = desktop.GetWallpaper(PCWSTR::null())?;
        if raw.is_null() {
            return Err(NotRestorable("Expected one static wallpaper across all monitors").into());
        }
        let text = raw.to_string();
        CoTaskMemFree(Some(raw.0.cast()));
        let text = text?;
        let path = if text.is_empty() && is_solid_color()? {
            text
        } else {
            local_image(&text).map_err(|_| {
                NotRestorable(
                    "The current background must be a solid color or one local image across all monitors",
                )
            })?
        };
        if !path.is_empty() && !Path::new(&path).is_file() {
            return Err(NotRestorable("The current wallpaper file is missing").into());
        }
        if desktop_id(VIRTUAL_DESKTOPS)? != id {
            return Err("Virtual desktop changed".into());
        }
        Ok(Value::Wallpaper { desktop: id, path })
    })
}

/// The registry names of the virtual desktops besides the current one. The registry can also hold
/// desktops the user closed. A new account has no list until it uses virtual desktops.
fn other_desktops(key: &str) -> Result<Vec<String>> {
    let ids = CURRENT_USER
        .open(key)
        .and_then(|key| key.get_bytes("VirtualDesktopIDs"));
    let ids = catalog::optional(ids)?.unwrap_or_default();
    let (ids, _) = ids.as_chunks::<16>();
    if ids.len() < 2 {
        return Ok(Vec::new());
    }
    let current = desktop_id(key)?;
    Ok(ids
        .iter()
        .filter(|id| **id != current)
        .map(|id| {
            let [a, b, c, d, e, f, g, h, rest @ ..] = *id;
            let id = GUID::from_values(
                u32::from_le_bytes([a, b, c, d]),
                u16::from_le_bytes([e, f]),
                u16::from_le_bytes([g, h]),
                rest,
            );
            format!("{{{id:?}}}")
        })
        .collect())
}

pub fn is_only_desktop() -> Result<bool> {
    Ok(other_desktops(VIRTUAL_DESKTOPS)?.is_empty())
}

/// Windows can report a path with other capitals than it was given, such as `C:\WINDOWS`.
pub fn is_same_path(a: &str, b: &str) -> bool {
    a.replace('/', "\\").to_lowercase() == b.replace('/', "\\").to_lowercase()
}

/// Checks no other virtual desktop has its own image other than `path`. A desktop with its own image
/// has an undocumented `Wallpaper` value under its key (build 26300). The current desktop's value
/// can differ from the picture Windows shows, so it doesn't count.
fn desktops_agree(key: &str, path: &str) -> Result<()> {
    for name in other_desktops(key)? {
        let image = CURRENT_USER
            .open(format!(r"{key}\Desktops\{name}"))
            .and_then(|key| key.get_string("Wallpaper"));
        let image = match image {
            Ok(image) => image,
            Err(e) if catalog::is_not_found(&e) => continue,
            Err(e) => return Err(format!("Cannot read a virtual desktop's wallpaper: {e}").into()),
        };
        if !image.is_empty() && !is_same_path(&image, path) {
            return Err("Virtual desktops show different wallpapers".into());
        }
    }
    Ok(())
}

/// The current desktop's wallpaper, whatever the others show.
pub fn shown() -> Result<Value> {
    let Value::Wallpaper { path, .. } = current()? else {
        unreachable!()
    };
    Ok(Value::AllDesktops { all_desktops: path })
}

/// Fails if the virtual desktops show different wallpapers.
pub fn current_synced() -> Result<Value> {
    let shown = shown()?;
    // Windows uses a solid color on every virtual desktop.
    if let Value::AllDesktops { all_desktops } = &shown
        && !all_desktops.is_empty()
    {
        desktops_agree(VIRTUAL_DESKTOPS, all_desktops)?;
    }
    Ok(shown)
}

/// Forgets the images of the virtual desktops under `key`.
fn clear_desktops(key: &str) -> Result<()> {
    let Some(desktops) = catalog::optional(CURRENT_USER.open(key))? else {
        return Ok(());
    };
    for name in desktops.keys()? {
        let desktop = CURRENT_USER.create(format!(r"{key}\{name}"))?;
        if catalog::optional(desktop.get_string("Wallpaper"))?.is_some() {
            desktop.set_string("Wallpaper", "")?;
        }
    }
    Ok(())
}

/// Sets the user's wallpaper and waits for Windows to report it. An empty path leaves the solid color
/// Windows kept.
pub fn set_user_wallpaper(path: &str) -> Result<()> {
    let text = HSTRING::from(path);
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(text.as_ptr().cast_mut().cast()),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )?;
    }
    for _ in 0..20 {
        if matches!(current(), Ok(Value::Wallpaper { path: shown, .. }) if is_same_path(&shown, path))
        {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("Windows did not change the background".into())
}

fn restore_solid_color() -> Result<()> {
    clear_desktops(DESKTOPS)?;
    set_user_wallpaper("")
}

fn restore_synced(path: &str) -> Result<()> {
    if path.is_empty() {
        return restore_solid_color();
    }
    match local_image(path) {
        Ok(path) if Path::new(&path).is_file() => restore_image(path),
        _ => restore_image(default_image()?),
    }
}

/// The picture Windows 11 comes with, for when the original can't be restored.
pub fn default_image() -> Result<String> {
    let folder = crate::restore::windows_folder()?;
    Ok(format!(r"{folder}\Web\Wallpaper\Windows\img0.jpg"))
}

/// Whether every virtual desktop shows `path`.
fn shows_everywhere(path: &str) -> bool {
    matches!(current_synced(), Ok(Value::AllDesktops { all_desktops }) if is_same_path(&all_desktops, path))
}

fn restore_image(path: String) -> Result<()> {
    let is_only_desktop = is_only_desktop()?;
    let sent = crate::waku::send(&[
        "call".into(),
        "aeos".into(),
        "restoreWallpaper".into(),
        path.clone(),
    ])
    .and_then(|reply| {
        if reply.trim() == "ok" {
            Ok(())
        } else {
            Err("Wallpaper restore failed".into())
        }
    });
    if !is_only_desktop {
        sent.map_err(
            |_| "Start the installed Aeos shell and retry restoring the wallpaper on all desktops.",
        )?;
    } else if !shows_everywhere(&path) {
        // waku refuses on an account whose desktop Windows hasn't listed.
        set_user_wallpaper(&path)?;
    }
    // Windows can take a moment to show a new wallpaper. waku 0.13.4 also checks for 3 seconds.
    for _ in 0..30 {
        if shows_everywhere(&path) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("Windows did not restore the wallpaper on all desktops".into())
}

pub fn restore(value: &Value) -> Result<()> {
    if let Value::AllDesktops { all_desktops } = value {
        return restore_synced(all_desktops);
    }
    let Value::Wallpaper { desktop, path } = value else {
        return Err("Expected a wallpaper".into());
    };
    if desktop_id(VIRTUAL_DESKTOPS)? != *desktop {
        return Err("Return to the virtual desktop where you applied the wallpaper".into());
    }
    let path = local_image(path)?;
    if !Path::new(&path).is_file() {
        return Err("The original wallpaper file is missing".into());
    }
    with_desktop(|desktop| {
        unsafe { desktop.SetWallpaper(PCWSTR::null(), &HSTRING::from(&path))? }
        Ok(())
    })?;
    if current()? != *value {
        return Err("Windows did not restore the wallpaper".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_matches_however_windows_spells_it() {
        let path = r"C:\WINDOWS\Web\Wallpaper\Windows\img0.jpg";
        assert!(is_same_path(
            "C:/Windows/web/wallpaper/Windows/img0.jpg",
            path
        ));
        assert!(!is_same_path(
            r"C:\Windows\Web\Wallpaper\Windows\img19.jpg",
            path
        ));
    }

    #[test]
    fn wallpaper_paths_are_local_images() {
        assert_eq!(
            local_image("C:/My Pictures/test.JPG").unwrap(),
            r"C:\My Pictures\test.JPG"
        );
        for invalid in [
            r"\\server\image.jpg",
            "relative.png",
            "C:/a/../x.png",
            "D:/a.png:other.png",
            "C:/test.cmd",
        ] {
            assert!(local_image(invalid).is_err());
        }
    }

    #[test]
    fn a_solid_color_clears_the_image_of_every_desktop() -> Result<()> {
        let root = format!(r"Software\aeos-test-solid-{}", std::process::id());
        assert!(clear_desktops(&root).is_ok());
        CURRENT_USER.create(format!(r"{root}\none"))?;
        let image = CURRENT_USER.create(format!(r"{root}\image"))?;
        image.set_string("Wallpaper", r"C:\wallpaper.png")?;
        let cleared = clear_desktops(&root);
        let value = image.get_string("Wallpaper");
        CURRENT_USER.remove_tree(&root)?;
        cleared?;
        assert_eq!(value?, "");
        Ok(())
    }

    #[test]
    fn a_new_account_has_no_current_desktop() -> Result<()> {
        let root = format!(r"Software\aeos-test-desktop-id-{}", std::process::id());
        let no_key = desktop_id(&root);
        let key = CURRENT_USER.create(&root)?;
        let no_value = desktop_id(&root);
        key.set_bytes(
            "CurrentVirtualDesktop",
            windows_registry::Type::Bytes,
            &[7; 16],
        )?;
        let recorded = desktop_id(&root);
        key.set_bytes(
            "CurrentVirtualDesktop",
            windows_registry::Type::Bytes,
            &[7; 3],
        )?;
        let invalid = desktop_id(&root);
        CURRENT_USER.remove_tree(&root)?;
        assert_eq!(no_key?, [0; 16]);
        assert_eq!(no_value?, [0; 16]);
        assert_eq!(recorded?, [7; 16]);
        assert!(invalid.is_err());
        Ok(())
    }

    #[test]
    fn only_other_open_desktops_have_to_agree() -> Result<()> {
        let root = format!(r"Software\aeos-test-desktops-{}", std::process::id());
        let path = r"C:\wallpaper.png";
        assert!(desktops_agree(&root, path).is_ok());
        let name = |n: u8| {
            let part = format!("{n:02X}").repeat(2);
            format!("{{{part}{part}-{part}-{part}-{part}-{part}{part}{part}}}")
        };
        let key = CURRENT_USER.create(&root)?;
        let list = |ids: &[u8]| {
            let ids: Vec<u8> = ids.iter().flat_map(|id| [*id; 16]).collect();
            key.set_bytes("VirtualDesktopIDs", windows_registry::Type::Bytes, &ids)
        };
        for closed_or_current in [1, 9] {
            CURRENT_USER
                .create(format!(r"{root}\Desktops\{}", name(closed_or_current)))?
                .set_string("Wallpaper", r"C:\leftover.png")?;
        }
        let no_list = desktops_agree(&root, path);
        list(&[1])?;
        let one = desktops_agree(&root, path);
        key.set_bytes(
            "CurrentVirtualDesktop",
            windows_registry::Type::Bytes,
            &[1; 16],
        )?;
        list(&[1, 2, 3])?;
        let same = CURRENT_USER.create(format!(r"{root}\Desktops\{}", name(2)))?;
        same.set_string("Wallpaper", "c:/Wallpaper.png")?;
        let agreed = desktops_agree(&root, path);
        same.set_string("Wallpaper", r"C:\other.png")?;
        let other = desktops_agree(&root, path);
        same.set_u32("Wallpaper", 1)?;
        let unreadable = desktops_agree(&root, path);
        CURRENT_USER.remove_tree(&root)?;
        assert!(no_list.is_ok());
        assert!(one.is_ok());
        assert!(agreed.is_ok());
        assert!(other.is_err());
        assert!(unreadable.is_err());
        Ok(())
    }
}
