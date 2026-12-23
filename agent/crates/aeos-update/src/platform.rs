use crate::Error;
use std::{
    env, io,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr,
    time::Duration,
};
use windows::{
    Win32::{
        Foundation::{
            CloseHandle, ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_INSUFFICIENT_BUFFER, HANDLE,
            WAIT_TIMEOUT,
        },
        Security::{
            Authentication::Identity::{LsaFreeReturnBuffer, LsaGetLogonSessionData},
            GetTokenInformation, TOKEN_QUERY, TOKEN_STATISTICS, TokenStatistics,
        },
        Storage::Packaging::Appx::GetPackagesByPackageFamily,
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
            Threading::{
                GetCurrentProcess, OpenMutexW, OpenProcessToken, SYNCHRONIZATION_SYNCHRONIZE,
                WaitForSingleObject,
            },
        },
        UI::{
            Shell::{
                SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
            },
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{PCWSTR, PWSTR, w},
};

const WAKU_FAMILY: PCWSTR = w!("JanDeDobbeleer.Waku_96v55e8n804z4");
/// The user already confirmed, and the shell explains failures afterward.
const SETUP_ARGUMENTS: PCWSTR = w!("/SILENT /SUPPRESSMSGBOXES /NORESTART");

pub(crate) fn local_app_data() -> io::Result<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("LOCALAPPDATA isn't set"))
}

/// When the user signed in to Windows, which tells one sign-in from the next. Locking doesn't change it.
pub(crate) fn signed_in() -> Option<u64> {
    let mut token = HANDLE::default();
    let mut statistics = TOKEN_STATISTICS::default();
    let mut length = 0;
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let result = GetTokenInformation(
            token,
            TokenStatistics,
            Some((&raw mut statistics).cast()),
            size_of::<TOKEN_STATISTICS>() as u32,
            &mut length,
        );
        let _ = CloseHandle(token);
        result.ok()?;
        let mut session = ptr::null_mut();
        LsaGetLogonSessionData(&statistics.AuthenticationId, &mut session)
            .ok()
            .ok()?;
        let time = (*session).LogonTime;
        let _ = LsaFreeReturnBuffer(session.cast());
        // From 100-nanosecond units.
        u64::try_from(time / 10_000_000).ok()
    }
}

/// aeos.iss creates this mutex.
pub(crate) fn setup_is_running() -> bool {
    match unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!("AeosSetup")) } {
        Ok(mutex) => {
            let _ = unsafe { CloseHandle(mutex) };
            true
        }
        // Any other error means it exists but belongs to an elevated process.
        Err(error) => error.code() != ERROR_FILE_NOT_FOUND.to_hresult(),
    }
}

/// Whether the process ended within `limit`. A failed wait counts as ended.
pub(crate) fn has_ended(process: &OwnedHandle, limit: Duration) -> bool {
    let process = HANDLE(process.as_raw_handle());
    unsafe { WaitForSingleObject(process, limit.as_millis() as u32) != WAIT_TIMEOUT }
}

/// Version of waku installed for this account, without the last part Windows adds.
pub(crate) fn waku_version() -> Option<String> {
    let (mut count, mut length) = (0, 0);
    let size =
        unsafe { GetPackagesByPackageFamily(WAKU_FAMILY, &mut count, None, &mut length, None) };
    if size != ERROR_INSUFFICIENT_BUFFER || count == 0 {
        return None;
    }
    let mut names = vec![PWSTR::null(); count as usize];
    let mut buffer = vec![0; length as usize];
    let found = unsafe {
        GetPackagesByPackageFamily(
            WAKU_FAMILY,
            &mut count,
            Some(names.as_mut_ptr()),
            &mut length,
            Some(PWSTR(buffer.as_mut_ptr())),
        )
    };
    found.ok().ok()?;
    // JanDeDobbeleer.Waku_0.13.4.0_x64__96v55e8n804z4
    let name = unsafe { names.first()?.to_string() }.ok()?;
    let version = name.split('_').nth(1)?;
    Some(version.strip_suffix(".0")?.to_owned())
}

/// Starts setup after Windows asks the user for administrator rights. Returns its process, if Windows
/// provides one.
pub(crate) fn start_setup(installer: &Path) -> Result<Option<OwnedHandle>, Error> {
    let file: Vec<u16> = installer.as_os_str().encode_wide().chain([0]).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: SETUP_ARGUMENTS,
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // The shell can use COM to start a program.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    match unsafe { ShellExecuteExW(&mut info) } {
        Err(error) if error.code() == ERROR_CANCELLED.to_hresult() => Err(Error::Canceled),
        Err(error) => Err(Error::Io(error.into())),
        Ok(()) if info.hProcess.is_invalid() => Ok(None),
        Ok(()) => Ok(Some(unsafe {
            OwnedHandle::from_raw_handle(info.hProcess.0)
        })),
    }
}
