use crate::Result;
use aeos_agent_core::Value;
use std::path::Path;
use windows::{
    Win32::{System::Com::*, UI::Shell::*},
    core::{HSTRING, PCWSTR},
};
use windows_registry::CURRENT_USER;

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

fn desktop_id() -> Result<[u8; 16]> {
    let key =
        CURRENT_USER.open(r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops")?;
    key.get_bytes("CurrentVirtualDesktop")?
        .try_into()
        .map_err(|_| "Cannot identify this virtual desktop".into())
}

pub fn current() -> Result<Value> {
    let id = desktop_id()?;
    with_desktop(|desktop| unsafe {
        let status = desktop.GetStatus()?;
        if status.contains(DSS_SLIDESHOW) || status.contains(DSS_DISABLED_BY_REMOTE_SESSION) {
            return Err("Cannot restore a slideshow or remote wallpaper".into());
        }
        // A null monitor ID only returns a path when all monitors share one image.
        let raw = desktop.GetWallpaper(PCWSTR::null())?;
        if raw.is_null() {
            return Err("Expected one static wallpaper across all monitors".into());
        }
        let text = raw.to_string();
        CoTaskMemFree(Some(raw.0.cast()));
        let path = local_image(&text?)
            .map_err(|_| "The current background must be one local image across all monitors")?;
        if !Path::new(&path).is_file() {
            return Err("The current wallpaper file is missing".into());
        }
        if desktop_id()? != id {
            return Err("Virtual desktop changed".into());
        }
        Ok(Value::Wallpaper { desktop: id, path })
    })
}

const DESKTOPS: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops\Desktops";

/// Checks that no virtual desktop has an image of its own other than `path`. A desktop with its
/// own image has a `Wallpaper` value under its key, which is undocumented (build 26300).
fn desktops_agree(path: &str) -> Result<()> {
    let desktops = match CURRENT_USER.open(DESKTOPS) {
        Ok(key) => key,
        Err(_) => return Ok(()),
    };
    for name in desktops.keys()? {
        let Ok(image) = desktops
            .open(&name)
            .and_then(|key| key.get_string("Wallpaper"))
        else {
            continue;
        };
        if !image.is_empty() && !image.replace('/', "\\").eq_ignore_ascii_case(path) {
            return Err(
                "Virtual desktops show different wallpapers. Give them one image first".into(),
            );
        }
    }
    Ok(())
}

/// The one image every virtual desktop shows.
pub fn current_synced() -> Result<Value> {
    let Value::Wallpaper { path, .. } = current()? else {
        unreachable!()
    };
    desktops_agree(&path)?;
    Ok(Value::AllDesktops { all_desktops: path })
}

/// Sets the image on every desktop through the shell, which owns waku's all-desktops call. With
/// the shell stopped, only the current desktop gets it.
fn restore_synced(path: &str) -> Result<()> {
    let path = local_image(path)?;
    if !Path::new(&path).is_file() {
        return Err("The original wallpaper file is missing".into());
    }
    let _ = crate::keys::wakuc(&[
        "call".into(),
        "aeos".into(),
        "restoreWallpaper".into(),
        path.clone(),
    ]);
    if current_synced()?
        == (Value::AllDesktops {
            all_desktops: path.clone(),
        })
    {
        return Ok(());
    }
    with_desktop(|desktop| {
        unsafe { desktop.SetWallpaper(PCWSTR::null(), &HSTRING::from(&path))? }
        Ok(())
    })?;
    let Value::Wallpaper { path: shown, .. } = current()? else {
        unreachable!()
    };
    if !shown.eq_ignore_ascii_case(&path) {
        return Err("Windows did not restore the wallpaper".into());
    }
    Ok(())
}

pub fn restore(value: &Value) -> Result<()> {
    if let Value::AllDesktops { all_desktops } = value {
        return restore_synced(all_desktops);
    }
    let Value::Wallpaper { desktop, path } = value else {
        return Err("Expected a wallpaper".into());
    };
    if desktop_id()? != *desktop {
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
}
