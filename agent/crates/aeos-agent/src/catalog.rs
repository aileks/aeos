use crate::Result;
use aeos_agent_core::{
    Change, HOOK_CHANGES, Value,
    debloat::{self, Hive, RegistryValue},
    theme,
};
use std::{
    ffi::c_void,
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, LPARAM, WPARAM},
        UI::{
            Accessibility::{FILTERKEYS, STICKYKEYS, STICKYKEYS_FLAGS},
            WindowsAndMessaging::*,
        },
    },
    core::{BOOL, w},
};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE, Type};

const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const SAVE: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS =
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(SPIF_UPDATEINIFILE.0 | SPIF_SENDCHANGE.0);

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

fn set<T>(action: SYSTEM_PARAMETERS_INFO_ACTION, size: u32, mut value: T) -> Result<()> {
    unsafe { SystemParametersInfoW(action, size, Some((&raw mut value).cast()), SAVE)? };
    Ok(())
}

/// Writes an on/off setting SystemParametersInfo takes as pvParam itself.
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
    Ok(optional(value)?.unwrap_or(Value::Absent))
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

/// Windows 11 shows the full classic context menu while this COM class has an empty InprocServer32
/// default value.
const CLASSIC_MENU: &str = r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
const CLASSIC_MENU_SERVER: &str =
    r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";

pub(crate) fn is_not_found(error: &windows::core::Error) -> bool {
    error.code() == ERROR_FILE_NOT_FOUND.to_hresult()
}

pub(crate) fn optional<T>(result: windows::core::Result<T>) -> Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if is_not_found(&error) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn remove_if_present(hive: &Key, path: &str, name: &str) -> Result<()> {
    optional(
        hive.options()
            .read()
            .write()
            .open(path)
            .and_then(|key| key.remove_value(name)),
    )?;
    Ok(())
}

/// Absent: no key. Number(0): a key without a default value. Number(1): the empty default
/// value Aeos writes. Text: any other default value.
fn read_classic_menu() -> Result<Value> {
    let Some(key) = optional(CURRENT_USER.open(CLASSIC_MENU_SERVER))? else {
        return Ok(Value::Absent);
    };
    Ok(match optional(key.get_string(""))? {
        Some(text) if text.is_empty() => Value::Number(1),
        Some(text) => Value::Text(text),
        None => Value::Number(0),
    })
}

fn write_classic_menu(value: &Value) -> Result<()> {
    write_classic_menu_at(CLASSIC_MENU, CLASSIC_MENU_SERVER, value)
}

fn is_empty(key: &Key) -> Result<bool> {
    Ok(key.keys()?.next().is_none() && key.values()?.next().is_none())
}

/// Removes `path` only if it holds no values or subkeys. Returns whether it is gone.
fn remove_if_empty(path: &str) -> Result<bool> {
    let empty = match optional(CURRENT_USER.open(path))? {
        Some(key) => is_empty(&key)?,
        None => return Ok(true),
    };
    if empty {
        CURRENT_USER.remove_tree(path)?;
    }
    Ok(empty)
}

fn write_classic_menu_at(class: &str, server: &str, value: &Value) -> Result<()> {
    match value {
        Value::Number(1) => CURRENT_USER.create(server)?.set_string("", "")?,
        Value::Text(text) => CURRENT_USER.create(server)?.set_string("", text)?,
        Value::Number(0) => CURRENT_USER
            .options()
            .read()
            .write()
            .open(server)?
            .remove_value("")?,
        Value::Absent => {
            // Other software may have added values beside Aeos's default value, so keep the keys
            // unless they are empty.
            remove_if_present(CURRENT_USER, server, "")?;
            if remove_if_empty(server)? {
                remove_if_empty(class)?;
            }
        }
        _ => return Err("Invalid value for the context menu".into()),
    }
    Ok(())
}

fn hive(value: &RegistryValue) -> &'static Key {
    match value.hive {
        Hive::CurrentUser => CURRENT_USER,
        Hive::LocalMachine => LOCAL_MACHINE,
    }
}

fn read_dwords(values: &[RegistryValue]) -> Result<Value> {
    let mut dwords = Vec::with_capacity(values.len());
    for value in values {
        let found = hive(value)
            .open(value.key)
            .and_then(|key| key.get_u32(value.name));
        dwords.push(optional(found)?);
    }
    Ok(Value::Dwords { dwords })
}

fn write_dwords(values: &[RegistryValue], value: &Value) -> Result<()> {
    let Value::Dwords { dwords } = value else {
        return Err("Invalid value for a policy".into());
    };
    if dwords.len() != values.len() {
        return Err("Invalid value for a policy".into());
    }
    for (registry, dword) in values.iter().zip(dwords) {
        match dword {
            Some(n) => hive(registry)
                .create(registry.key)?
                .set_u32(registry.name, *n)?,
            None => remove_if_present(hive(registry), registry.key, registry.name)?,
        }
    }
    Ok(())
}

/// Whether Windows picks the accent color from the wallpaper.
pub fn automatic_accent() -> Result<Option<u32>> {
    let Value::Dwords { dwords } = read_dwords(&theme::ACCENT_VALUES[theme::AUTOMATIC..])? else {
        unreachable!()
    };
    Ok(dwords[0])
}

fn read_accent() -> Result<Value> {
    let palette = optional(
        CURRENT_USER
            .open(theme::PALETTE_KEY)
            .and_then(|key| key.get_bytes(theme::PALETTE_NAME)),
    )?
    .unwrap_or_default();
    let Value::Dwords { dwords } = read_dwords(&theme::ACCENT_VALUES)? else {
        unreachable!()
    };
    Ok(Value::Accent { palette, dwords })
}

fn write_accent(value: &Value) -> Result<()> {
    let Value::Accent { palette, dwords } = value else {
        return Err("Invalid value for the accent color".into());
    };
    if palette.is_empty() {
        remove_if_present(CURRENT_USER, theme::PALETTE_KEY, theme::PALETTE_NAME)?;
    } else {
        CURRENT_USER.create(theme::PALETTE_KEY)?.set_bytes(
            theme::PALETTE_NAME,
            Type::Bytes,
            palette,
        )?;
    }
    write_dwords(
        &theme::ACCENT_VALUES,
        &Value::Dwords {
            dwords: dwords.clone(),
        },
    )
}

/// Undocumented broadcast that makes Explorer and apps redraw on build 26300.
fn broadcast_colors() {
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w!("ImmersiveColorSet").as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            1000,
            None,
        );
    }
}

/// How long the accent color must stay the same after a switch between light and dark mode.
const ACCENT_SETTLES: Duration = Duration::from_millis(500);
const ACCENT_WAIT: Duration = Duration::from_secs(3);

/// Windows can still update its colors after a switch between light and dark mode, and an accent color
/// written meanwhile could get lost. The accent change always comes after the mode, so the mode waits here.
fn wait_for_accent() -> Result<()> {
    let before = read_accent()?;
    let after = wait_until_settled(before.clone(), ACCENT_SETTLES, ACCENT_WAIT, read_accent)?;
    if after != before {
        crate::log::basic(format!(
            "Windows changed the accent color with the mode, from {before:?} to {after:?}"
        ));
    }
    Ok(())
}

/// Returns the value once it has stayed the same for `settles`, or the last one after `wait`.
fn wait_until_settled(
    mut last: Value,
    settles: Duration,
    wait: Duration,
    read: impl Fn() -> Result<Value>,
) -> Result<Value> {
    let deadline = Instant::now() + wait;
    let mut since = Instant::now();
    while since.elapsed() < settles && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
        let current = read()?;
        if current != last {
            last = current;
            since = Instant::now();
        }
    }
    Ok(last)
}

fn read_onedrive_startup() -> Result<Value> {
    let found = CURRENT_USER
        .open(debloat::ONEDRIVE_STARTUP_KEY)
        .and_then(|key| key.get_bytes(debloat::ONEDRIVE_STARTUP_NAME));
    Ok(optional(found)?.map_or(Value::Absent, |bytes| Value::Bytes { bytes }))
}

fn write_onedrive_startup(value: &Value) -> Result<()> {
    let name = debloat::ONEDRIVE_STARTUP_NAME;
    match value {
        Value::Bytes { bytes } => CURRENT_USER
            .create(debloat::ONEDRIVE_STARTUP_KEY)?
            .set_bytes(name, Type::Bytes, bytes)?,
        Value::Absent => CURRENT_USER
            .options()
            .read()
            .write()
            .open(debloat::ONEDRIVE_STARTUP_KEY)?
            .remove_value(name)?,
        _ => return Err("Invalid value for OneDrive's startup entry".into()),
    }
    Ok(())
}

pub fn read(change: Change) -> Result<Value> {
    match change {
        Change::SignInBackground => return crate::sign_in::background(),
        Change::AutomaticSignIn => return crate::sign_in::current(),
        Change::WindowsMode => return read_dwords(&theme::MODE),
        Change::AccentColor => return read_accent(),
        Change::FocusBorder | Change::ThemedTitleBars | Change::SquareCorners => {
            return Ok(crate::frames::read(change));
        }
        Change::AllDesktopsWallpaper => return crate::wallpaper::current_synced(),
        Change::LockScreen => return crate::lock_screen::current(),
        _ => (),
    }
    let values = debloat::registry_values(change);
    if !values.is_empty() {
        return read_dwords(values);
    }
    if let Some(family) = debloat::package_family(change) {
        let installed = crate::packages::installed(family)?.is_some();
        return Ok(if installed {
            Value::Number(1)
        } else {
            Value::Absent
        });
    }
    if change == Change::OneDriveStartup {
        return read_onedrive_startup();
    }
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
        // A pause is Aeos's own, so it reports the value the pause ends with.
        Change::FocusFollowsMouse if crate::active_tracking::is_paused() => Value::Number(1),
        Change::FocusFollowsMouse => {
            Value::Number(get(SPI_GETACTIVEWINDOWTRACKING, 0, BOOL(0))?.0 as u32)
        }
        Change::FocusRaise => Value::Number(get(SPI_GETACTIVEWNDTRKZORDER, 0, BOOL(0))?.0 as u32),
        Change::FocusDelay => Value::Number(get(SPI_GETACTIVEWNDTRKTIMEOUT, 0, 0u32)?),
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
    match change {
        Change::AutomaticSignIn => {
            return Err("Use Settings > Windows to set up automatic sign-in".into());
        }
        Change::Wallpaper | Change::AllDesktopsWallpaper => {
            return crate::wallpaper::restore(value);
        }
        Change::LockScreen => return crate::lock_screen::restore(value),
        _ => (),
    }
    let values = debloat::registry_values(change);
    if change == Change::SignInBackground {
        crate::sign_in::set_background(value)?;
    } else if change == Change::WindowsMode {
        let is_switch = read(change)? != *value;
        write_dwords(&theme::MODE, value)?;
        broadcast_colors();
        if is_switch {
            // The mode has changed by now, whatever happens to the accent color.
            let _ = wait_for_accent();
        }
    } else if change == Change::AccentColor {
        write_accent(value)?;
    } else if matches!(
        change,
        Change::FocusBorder | Change::ThemedTitleBars | Change::SquareCorners
    ) {
        crate::frames::write(change, value)?;
    } else if !values.is_empty() {
        write_dwords(values, value)?;
    } else if let Some(family) = debloat::package_family(change) {
        match value {
            Value::Absent => crate::packages::remove(family)?,
            Value::Number(1) => crate::packages::register(family)?,
            _ => return Err("Invalid value for an app".into()),
        }
    } else if change == Change::OneDriveStartup {
        write_onedrive_startup(value)?;
    } else if change == Change::ClassicMenu {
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
    if matches!(change, Change::AccentColor | Change::Transparency) {
        broadcast_colors();
    }
    let retained = read(change)?;
    let kept = match change {
        Change::AccentColor => theme::same_accent(&retained, value),
        _ => retained == *value,
    };
    if !kept {
        if change == Change::AccentColor {
            crate::log::basic(format!("Windows kept {retained:?} instead of {value:?}"));
        }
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
        (Change::FocusFollowsMouse, _) => {
            crate::active_tracking::unpaused(|| set_switch(SPI_SETACTIVEWINDOWTRACKING, value))?
        }
        (Change::FocusRaise, _) => set_switch(SPI_SETACTIVEWNDTRKZORDER, value)?,
        (Change::FocusDelay, Value::Number(ms)) => unsafe {
            SystemParametersInfoW(
                SPI_SETACTIVEWNDTRKTIMEOUT,
                0,
                Some(*ms as usize as *mut c_void),
                SAVE,
            )?
        },
        (Change::EdgeArrange, Value::Number(n @ 0..=1)) => {
            // Docs put the value in pvParam. On build 26300, Windows kept 0 after setting pvParam
            // to 1, so the value goes in both.
            unsafe {
                SystemParametersInfoW(
                    SPI_SETWINARRANGING,
                    *n,
                    Some(*n as usize as *mut c_void),
                    SAVE,
                )?
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_over_once_the_value_stays_the_same() -> Result<()> {
        let started = Instant::now();
        let settles = Duration::from_millis(200);
        let wait = Duration::from_secs(5);
        let late = || {
            Ok(Value::Number(u32::from(
                started.elapsed() > Duration::from_millis(100),
            )))
        };
        let settled = wait_until_settled(Value::Number(0), settles, wait, late)?;
        assert_eq!(settled, Value::Number(1));
        assert!(started.elapsed() >= Duration::from_millis(300));

        let restless = || Ok(Value::Number(started.elapsed().as_millis() as u32));
        let started = Instant::now();
        wait_until_settled(Value::Number(0), wait, settles, restless)?;
        assert!(started.elapsed() < wait);
        Ok(())
    }

    #[test]
    fn restoring_the_menu_keeps_values_aeos_did_not_write() -> Result<()> {
        let root = format!(r"Software\aeos-test-{}", std::process::id());
        let class = format!(r"{root}\class");
        let server = format!(r"{class}\InprocServer32");
        write_classic_menu_at(&class, &server, &Value::Number(1))?;
        CURRENT_USER
            .create(&server)?
            .set_string("ThreadingModel", "Both")?;
        write_classic_menu_at(&class, &server, &Value::Absent)?;
        let key = CURRENT_USER.open(&server)?;
        assert_eq!(key.get_string("ThreadingModel")?, "Both");
        assert!(key.get_string("").is_err_and(|e| is_not_found(&e)));
        drop(key);

        CURRENT_USER
            .options()
            .read()
            .write()
            .open(&server)?
            .remove_value("ThreadingModel")?;
        write_classic_menu_at(&class, &server, &Value::Absent)?;
        assert!(CURRENT_USER.open(&class).is_err_and(|e| is_not_found(&e)));
        CURRENT_USER.remove_tree(&root)?;
        Ok(())
    }
}
