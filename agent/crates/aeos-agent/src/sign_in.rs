use crate::{Result, identity};
use aeos_agent_core::{Change, Entry, SignIn, Value};
use std::sync::Mutex;
use windows::{
    Win32::{
        Foundation::*,
        NetworkManagement::NetManagement::{
            NetApiBufferFree, NetUserGetInfo, USER_INFO_23, USER_INFO_24,
        },
        Security::{Authentication::Identity::*, Credentials::*, *},
        System::{
            Threading::GetCurrentThreadId,
            WindowsProgramming::{GetComputerNameW, GetUserNameW},
        },
        UI::WindowsAndMessaging::{
            CallNextHookEx, HCBT_ACTIVATE, HHOOK, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
            SWP_NOSIZE, SetWindowPos, SetWindowsHookExW, UnhookWindowsHookEx, WH_CBT,
        },
    },
    core::{HSTRING, PCWSTR, PWSTR, w},
};
use windows_registry::{Key, LOCAL_MACHINE};

const WINLOGON: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon";
const EXTERNAL: &str = "Automatic sign-in is already configured outside Aeos";
const LOCAL_ONLY: &str = "Local accounts only";
const BACKGROUND: &str = "HideLogonBackgroundImage";

fn background_path() -> Result<String> {
    Ok(format!(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\SystemProtectedUserData\{}\AnyoneRead\LockScreen",
        identity::sid()?
    ))
}

pub fn background() -> Result<Value> {
    let key = LOCAL_MACHINE.open(background_path()?)?;
    match key.get_u32(BACKGROUND) {
        Ok(n) => Ok(Value::Number(n)),
        Err(err) if err.code() == ERROR_FILE_NOT_FOUND.to_hresult() => Ok(Value::Absent),
        Err(err) => Err(err.into()),
    }
}

pub fn set_background(value: &Value) -> Result<()> {
    let key = LOCAL_MACHINE
        .options()
        .read()
        .write()
        .open(background_path()?)?;
    match value {
        Value::Number(n) => key.set_u32(BACKGROUND, *n)?,
        Value::Absent => key.remove_value(BACKGROUND)?,
        _ => return Err("Invalid sign-in background setting".into()),
    }
    Ok(())
}

fn supports_skip(edition: &str) -> bool {
    ["Professional", "Enterprise", "Education", "IoTEnterprise"]
        .iter()
        .any(|prefix| edition.starts_with(prefix))
}

pub fn unavailable(change: Change, recorded: bool) -> Option<&'static str> {
    if recorded {
        return None;
    }
    match change {
        Change::SkipLockScreen
            if !LOCAL_MACHINE
                .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
                .and_then(|key| key.get_string("EditionID"))
                .is_ok_and(|edition| supports_skip(&edition)) =>
        {
            Some("Unsupported edition")
        }
        Change::SignInBackground
            if background_path()
                .and_then(|path| Ok(LOCAL_MACHINE.options().read().write().open(path)?))
                .is_err() =>
        {
            Some("Unavailable")
        }
        Change::AutomaticSignIn if local_account().is_err() => Some(LOCAL_ONLY),
        Change::AutomaticSignIn if available_settings().is_err() => Some("Managed outside Aeos"),
        _ => None,
    }
}

fn optional<T>(value: windows::core::Result<T>) -> Result<Option<T>> {
    match value {
        Ok(value) => Ok(Some(value)),
        Err(err) if err.code() == ERROR_FILE_NOT_FOUND.to_hresult() => Ok(None),
        Err(err) => Err(err.into()),
    }
}

fn read_settings(key: &Key) -> Result<SignIn> {
    Ok(SignIn {
        enabled: optional(key.get_string("AutoAdminLogon"))?,
        username: optional(key.get_string("DefaultUserName"))?,
        domain: optional(key.get_string("DefaultDomainName"))?,
    })
}

pub fn current() -> Result<Value> {
    Ok(Value::SignIn {
        sign_in: read_settings(&LOCAL_MACHINE.open(WINLOGON)?)?,
    })
}

fn check_external(key: &Key) -> Result<()> {
    for name in ["DefaultPassword", "AutoLogonCount"] {
        if optional(key.get_type(name))?.is_some() {
            return Err(EXTERNAL.into());
        }
    }
    Ok(())
}

fn available_settings() -> Result<SignIn> {
    let key = LOCAL_MACHINE.open(WINLOGON)?;
    check_external(&key)?;
    let original = read_settings(&key)?;
    if !matches!(original.enabled.as_deref(), None | Some("0")) {
        return Err(EXTERNAL.into());
    }
    Ok(original)
}

fn local_account() -> Result<(String, String)> {
    let mut name = [0u16; 257];
    let mut computer = [0u16; 256];
    unsafe {
        let mut size = name.len() as u32;
        GetUserNameW(Some(PWSTR(name.as_mut_ptr())), &mut size)?;
        let username = PCWSTR(name.as_ptr()).to_string()?;
        size = computer.len() as u32;
        GetComputerNameW(Some(PWSTR(computer.as_mut_ptr())), &mut size)?;
        let domain = PCWSTR(computer.as_ptr()).to_string()?;
        let mut buffer = std::ptr::null_mut();
        if NetUserGetInfo(PCWSTR::null(), PCWSTR(name.as_ptr()), 24, &mut buffer) != 0
            || buffer.is_null()
        {
            return Err(LOCAL_ONLY.into());
        }
        let user = &*buffer.cast::<USER_INFO_24>();
        let local = !user.usri24_internet_identity.as_bool();
        NetApiBufferFree(Some(buffer.cast()));
        // Level 24 only supplies a SID for connected accounts.
        buffer = std::ptr::null_mut();
        if !local
            || NetUserGetInfo(PCWSTR::null(), PCWSTR(name.as_ptr()), 23, &mut buffer) != 0
            || buffer.is_null()
        {
            return Err(LOCAL_ONLY.into());
        }
        let sid = identity::sid_string((*buffer.cast::<USER_INFO_23>()).usri23_user_sid);
        NetApiBufferFree(Some(buffer.cast()));
        if sid? != identity::sid()? {
            return Err(LOCAL_ONLY.into());
        }
        Ok((username, domain))
    }
}

struct Policy(LSA_HANDLE);
impl Drop for Policy {
    fn drop(&mut self) {
        unsafe {
            let _ = LsaClose(self.0);
        }
    }
}

fn lsa_string(text: &[u16]) -> LSA_UNICODE_STRING {
    let length = size_of_val(text) as u16;
    LSA_UNICODE_STRING {
        Length: length,
        MaximumLength: length,
        Buffer: PWSTR(text.as_ptr().cast_mut()),
    }
}

impl Policy {
    fn open() -> Result<Self> {
        let mut handle = LSA_HANDLE::default();
        unsafe {
            LsaOpenPolicy(
                None,
                &LSA_OBJECT_ATTRIBUTES::default(),
                (POLICY_CREATE_SECRET | POLICY_GET_PRIVATE_INFORMATION) as u32,
                &mut handle,
            )
            .ok()?;
        }
        Ok(Self(handle))
    }

    /// Refuses to overwrite an existing secret, including one left by a disabled setup.
    fn ensure_unused(&self) -> Result<()> {
        let mut existing = std::ptr::null_mut();
        unsafe {
            let status = LsaRetrievePrivateData(
                self.0,
                &lsa_string(w!("DefaultPassword").as_wide()),
                &mut existing,
            );
            if status == STATUS_OBJECT_NAME_NOT_FOUND {
                return Ok(());
            }
            status.ok()?;
            let _ = LsaFreeMemory(Some(existing.cast()));
        }
        Err(EXTERNAL.into())
    }

    fn store(&self, password: Option<&[u16]>) -> Result<()> {
        let value = password.map(lsa_string);
        unsafe {
            let status = LsaStorePrivateData(
                self.0,
                &lsa_string(w!("DefaultPassword").as_wide()),
                value.as_ref().map(std::ptr::from_ref),
            );
            if password.is_some() || status != STATUS_OBJECT_NAME_NOT_FOUND {
                status.ok()?;
            }
        }
        Ok(())
    }
}

pub struct Setup {
    target: SignIn,
    password: Box<[u16]>,
}

impl Drop for Setup {
    fn drop(&mut self) {
        for unit in self.password.iter_mut() {
            unsafe {
                std::ptr::write_volatile(unit, 0);
            }
        }
    }
}

/// Keeps the prompt above pinned floating windows such as Central Command. CredUI builds its
/// dialog on the calling thread and returns no handle, so a hook on this thread catches it.
struct TopmostPrompt(HHOOK);

impl TopmostPrompt {
    fn install() -> Option<Self> {
        unsafe { SetWindowsHookExW(WH_CBT, Some(raise_prompt), None, GetCurrentThreadId()) }
            .ok()
            .map(Self)
    }
}

impl Drop for TopmostPrompt {
    fn drop(&mut self) {
        unsafe {
            let _ = UnhookWindowsHookEx(self.0);
        }
    }
}

unsafe extern "system" fn raise_prompt(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code as u32 == HCBT_ACTIVATE {
        unsafe {
            let _ = SetWindowPos(
                HWND(wparam.0 as _),
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

pub fn prompt() -> Result<Setup> {
    static PROMPT: Mutex<()> = Mutex::new(());
    let _guard = PROMPT
        .try_lock()
        .map_err(|_| "Sign-in setup is already open")?;
    let (username, domain) = local_account()?;
    available_settings()?;
    let mut name = [0u16; CREDUI_MAX_USERNAME_LENGTH as usize + 1];
    let wide = HSTRING::from(&username);
    name[..wide.len()].copy_from_slice(&wide);
    let mut setup = Setup {
        target: SignIn {
            enabled: Some("1".into()),
            username: Some(username),
            domain: Some(domain),
        },
        password: vec![0; 257].into_boxed_slice(),
    };
    let ui = CREDUI_INFOW {
        cbSize: size_of::<CREDUI_INFOW>() as u32,
        pszCaptionText: w!("Aeos automatic sign-in"),
        pszMessageText: w!(
            "Enter your local password to sign in automatically at startup. Anyone with this PC can access your account. Administrators can recover the password."
        ),
        ..Default::default()
    };
    unsafe {
        let topmost = TopmostPrompt::install();
        let result = CredUIPromptForCredentialsW(
            Some(&ui),
            w!("Aeos"),
            None,
            0,
            &mut name,
            &mut setup.password,
            None,
            CREDUI_FLAGS_ALWAYS_SHOW_UI
                | CREDUI_FLAGS_DO_NOT_PERSIST
                | CREDUI_FLAGS_GENERIC_CREDENTIALS
                | CREDUI_FLAGS_KEEP_USERNAME,
        );
        drop(topmost);
        if result == ERROR_CANCELLED {
            return Err("Sign-in setup canceled".into());
        }
        result.ok()?;
        if setup.password[0] == 0 || PCWSTR(name.as_ptr()).as_wide() != &wide[..] {
            return Err("Enter the current local account password".into());
        }
        let mut token = HANDLE::default();
        LogonUserW(
            &wide,
            w!("."),
            PCWSTR(setup.password.as_ptr()),
            LOGON32_LOGON_INTERACTIVE,
            LOGON32_PROVIDER_DEFAULT,
            &mut token,
        )?;
        CloseHandle(token)?;
    }
    Ok(setup)
}

impl Setup {
    pub fn prepare(&self) -> Result<Entry> {
        let original = available_settings()?;
        Policy::open()?.ensure_unused()?;
        Ok(Entry {
            original: Value::SignIn { sign_in: original },
            applied: Value::SignIn {
                sign_in: self.target.clone(),
            },
            previous: None,
        })
    }

    pub fn enable(&self, entry: &Entry) -> Result<()> {
        let key = LOCAL_MACHINE.options().read().write().open(WINLOGON)?;
        if current()? != entry.original {
            return Err(EXTERNAL.into());
        }
        let length = self
            .password
            .iter()
            .position(|&unit| unit == 0)
            .ok_or("Invalid password length")?;
        write_string(&key, "DefaultUserName", &self.target.username)?;
        write_string(&key, "DefaultDomainName", &self.target.domain)?;
        Policy::open()?.store(Some(&self.password[..length]))?;
        key.set_string("AutoAdminLogon", "1")?;
        if current()? != entry.applied {
            return Err("Windows did not enable automatic sign-in".into());
        }
        Ok(())
    }
}

fn write_string(key: &Key, name: &str, value: &Option<String>) -> Result<()> {
    match value {
        Some(text) => key.set_string(name, text)?,
        None => {
            optional(key.remove_value(name))?;
        }
    }
    Ok(())
}

fn can_restore(current: &SignIn, before: &SignIn, applied: &SignIn) -> bool {
    // Enabling automatic sign-in is the last write, so a different active account can't come from
    // an interrupted setup.
    if current.enabled.as_deref() == Some("1") {
        return current == applied;
    }
    let known = |value: &Option<String>, original: &Option<String>, target: &Option<String>| {
        value == original || value == target
    };
    (known(&current.enabled, &before.enabled, &applied.enabled)
        || current.enabled.as_deref() == Some("0"))
        && known(&current.username, &before.username, &applied.username)
        && known(&current.domain, &before.domain, &applied.domain)
}

pub fn restore(entry: &Entry) -> Result<()> {
    let (Value::SignIn { sign_in: before }, Value::SignIn { sign_in: applied }) =
        (&entry.original, &entry.applied)
    else {
        return Err("Invalid sign-in record".into());
    };
    let key = LOCAL_MACHINE.options().read().write().open(WINLOGON)?;
    check_external(&key)?;
    if !can_restore(&read_settings(&key)?, before, applied) {
        return Err(EXTERNAL.into());
    }
    write_string(&key, "AutoAdminLogon", &before.enabled)?;
    Policy::open()?.store(None)?;
    write_string(&key, "DefaultUserName", &before.username)?;
    write_string(&key, "DefaultDomainName", &before.domain)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_requires_a_supported_edition() {
        for edition in [
            "Education",
            "EnterpriseN",
            "Professional",
            "ProfessionalWorkstation",
        ] {
            assert!(supports_skip(edition));
        }
        assert!(!supports_skip("Core"));
        assert!(!supports_skip("CoreSingleLanguage"));
    }

    #[test]
    fn restore_interrupted_setup_but_leave_another_account_alone() {
        let before = SignIn {
            enabled: None,
            username: None,
            domain: None,
        };
        let applied = SignIn {
            enabled: Some("1".into()),
            username: Some("local".into()),
            domain: Some("pc".into()),
        };
        let mut current = SignIn {
            enabled: None,
            ..applied.clone()
        };
        assert!(can_restore(&applied, &before, &applied));
        assert!(!can_restore(
            &SignIn {
                enabled: Some("1".into()),
                ..before.clone()
            },
            &before,
            &applied
        ));
        assert!(can_restore(&current, &before, &applied));
        current.username = Some("other".into());
        assert!(!can_restore(&current, &before, &applied));
    }
}
