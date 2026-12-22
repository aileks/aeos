//! waku sets the picture. Windows can't reliably identify it afterward, so the agent
//! restores the original unconditionally. Spotlight also needs the undocumented
//! `RotatingLockScreenEnabled` value restored.

use crate::{Result, catalog::is_not_found};
use aeos_agent_core::Value;
use std::path::Path;
use windows::{
    Foundation::Uri, Storage::StorageFile, System::UserProfile::LockScreen, core::HSTRING,
};
use windows_registry::CURRENT_USER;

const CONTENT: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const SPOTLIGHT: &str = "RotatingLockScreenEnabled";

/// Spotlight's value under this key. None if Windows hasn't set it.
fn spotlight(content: &str) -> Result<Option<u32>> {
    match CURRENT_USER
        .open(content)
        .and_then(|key| key.get_u32(SPOTLIGHT))
    {
        Ok(value) => Ok(Some(value)),
        Err(e) if is_not_found(&e) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Whether `restore` can bring this lock screen back.
fn is_restorable(image: &str, spotlight: Option<u32>) -> bool {
    spotlight == Some(1) || Path::new(image).is_file()
}

/// Lock screen's current picture as a local path, or empty when not a local file.
fn image() -> Result<String> {
    let uri = LockScreen::OriginalImageFile()?;
    if uri.SchemeName()? != "file" {
        return Ok(String::new());
    }
    let path = Uri::UnescapeComponent(&uri.Path()?)?.to_string_lossy();
    Ok(path.trim_start_matches('/').replace('/', "\\"))
}

pub fn current() -> Result<Value> {
    let (lock_image, spotlight) = (image()?, spotlight(CONTENT)?);
    if !is_restorable(&lock_image, spotlight) {
        return Err("Choose a picture in Settings > Lock screen first".into());
    }
    Ok(Value::LockScreen {
        lock_image,
        spotlight,
    })
}

pub fn restore(value: &Value) -> Result<()> {
    let Value::LockScreen {
        lock_image,
        spotlight: original,
    } = value
    else {
        return Err("Expected a lock screen".into());
    };
    if Path::new(lock_image).is_file() {
        let file =
            StorageFile::GetFileFromPathAsync(&HSTRING::from(lock_image.as_str()))?.join()?;
        LockScreen::SetImageFileAsync(&file)?.join()?;
    }
    let key = CURRENT_USER.create(CONTENT)?;
    match original {
        Some(n) => key.set_u32(SPOTLIGHT, *n)?,
        None => match key.remove_value(SPOTLIGHT) {
            Err(e) if !is_not_found(&e) => return Err(e.into()),
            _ => (),
        },
    }
    if spotlight(CONTENT)? != *original {
        return Err("Windows did not restore Spotlight. Open Settings > Lock screen".into());
    }
    if !is_restorable(lock_image, *original) {
        return Err(
            "The original lock screen picture is missing. Open Settings > Lock screen".into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_screen_needs_a_local_picture_or_spotlight() -> Result<()> {
        let picture = std::env::current_exe()?;
        let picture = picture.to_str().ok_or("Expected a Unicode path")?;
        for spotlight in [None, Some(0)] {
            assert!(is_restorable(picture, spotlight));
            assert!(!is_restorable("", spotlight));
            assert!(!is_restorable(r"C:\missing\picture.jpg", spotlight));
        }
        assert!(is_restorable("", Some(1)));
        Ok(())
    }

    #[test]
    fn an_unreadable_spotlight_value_is_an_error() -> Result<()> {
        let path = format!(r"Software\aeos-test-spotlight-{}", std::process::id());
        assert_eq!(spotlight(&path)?, None);
        let key = CURRENT_USER.create(&path)?;
        let missing = spotlight(&path);
        key.set_u32(SPOTLIGHT, 1)?;
        let enabled = spotlight(&path);
        key.set_string(SPOTLIGHT, "1")?;
        let unreadable = spotlight(&path);
        CURRENT_USER.remove_tree(&path)?;
        assert_eq!(missing?, None);
        assert_eq!(enabled?, Some(1));
        assert!(unreadable.is_err());
        Ok(())
    }
}
