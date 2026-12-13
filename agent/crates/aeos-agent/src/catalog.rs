use crate::Result;
use aeos_agent_core::{Change, Value};
use windows::Win32::{Foundation::ERROR_FILE_NOT_FOUND, UI::WindowsAndMessaging::*};
use windows_registry::CURRENT_USER;

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";

fn name(change: Change) -> &'static str {
    match change {
        Change::SnapFlyout => "EnableSnapAssistFlyout",
        Change::SnapBar => "EnableSnapBar",
        Change::SnapAssist => "SnapAssist",
        Change::Shortcuts => "DisabledHotkeys",
        Change::Animations | Change::Wallpaper => unreachable!(),
    }
}

pub fn read(change: Change) -> Result<Value> {
    if change == Change::Wallpaper {
        return crate::wallpaper::current();
    }
    if change == Change::Animations {
        let mut info = ANIMATIONINFO {
            cbSize: size_of::<ANIMATIONINFO>() as u32,
            ..Default::default()
        };
        unsafe {
            SystemParametersInfoW(
                SPI_GETANIMATION,
                info.cbSize,
                Some((&raw mut info).cast()),
                Default::default(),
            )?;
        }
        return Ok(Value::Number(info.iMinAnimate as u32));
    }
    let key = CURRENT_USER.open(ADVANCED)?;
    let value = if change == Change::Shortcuts {
        key.get_string(name(change)).map(Value::Text)
    } else {
        key.get_u32(name(change)).map(Value::Number)
    };
    match value {
        Ok(v) => Ok(v),
        Err(e) if e.code() == ERROR_FILE_NOT_FOUND.to_hresult() => Ok(Value::Absent),
        Err(e) => Err(e.into()),
    }
}

pub fn write(change: Change, value: &Value) -> Result<()> {
    if change == Change::Wallpaper {
        return crate::wallpaper::restore(value);
    }
    if change == Change::Animations {
        let Value::Number(n @ 0..=1) = value else {
            return Err("Invalid animation value".into());
        };
        let mut info = ANIMATIONINFO {
            cbSize: size_of::<ANIMATIONINFO>() as u32,
            iMinAnimate: *n as i32,
        };
        unsafe {
            SystemParametersInfoW(
                SPI_SETANIMATION,
                info.cbSize,
                Some((&raw mut info).cast()),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )?;
        }
    } else {
        let key = CURRENT_USER.options().read().write().open(ADVANCED)?;
        match value {
            Value::Absent => key.remove_value(name(change))?,
            Value::Number(n) if change != Change::Shortcuts => key.set_u32(name(change), *n)?,
            Value::Text(s) if change == Change::Shortcuts => key.set_string(name(change), s)?,
            _ => return Err("Unexpected registry value type".into()),
        }
    }
    if read(change)? != *value {
        return Err("Windows did not retain the change".into());
    }
    Ok(())
}

pub fn message_duration_ms() -> Result<u32> {
    let mut seconds = 0u32;
    unsafe {
        SystemParametersInfoW(
            SPI_GETMESSAGEDURATION,
            0,
            Some((&raw mut seconds).cast()),
            Default::default(),
        )?;
    }
    Ok(seconds.saturating_mul(1000))
}
