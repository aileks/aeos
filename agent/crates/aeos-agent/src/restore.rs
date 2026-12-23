use crate::{Result, wmi};
use aeos_agent_core::Change;
use std::sync::OnceLock;
use windows::{
    Win32::{
        Foundation::ERROR_SERVICE_DISABLED,
        System::{
            Restore::*, SystemInformation::GetSystemWindowsDirectoryW, Variant::VARIANT, Wmi::*,
        },
    },
    core::{BSTR, HRESULT, w},
};

static RESTORED: OnceLock<()> = OnceLock::new();

/// Settings offers to turn it on when a reply holds this text. Keep it in sync with WindowsStatus.qml.
const PROTECTION_OFF: &str = "System Protection is off. Turn it on and try again.";

pub fn before_change(change: Change) -> Result<()> {
    let machine_wide = change.affects_all_accounts();
    if !machine_wide || RESTORED.get().is_some() {
        return Ok(());
    }
    let mut point = RESTOREPOINTINFOW {
        dwEventType: BEGIN_SYSTEM_CHANGE,
        dwRestorePtType: MODIFY_SETTINGS,
        ..Default::default()
    };
    let description: Vec<u16> = "Aeos Windows settings".encode_utf16().collect();
    let mut buffer = [0; 256];
    buffer[..description.len()].copy_from_slice(&description);
    point.szDescription = buffer;
    let mut status = STATEMGRSTATUS::default();
    unsafe {
        if !SRSetRestorePointW(&point, &mut status).as_bool() || status.llSequenceNumber == 0 {
            // The struct is packed, so its fields can't be borrowed.
            let error = status.nStatus;
            if error == ERROR_SERVICE_DISABLED {
                return Err(PROTECTION_OFF.into());
            }
            return Err(format!("Could not create a restore point (error {})", error.0).into());
        }
        point.llSequenceNumber = status.llSequenceNumber;
        point.dwEventType = END_SYSTEM_CHANGE;
        SRSetRestorePointW(&point, &mut status).ok()?;
    }
    RESTORED.set(()).ok();
    Ok(())
}

/// Such as `C:\Windows`. Not from the environment, which the user's programs can change.
pub fn windows_folder() -> Result<String> {
    let mut folder = [0; 260];
    let length = unsafe { GetSystemWindowsDirectoryW(Some(&mut folder)) } as usize;
    if !(3..=folder.len()).contains(&length) {
        return Err("Could not find the Windows folder".into());
    }
    Ok(String::from_utf16(&folder[..length])?)
}

/// Turns on System Protection for the Windows drive, as the user asked. Nothing turns it off again,
/// because that deletes every restore point.
pub fn enable_protection() -> Result<()> {
    let mut drive = windows_folder()?;
    drive.truncate(3);
    let missing = "System Restore is not available";
    let result = unsafe {
        let services = wmi::connect(r"ROOT\DEFAULT")?;
        let class_name = BSTR::from("SystemRestore");
        let mut class = None;
        services.GetObject(
            &class_name,
            WBEM_GENERIC_FLAG_TYPE(0),
            None,
            Some(&mut class),
            None,
        )?;
        let mut parameters = None;
        class
            .ok_or(missing)?
            .GetMethod(w!("Enable"), 0, &mut parameters, std::ptr::null_mut())?;
        let input = parameters.ok_or(missing)?.SpawnInstance(0)?;
        input.Put(w!("Drive"), 0, &VARIANT::from(drive.as_str()), 0)?;
        input.Put(w!("WaitTillEnabled"), 0, &VARIANT::from(true), 0)?;
        let mut output = None;
        services.ExecMethod(
            &class_name,
            &BSTR::from("Enable"),
            WBEM_GENERIC_FLAG_TYPE(0),
            None,
            &input,
            Some(&mut output),
            None,
        )?;
        let mut value = VARIANT::default();
        output
            .ok_or(missing)?
            .Get(w!("ReturnValue"), 0, &mut value, None, None)?;
        i32::try_from(&value)?
    };
    HRESULT(result)
        .ok()
        .map_err(|e| format!("Could not turn on System Protection: {e}").into())
}
