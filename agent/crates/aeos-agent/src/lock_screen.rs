//! The lock screen picture that wallpaper sync replaces. waku sets the new picture; the agent
//! records the original and puts it back.
//!
//! Windows doesn't report the picture it shows in a form that can be compared with what Aeos
//! set, so revert restores the original without comparing. Spotlight isn't a file: its
//! `RotatingLockScreenEnabled` value is recorded and written back, which is undocumented.

use crate::Result;
use aeos_agent_core::Value;
use std::path::Path;
use windows::{
    Foundation::Uri, Storage::StorageFile, System::UserProfile::LockScreen, core::HSTRING,
};
use windows_registry::CURRENT_USER;

const CONTENT: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const SPOTLIGHT: &str = "RotatingLockScreenEnabled";

fn spotlight() -> Option<u32> {
    CURRENT_USER
        .open(CONTENT)
        .and_then(|key| key.get_u32(SPOTLIGHT))
        .ok()
}

/// The lock screen's current picture as a local path, or empty when it isn't a local file.
fn image() -> Result<String> {
    let uri = LockScreen::OriginalImageFile()?;
    if uri.SchemeName()? != "file" {
        return Ok(String::new());
    }
    let path = Uri::UnescapeComponent(&uri.Path()?)?.to_string_lossy();
    Ok(path.trim_start_matches('/').replace('/', "\\"))
}

pub fn current() -> Result<Value> {
    Ok(Value::LockScreen {
        lock_image: image()?,
        spotlight: spotlight(),
    })
}

/// Puts the original picture back, then Spotlight's value.
pub fn restore(value: &Value) -> Result<()> {
    let Value::LockScreen {
        lock_image,
        spotlight: original,
    } = value
    else {
        return Err("Expected a lock screen".into());
    };
    let picture = !lock_image.is_empty() && Path::new(lock_image).is_file();
    if picture {
        let file =
            StorageFile::GetFileFromPathAsync(&HSTRING::from(lock_image.as_str()))?.join()?;
        LockScreen::SetImageFileAsync(&file)?.join()?;
    }
    let key = CURRENT_USER.create(CONTENT)?;
    match original {
        Some(n) => key.set_u32(SPOTLIGHT, *n)?,
        None => {
            let _ = key.remove_value(SPOTLIGHT);
        }
    }
    if spotlight() != *original {
        return Err("Windows did not restore Spotlight. Open Settings > Lock screen".into());
    }
    if !picture && *original != Some(1) {
        return Err(
            "The original lock screen picture is missing. Open Settings > Lock screen".into(),
        );
    }
    Ok(())
}
