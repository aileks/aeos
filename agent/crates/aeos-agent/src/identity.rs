use crate::Result;
use std::{
    fs,
    path::Path,
    time::{Duration, UNIX_EPOCH},
};
use windows::{
    Win32::{
        Foundation::*,
        Security::{
            Authentication::Identity::{LsaFreeReturnBuffer, LsaGetLogonSessionData},
            Authorization::ConvertSidToStringSidW,
            *,
        },
        System::{
            Pipes::ImpersonateNamedPipeClient, RemoteDesktop::ProcessIdToSessionId, Threading::*,
        },
        UI::{Shell::IsUserAnAdmin, WindowsAndMessaging::GetWindowThreadProcessId},
    },
    core::{HSTRING, PWSTR},
};

pub struct Owned(pub(crate) HANDLE);
// Windows handles work from any thread.
unsafe impl Send for Owned {}
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub(crate) fn open_process(pid: u32) -> Result<Owned> {
    Ok(Owned(unsafe {
        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)?
    }))
}

pub(crate) fn session(pid: u32) -> Result<u32> {
    let mut id = 0;
    unsafe { ProcessIdToSessionId(pid, &mut id)? };
    Ok(id)
}

pub(crate) fn is_same_file(a: &Path, b: &Path) -> bool {
    fs::canonicalize(a).is_ok_and(|a| fs::canonicalize(b).is_ok_and(|b| a == b))
}

/// Whether setup, an uninstall, or a rollback is working on the installation.
pub(crate) fn maintenance_is_running() -> bool {
    // setup.ps1 creates this mutex.
    let recovery = sid().map(|sid| HSTRING::from(format!(r"Global\AeosRecovery-{sid}")));
    setup_is_running() || recovery.is_ok_and(|name| mutex_exists(&name))
}

/// A checked process. Its handle keeps the process ID from being reused.
pub(crate) struct Process {
    pid: u32,
    process: Owned,
}

impl Process {
    pub fn id(&self) -> u32 {
        self.pid
    }

    /// Checks the program, account, and session.
    pub fn open(pid: u32, program: &Path) -> Result<Self> {
        let process = Self::already_checked(pid)?;
        let path = executable(process.process.0)?;
        if account(process.process.0)? != sid()? || session(pid)? != session(std::process::id())? {
            return Err("Unexpected account or session".into());
        }
        if !is_same_file(Path::new(&path), program) {
            return Err(format!("Unexpected program: {path}").into());
        }
        Ok(process)
    }

    /// The caller must hold another handle to the process it checked.
    pub fn already_checked(pid: u32) -> Result<Self> {
        let access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
        let process = Owned(unsafe { OpenProcess(access, false, pid)? });
        Ok(Self { pid, process })
    }

    pub fn handle(&self) -> HANDLE {
        self.process.0
    }

    pub fn wait(&self) {
        unsafe { WaitForSingleObject(self.process.0, INFINITE) };
    }

    pub fn exits_within(&self, limit: Duration) -> bool {
        unsafe { WaitForSingleObject(self.process.0, limit.as_millis() as u32) == WAIT_OBJECT_0 }
    }

    /// Nothing while the process runs.
    pub fn exit_code(&self) -> Option<u32> {
        let mut code = 0;
        unsafe {
            if WaitForSingleObject(self.process.0, 0) != WAIT_OBJECT_0 {
                return None;
            }
            GetExitCodeProcess(self.process.0, &mut code).ok()?;
        }
        Some(code)
    }

    /// Bytes this process has written to files so far.
    pub fn written(&self) -> Result<u64> {
        let mut counters = IO_COUNTERS::default();
        unsafe { GetProcessIoCounters(self.process.0, &mut counters)? };
        Ok(counters.WriteTransferCount)
    }

    pub fn is_running(&self) -> bool {
        self.exit_code().is_none()
    }

    /// Ends only this process, and waits until it's gone.
    pub fn end(&self) -> Result<()> {
        const EXIT_WAIT_MS: u32 = 5000;
        if !self.is_running() {
            return Ok(());
        }
        unsafe {
            let process = Owned(OpenProcess(
                PROCESS_TERMINATE | PROCESS_SYNCHRONIZE,
                false,
                self.pid,
            )?);
            TerminateProcess(process.0, 1)?;
            if WaitForSingleObject(process.0, EXIT_WAIT_MS) != WAIT_OBJECT_0 {
                return Err("The process didn't end".into());
            }
        }
        Ok(())
    }
}

fn process_token(process: HANDLE) -> Result<Owned> {
    let mut token = HANDLE::default();
    unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token)? };
    Ok(Owned(token))
}

pub fn elevated() -> bool {
    unsafe { IsUserAnAdmin().as_bool() }
}

/// Gives up administrator rights on this thread for good. From then on, it can only do what any program
/// the user runs can do.
pub fn give_up_elevation() -> Result<()> {
    // From WinNT.h.
    const SE_GROUP_INTEGRITY: u32 = 0x20;
    let mut own = HANDLE::default();
    let mut limited = HANDLE::default();
    let mut sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
    let mut length = sid.len() as u32;
    let medium = PSID(sid.as_mut_ptr().cast());
    unsafe {
        // The new token's handle gets the same access.
        let access = TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ADJUST_DEFAULT | TOKEN_ASSIGN_PRIMARY;
        OpenProcessToken(GetCurrentProcess(), access, &mut own)?;
        let own = Owned(own);
        CreateRestrictedToken(own.0, LUA_TOKEN, None, None, None, &mut limited)?;
        let limited = Owned(limited);
        CreateWellKnownSid(WinMediumLabelSid, None, Some(medium), &mut length)?;
        let label = TOKEN_MANDATORY_LABEL {
            Label: SID_AND_ATTRIBUTES {
                Sid: medium,
                Attributes: SE_GROUP_INTEGRITY,
            },
        };
        SetTokenInformation(
            limited.0,
            TokenIntegrityLevel,
            (&raw const label).cast(),
            size_of::<TOKEN_MANDATORY_LABEL>() as u32 + length,
        )?;
        ImpersonateLoggedOnUser(limited.0)?;
    }
    if elevated() {
        return Err("Couldn't give up administrator rights".into());
    }
    Ok(())
}

pub fn single_instance() -> Result<Owned> {
    let name = HSTRING::from(format!(r"Global\Aeos-{}", sid()?));
    unsafe {
        let handle = Owned(CreateMutexW(None, false, &name)?);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Err("Agent already running".into());
        }
        Ok(handle)
    }
}

/// aeos.iss creates this mutex.
pub fn setup_is_running() -> bool {
    mutex_exists(&HSTRING::from("AeosSetup"))
}

fn mutex_exists(name: &HSTRING) -> bool {
    match unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, name) } {
        Ok(mutex) => {
            drop(Owned(mutex));
            true
        }
        // Any other error means it exists but belongs to an elevated process.
        Err(error) => error.code() != ERROR_FILE_NOT_FOUND.to_hresult(),
    }
}

pub fn sid() -> Result<String> {
    account(unsafe { GetCurrentProcess() })
}

/// Sign-in time stays the same when Task Scheduler restarts the agent.
pub fn logon_time() -> Result<i64> {
    unsafe {
        let token = process_token(GetCurrentProcess())?;
        let mut stats = TOKEN_STATISTICS::default();
        let mut size = 0;
        GetTokenInformation(
            token.0,
            TokenStatistics,
            Some((&raw mut stats).cast()),
            size_of::<TOKEN_STATISTICS>() as u32,
            &mut size,
        )?;
        let mut session = std::ptr::null_mut();
        LsaGetLogonSessionData(&stats.AuthenticationId, &mut session).ok()?;
        let time = session.as_ref().ok_or("Missing logon session")?.LogonTime;
        LsaFreeReturnBuffer(session.cast()).ok()?;
        Ok(time)
    }
}

pub fn check_client(pid: u32) -> Result<()> {
    let process = open_process(pid)?;
    if account(process.0)? != sid()? {
        return Err("Wrong account".into());
    }
    Ok(())
}

/// Whether the program at the other end of a pipe runs as administrator. Read a request from it first.
/// Its process ID can't tell, because Windows can give the ID to another program meanwhile.
pub fn is_client_elevated(pipe: HANDLE) -> Result<bool> {
    let mut handle = HANDLE::default();
    let opened = unsafe {
        ImpersonateNamedPipeClient(pipe)?;
        let opened = OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, true, &mut handle);
        RevertToSelf().expect("stop acting as the client");
        opened
    };
    opened?;
    let token = Owned(handle);
    let mut level = SECURITY_IMPERSONATION_LEVEL::default();
    let mut elevation = TOKEN_ELEVATION::default();
    let mut size = 0;
    unsafe {
        GetTokenInformation(
            token.0,
            TokenImpersonationLevel,
            Some((&raw mut level).cast()),
            size_of::<SECURITY_IMPERSONATION_LEVEL>() as u32,
            &mut size,
        )?;
        GetTokenInformation(
            token.0,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        )?;
    }
    // Any program can get a copy of the user's administrator token that only identifies them.
    Ok(level.0 >= SecurityImpersonation.0 && elevation.TokenIsElevated != 0)
}

/// Start time of a process in 100 ns steps since 1601.
pub fn started(pid: u32) -> Result<u64> {
    let process = open_process(pid)?;
    let mut times = [FILETIME::default(); 4];
    let [created, exited, kernel, user] = &mut times;
    unsafe { GetProcessTimes(process.0, created, exited, kernel, user)? };
    Ok((u64::from(times[0].dwHighDateTime) << 32) | u64::from(times[0].dwLowDateTime))
}

pub fn uptime(pid: u32) -> Result<Duration> {
    const FROM_1601_TO_1970: u64 = 11_644_473_600 * 10_000_000;
    let since_1970 = started(pid)?.saturating_sub(FROM_1601_TO_1970);
    Ok((UNIX_EPOCH + Duration::from_nanos(since_1970 * 100)).elapsed()?)
}

pub fn image_path(pid: u32) -> Result<String> {
    let process = open_process(pid)?;
    executable(process.0)
}

pub(crate) fn executable(process: HANDLE) -> Result<String> {
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )?;
    }
    Ok(String::from_utf16_lossy(&buffer[..length as usize]))
}

pub fn is_waku(window: HWND) -> bool {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    image_path(pid).is_ok_and(|path| path.to_ascii_lowercase().ends_with(r"\waku.exe"))
}

pub(crate) fn account(process: HANDLE) -> Result<String> {
    unsafe {
        let token = process_token(process)?;
        let mut needed = 0;
        let _ = GetTokenInformation(token.0, TokenUser, None, 0, &mut needed);
        let mut storage = vec![0usize; (needed as usize).div_ceil(size_of::<usize>())];
        let user = storage.as_mut_ptr().cast::<TOKEN_USER>();
        GetTokenInformation(token.0, TokenUser, Some(user.cast()), needed, &mut needed)?;
        sid_string((*user).User.Sid)
    }
}

pub unsafe fn sid_string(sid: PSID) -> Result<String> {
    unsafe {
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(sid, &mut text)?;
        let result = text.to_string();
        LocalFree(Some(HLOCAL(text.0.cast())));
        Ok(result?)
    }
}
