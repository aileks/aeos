use crate::Result;
use aeos_agent_core::{Change, HOOK_CHANGES, Value};
use std::ffi::c_void;
use windows::{
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        UI::{
            Accessibility::{FILTERKEYS, STICKYKEYS, STICKYKEYS_FLAGS},
            WindowsAndMessaging::*,
        },
    },
    core::BOOL,
};
use windows_registry::CURRENT_USER;

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const SAVE: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS =
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(SPIF_UPDATEINIFILE.0 | SPIF_SENDCHANGE.0);

/// The Explorer Advanced value behind a registry change.
fn advanced_name(change: Change) -> Option<&'static str> {
    match change {
        Change::SnapFlyout => Some("EnableSnapAssistFlyout"),
        Change::SnapBar => Some("EnableSnapBar"),
        Change::SnapAssist => Some("SnapAssist"),
        Change::Shortcuts => Some("DisabledHotkeys"),
        Change::AeroShake => Some("DisallowShaking"),
        Change::AltTabTabs => Some("MultiTaskingAltTabFilter"),
        _ => None,
    }
}

/// Reads a setting that SystemParametersInfo returns through a pointer.
fn get<T>(action: SYSTEM_PARAMETERS_INFO_ACTION, size: u32, mut value: T) -> Result<T> {
    unsafe {
        SystemParametersInfoW(
            action,
            size,
            Some((&raw mut value).cast()),
            Default::default(),
        )?;
    }
    Ok(value)
}

/// Writes a setting that SystemParametersInfo takes through a pointer.
fn set<T>(action: SYSTEM_PARAMETERS_INFO_ACTION, size: u32, mut value: T) -> Result<()> {
    unsafe { SystemParametersInfoW(action, size, Some((&raw mut value).cast()), SAVE)? };
    Ok(())
}

/// Writes an on/off setting that SystemParametersInfo takes as pvParam itself.
fn set_switch(action: SYSTEM_PARAMETERS_INFO_ACTION, value: &Value) -> Result<()> {
    let Value::Number(n @ 0..=1) = value else {
        return Err("Invalid on/off value".into());
    };
    unsafe { SystemParametersInfoW(action, 0, Some(*n as usize as *mut c_void), SAVE)? };
    Ok(())
}

fn size_of_u32<T>() -> u32 {
    size_of::<T>() as u32
}

fn sticky_keys() -> Result<STICKYKEYS> {
    let size = size_of_u32::<STICKYKEYS>();
    let value = STICKYKEYS {
        cbSize: size,
        ..Default::default()
    };
    get(SPI_GETSTICKYKEYS, size, value)
}

fn filter_keys() -> Result<FILTERKEYS> {
    let size = size_of_u32::<FILTERKEYS>();
    let value = FILTERKEYS {
        cbSize: size,
        ..Default::default()
    };
    get(SPI_GETFILTERKEYS, size, value)
}

fn read_registry(change: Change, name: &str) -> Result<Value> {
    let key = CURRENT_USER.open(ADVANCED)?;
    let value = if change == Change::Shortcuts {
        key.get_string(name).map(Value::Text)
    } else {
        key.get_u32(name).map(Value::Number)
    };
    match value {
        Ok(v) => Ok(v),
        Err(e) if is_not_found(&e) => Ok(Value::Absent),
        Err(e) => Err(e.into()),
    }
}

fn write_registry(change: Change, name: &str, value: &Value) -> Result<()> {
    let key = CURRENT_USER.options().read().write().open(ADVANCED)?;
    match value {
        Value::Absent => key.remove_value(name)?,
        Value::Number(n) if change != Change::Shortcuts => key.set_u32(name, *n)?,
        Value::Text(s) if change == Change::Shortcuts => key.set_string(name, s)?,
        _ => return Err("Unexpected registry value type".into()),
    }
    Ok(())
}

/// Windows 11 shows the full classic context menu while this COM class has an empty
/// InprocServer32 default value.
const CLASSIC_MENU: &str = r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
const CLASSIC_MENU_SERVER: &str =
    r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";

fn is_not_found(error: &windows::core::Error) -> bool {
    error.code() == ERROR_FILE_NOT_FOUND.to_hresult()
}

/// Absent: no key. Number(0): a key without a default value. Number(1): the empty default
/// value Aeos writes. Text: any other default value.
fn read_classic_menu() -> Result<Value> {
    let key = match CURRENT_USER.open(CLASSIC_MENU_SERVER) {
        Ok(key) => key,
        Err(e) if is_not_found(&e) => return Ok(Value::Absent),
        Err(e) => return Err(e.into()),
    };
    match key.get_string("") {
        Ok(text) if text.is_empty() => Ok(Value::Number(1)),
        Ok(text) => Ok(Value::Text(text)),
        Err(e) if is_not_found(&e) => Ok(Value::Number(0)),
        Err(e) => Err(e.into()),
    }
}

fn write_classic_menu(value: &Value) -> Result<()> {
    match value {
        Value::Number(1) => CURRENT_USER
            .create(CLASSIC_MENU_SERVER)?
            .set_string("", "")?,
        Value::Text(text) => CURRENT_USER
            .create(CLASSIC_MENU_SERVER)?
            .set_string("", text)?,
        Value::Number(0) => CURRENT_USER
            .options()
            .read()
            .write()
            .open(CLASSIC_MENU_SERVER)?
            .remove_value("")?,
        Value::Absent => {
            CURRENT_USER.remove_tree(CLASSIC_MENU_SERVER)?;
            // Remove the class key too, but only when Aeos's subkey was all it held.
            let parent = CURRENT_USER.open(CLASSIC_MENU)?;
            let empty = parent.keys()?.next().is_none() && parent.values()?.next().is_none();
            drop(parent);
            if empty {
                CURRENT_USER.remove_tree(CLASSIC_MENU)?;
            }
        }
        _ => return Err("Invalid value for the context menu".into()),
    }
    Ok(())
}

pub fn read(change: Change) -> Result<Value> {
    if change == Change::ClassicMenu {
        return read_classic_menu();
    }
    if HOOK_CHANGES.contains(&change) {
        let on = crate::keys::features().contains(change);
        return Ok(if on { Value::Number(1) } else { Value::Absent });
    }
    if let Some(name) = advanced_name(change) {
        return read_registry(change, name);
    }
    Ok(match change {
        Change::Wallpaper => return crate::wallpaper::current(),
        Change::Animations => {
            let size = size_of_u32::<ANIMATIONINFO>();
            let info = ANIMATIONINFO {
                cbSize: size,
                ..Default::default()
            };
            Value::Number(get(SPI_GETANIMATION, size, info)?.iMinAnimate as u32)
        }
        Change::FocusFollowsMouse => {
            Value::Number(get(SPI_GETACTIVEWINDOWTRACKING, 0, BOOL(0))?.0 as u32)
        }
        Change::EdgeArrange => Value::Number(get(SPI_GETWINARRANGING, 0, BOOL(0))?.0 as u32),
        Change::MouseAcceleration => Value::Numbers(
            get(SPI_GETMOUSE, 0, [0i32; 3])?
                .iter()
                .map(|&n| n as u32)
                .collect(),
        ),
        Change::StickyKeysPrompt => Value::Number(sticky_keys()?.dwFlags.0),
        Change::FilterKeysPrompt => Value::Number(filter_keys()?.dwFlags),
        _ => return Err("Unknown setting".into()),
    })
}

pub fn write(change: Change, value: &Value) -> Result<()> {
    if change == Change::Wallpaper {
        return crate::wallpaper::restore(value);
    }
    if change == Change::ClassicMenu {
        write_classic_menu(value)?;
    } else if HOOK_CHANGES.contains(&change) {
        match value {
            Value::Absent => crate::keys::set_feature(change, false),
            Value::Number(1) => crate::keys::set_feature(change, true),
            _ => return Err("Invalid value for a key change".into()),
        }
    } else if let Some(name) = advanced_name(change) {
        write_registry(change, name, value)?;
    } else {
        write_system_setting(change, value)?;
    }
    if read(change)? != *value {
        return Err("Windows did not retain the change".into());
    }
    Ok(())
}

fn write_system_setting(change: Change, value: &Value) -> Result<()> {
    match (change, value) {
        (Change::Animations, Value::Number(n @ 0..=1)) => {
            let size = size_of_u32::<ANIMATIONINFO>();
            let info = ANIMATIONINFO {
                cbSize: size,
                iMinAnimate: *n as i32,
            };
            set(SPI_SETANIMATION, size, info)?
        }
        (Change::FocusFollowsMouse, _) => set_switch(SPI_SETACTIVEWINDOWTRACKING, value)?,
        (Change::EdgeArrange, _) => set_switch(SPI_SETWINARRANGING, value)?,
        (Change::MouseAcceleration, Value::Numbers(numbers)) if numbers.len() == 3 => {
            let mut mouse = [0i32; 3];
            for (slot, &n) in mouse.iter_mut().zip(numbers) {
                *slot = i32::try_from(n)?;
            }
            set(SPI_SETMOUSE, 0, mouse)?
        }
        (Change::StickyKeysPrompt, Value::Number(flags)) => {
            let keys = STICKYKEYS {
                dwFlags: STICKYKEYS_FLAGS(*flags),
                ..sticky_keys()?
            };
            set(SPI_SETSTICKYKEYS, keys.cbSize, keys)?
        }
        (Change::FilterKeysPrompt, Value::Number(flags)) => {
            let keys = FILTERKEYS {
                dwFlags: *flags,
                ..filter_keys()?
            };
            set(SPI_SETFILTERKEYS, keys.cbSize, keys)?
        }
        _ => return Err("Invalid value for this setting".into()),
    }
    Ok(())
}

pub fn message_duration_ms() -> Result<u32> {
    let seconds: u32 = get(SPI_GETMESSAGEDURATION, 0, 0u32)?;
    Ok(seconds.saturating_mul(1000))
}
