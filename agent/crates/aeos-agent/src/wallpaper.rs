use crate::{Result, catalog::is_not_found};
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

/// Checks no virtual desktop under `key` has its own image other than `path`. A desktop with its own
/// image has an undocumented `Wallpaper` value under its key (build 26300).
fn desktops_agree(key: &str, path: &str) -> Result<()> {
    let desktops = match CURRENT_USER.open(key) {
        Ok(key) => key,
        Err(e) if is_not_found(&e) => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    for name in desktops.keys()? {
        let image = match desktops
            .open(&name)
            .and_then(|key| key.get_string("Wallpaper"))
        {
            Ok(image) => image,
            Err(e) if is_not_found(&e) => continue,
            Err(e) => return Err(format!("Cannot read a virtual desktop's wallpaper: {e}").into()),
        };
        if !image.is_empty() && !image.replace('/', "\\").eq_ignore_ascii_case(path) {
            return Err(
                "Virtual desktops show different wallpapers. Give them one image first".into(),
            );
        }
    }
    Ok(())
}

pub fn current_synced() -> Result<Value> {
    let Value::Wallpaper { path, .. } = current()? else {
        unreachable!()
    };
    desktops_agree(DESKTOPS, &path)?;
    Ok(Value::AllDesktops { all_desktops: path })
}

/// The current desktop alone cannot confirm an all-desktops restore.
fn restore_synced(path: &str) -> Result<()> {
    let path = local_image(path)?;
    if !Path::new(&path).is_file() {
        return Err("The original wallpaper file is missing".into());
    }
    crate::waku::send(&[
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
    })
    .map_err(
        |_| "Start the installed Aeos shell and retry restoring the wallpaper on all desktops.",
    )?;
    if current_synced()? != (Value::AllDesktops { all_desktops: path }) {
        return Err("Windows did not restore the wallpaper on all desktops".into());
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

    #[test]
    fn an_unreadable_desktop_wallpaper_is_an_error() -> Result<()> {
        let root = format!(r"Software\aeos-test-desktops-{}", std::process::id());
        let path = r"C:\wallpaper.png";
        assert!(desktops_agree(&root, path).is_ok());
        CURRENT_USER.create(format!(r"{root}\default"))?;
        let same = CURRENT_USER.create(format!(r"{root}\same"))?;
        same.set_string("Wallpaper", "c:/Wallpaper.png")?;
        let agreed = desktops_agree(&root, path);
        same.set_string("Wallpaper", r"C:\other.png")?;
        let other = desktops_agree(&root, path);
        same.set_u32("Wallpaper", 1)?;
        let unreadable = desktops_agree(&root, path);
        CURRENT_USER.remove_tree(&root)?;
        assert!(agreed.is_ok());
        assert!(other.is_err());
        assert!(unreadable.is_err());
        Ok(())
    }
}
