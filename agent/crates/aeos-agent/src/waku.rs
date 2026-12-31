use crate::{Result, identity, tasks};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle, process::CommandExt},
    process::{Child, Command, Stdio},
    sync::{Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};
use windows::{
    Management::Deployment::PackageManager,
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
        Security::Cryptography::{BCRYPT_SHA1_ALG_HANDLE, BCryptHash},
        Storage::{FileSystem::SECURITY_ANONYMOUS, Packaging::Appx::GetPackageFullName},
        System::{
            Pipes::{
                GetNamedPipeServerProcessId, PIPE_NOWAIT, PeekNamedPipe, SetNamedPipeHandleState,
            },
            Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
        },
        UI::WindowsAndMessaging::AllowSetForegroundWindow,
    },
    core::{HSTRING, PWSTR},
};

pub const TIMEOUT: Duration = Duration::from_secs(5);
const FAMILY: &str = "JanDeDobbeleer.Waku_96v55e8n804z4";

/// The shell this process started itself, without the task.
static OWN: Mutex<Option<Child>> = Mutex::new(None);

fn own() -> MutexGuard<'static, Option<Child>> {
    OWN.lock().unwrap_or_else(|e| e.into_inner())
}

// waku v0.13.4 src/control/control.cpp uses the first 12 hex digits as a name only.
fn pipe_name(home: &str) -> Result<String> {
    let normalized = home.replace('\\', "/").trim_end_matches('/').to_lowercase();
    let mut hash = [0; 20];
    unsafe {
        BCryptHash(
            BCRYPT_SHA1_ALG_HANDLE,
            None,
            normalized.as_bytes(),
            &mut hash,
        )
        .ok()?
    };
    let suffix: String = hash[..6].iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!(r"\\.\pipe\waku-{suffix}"))
}

fn command(args: &[String]) -> Result<String> {
    let mut line = String::new();
    for word in args {
        if word.contains(['\r', '\n', '\0']) {
            return Err("Invalid shell argument.".into());
        }
        if !line.is_empty() {
            line.push(' ');
        }
        if word.is_empty() || word.contains('"') || word.contains(char::is_whitespace) {
            line.push('"');
            line.push_str(&word.replace('"', "\"\""));
            line.push('"');
        } else {
            line.push_str(word);
        }
    }
    if line.is_empty() || line.len() > 1024 {
        return Err("Invalid shell command length.".into());
    }
    line.push('\n');
    Ok(line)
}

fn verify_server(pid: u32) -> Result<identity::Owned> {
    let process = identity::open_process(pid)?;
    if identity::account(process.0)? != identity::sid()?
        || identity::session(pid)? != identity::session(std::process::id())?
    {
        return Err("Unexpected shell account or session.".into());
    }
    let mut name = [0; 256];
    let mut len = name.len() as u32;
    unsafe { GetPackageFullName(process.0, &mut len, Some(PWSTR(name.as_mut_ptr()))).ok()? };
    crate::join_multithreaded_apartment()?;
    let package = PackageManager::new()?.FindPackageByUserSecurityIdPackageFullName(
        &HSTRING::new(),
        &HSTRING::from_wide(&name[..len as usize - 1]),
    )?;
    if package.Id()?.FamilyName()? != FAMILY
        || package.IsDevelopmentMode()?
        || !identity::executable(process.0)?.eq_ignore_ascii_case(&format!(
            r"{}\waku.exe",
            package.InstalledPath()?.to_string_lossy()
        ))
    {
        return Err("Unexpected waku package or executable.".into());
    }
    Ok(process)
}

fn connect(path: &str) -> Result<File> {
    let pipe = OpenOptions::new()
        .read(true)
        .write(true)
        .security_qos_flags(SECURITY_ANONYMOUS.0)
        .open(path)?;
    unsafe {
        SetNamedPipeHandleState(HANDLE(pipe.as_raw_handle()), Some(&PIPE_NOWAIT), None, None)?
    };
    Ok(pipe)
}

/// A pipe in PIPE_NOWAIT mode takes nothing while waku isn't ready to read.
fn write(pipe: &mut File, mut bytes: &[u8], deadline: Instant) -> Result<()> {
    while !bytes.is_empty() {
        let written = pipe.write(bytes)?;
        bytes = &bytes[written..];
        if written == 0 {
            if Instant::now() >= deadline {
                return Err("Shell command timed out.".into());
            }
            thread::sleep(Duration::from_millis(2));
        }
    }
    Ok(())
}

fn exchange(mut pipe: File, line: &str, deadline: Instant) -> Result<String> {
    write(&mut pipe, line.as_bytes(), deadline)?;
    let mut response = Vec::new();
    let mut buffer = [0; 1024];
    while Instant::now() < deadline {
        let mut available = 0;
        unsafe {
            PeekNamedPipe(
                HANDLE(pipe.as_raw_handle()),
                None,
                0,
                None,
                Some(&mut available),
                None,
            )?
        };
        if available == 0 {
            thread::sleep(Duration::from_millis(2));
            continue;
        }
        let n = pipe.read(&mut buffer)?;
        if n == 0 || response.len() + n > 64 * 1024 {
            break;
        }
        response.extend_from_slice(&buffer[..n]);
        if let Some(line) = response.strip_suffix(b"\n") {
            let reply = std::str::from_utf8(line)?;
            if reply.trim().is_empty() || reply.contains(['\n', '\r', '\0']) {
                break;
            }
            if reply.starts_with("error:") {
                return Err("Shell command failed.".into());
            }
            return Ok(reply.to_owned());
        }
    }
    if Instant::now() >= deadline {
        return Err("Shell command timed out.".into());
    }
    Err("Invalid shell response.".into())
}

pub fn focus_window(id: aeos_agent_core::workspaces::WindowId) {
    let _ = send(&[
        "call".into(),
        "aeos".into(),
        "focusWindow".into(),
        id.to_string(),
    ]);
}

/// Where the installer puts the shell.
pub fn shell_folder() -> Result<String> {
    let home = std::env::var("LOCALAPPDATA")?;
    Ok(format!(
        r"{}\Programs\aeos",
        home.trim_end_matches(['\\', '/'])
    ))
}

/// Process ID of the running shell, and its error if it couldn't load the QML files.
pub fn status() -> Result<(u32, Option<String>)> {
    parse_status(&send(&["status".into()])?)
}

// waku v0.13.4 src/host/qml/control_handler.cpp puts the error last.
fn parse_status(reply: &str) -> Result<(u32, Option<String>)> {
    let (state, error) = reply
        .split_once("; error=")
        .ok_or("Invalid shell response.")?;
    let pid = state
        .split("; ")
        .find_map(|field| field.strip_prefix("pid="))
        .ok_or("Invalid shell response.")?;
    Ok((pid.parse()?, (error != "none").then(|| error.to_owned())))
}

/// Commands after which Windows lets the shell take the focus. For any other, the next window may
/// belong to an unrelated app.
fn opens_window(line: &str) -> bool {
    line.starts_with("surface toggle ")
        || line == "call aeos toggle poweruser\n"
        || line == "call aeos toggle shortcuts\n"
        || line == "call aeos toggle overview\n"
        || line == "call aeos switcher commit\n"
        || line.starts_with("call aeos runBinding ")
        || line == "call aeos terminal\n"
        || line.starts_with("call aeos open ")
}

/// Opens the running shell's pipe. Its process handle keeps the process ID valid.
fn open_shell() -> Result<(File, u32, identity::Owned)> {
    let pipe = connect(&pipe_name(&shell_folder()?)?)?;
    let mut pid = 0;
    unsafe { GetNamedPipeServerProcessId(HANDLE(pipe.as_raw_handle()), &mut pid)? };
    let server = verify_server(pid)?;
    Ok((pipe, pid, server))
}

/// Whether the shell is running and still is after `limit`. Returns as soon as it exits.
pub fn keeps_running(limit: Duration) -> bool {
    let process = open_shell().and_then(|(_, pid, _server)| {
        Ok(identity::Owned(unsafe {
            OpenProcess(PROCESS_SYNCHRONIZE, false, pid)?
        }))
    });
    process.is_ok_and(|process| unsafe {
        WaitForSingleObject(process.0, limit.as_millis() as u32) == WAIT_TIMEOUT
    })
}

/// The running shell, to notice when it stops.
pub(crate) fn process() -> Result<identity::Process> {
    let (_, pid, _server) = open_shell()?;
    identity::Process::already_checked(pid)
}

pub(crate) fn reload() -> Result<()> {
    send(&["reload".into()]).map(drop)
}

/// Closes the shell and returns once it's gone. waku restores the taskbar on the way out if it can.
pub fn close() -> Result<()> {
    const QUIT_WAIT_MS: u32 = 5000;
    const STOP_WAIT_MS: u32 = 2000;
    let is_gone = |process: &identity::Process, wait| unsafe {
        WaitForSingleObject(process.handle(), wait) == WAIT_OBJECT_0
    };
    let process = match process() {
        Ok(process) => {
            // A frozen shell can't take this, so there's nothing to wait for.
            if send(&["quit".into()]).is_ok() && is_gone(&process, QUIT_WAIT_MS) {
                return Ok(());
            }
            process
        }
        // A frozen shell stops taking connections, and one that just started has no pipe yet.
        Err(error) => match started()? {
            Some(process) => process,
            None if crate::pipe::is_missing(&*error) => return Ok(()),
            None => return Err(error),
        },
    };
    // Task Scheduler doesn't start a program again after it stopped it itself.
    let _ = tasks::stop(tasks::WAKU);
    if is_gone(&process, STOP_WAIT_MS) {
        return Ok(());
    }
    process.end()
}

fn own_process_id() -> Option<u32> {
    let mut own = own();
    let child = own.as_mut()?;
    matches!(child.try_wait(), Ok(None)).then(|| child.id())
}

/// Whether a start is under way or done, even if the shell doesn't answer.
pub(crate) fn is_started() -> Result<bool> {
    Ok(own_process_id().is_some() || tasks::is_running(tasks::WAKU)?)
}

/// Runs what the shell's task runs, but leaves the taskbar alone. waku looks for the taskbar every second while it
/// hides it, and each look freezes the shell without Explorer. The task can't pass on another argument.
pub(crate) fn start_without_taskbar() -> Result<()> {
    if identity::elevated() {
        return Err("The shell must not run elevated".into());
    }
    let (program, arguments) = tasks::command(tasks::WAKU)?;
    let child = Command::new(program)
        .raw_arg(arguments)
        .arg("--keep-taskbar")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    *own() = Some(child);
    Ok(())
}

fn started() -> Result<Option<identity::Process>> {
    let pid = match own_process_id() {
        Some(pid) => pid,
        None => match tasks::process_id(tasks::WAKU)? {
            Some(pid) => pid,
            None => return Ok(None),
        },
    };
    let _checked = verify_server(pid)?;
    identity::Process::already_checked(pid).map(Some)
}

/// Reports a shell that doesn't answer, so the supervisor checks it.
pub fn send(args: &[String]) -> Result<String> {
    const ERROR_PIPE_BUSY: i32 = 231;
    let started = Instant::now();
    send_before(args, started + TIMEOUT).inspect_err(|error| {
        let error = error.downcast_ref::<std::io::Error>();
        let is_busy = error.is_some_and(|e| e.raw_os_error() == Some(ERROR_PIPE_BUSY));
        if is_busy || started.elapsed() >= TIMEOUT {
            crate::supervisor::report(crate::supervision::Part::Shell);
        }
    })
}

fn send_before(args: &[String], deadline: Instant) -> Result<String> {
    let line = command(args)?;
    let (pipe, pid, _server) = open_shell()?;
    if Instant::now() >= deadline {
        return Err("Shell command timed out.".into());
    }
    if opens_window(&line) {
        let _ = unsafe { AllowSetForegroundWindow(pid) };
    }
    exchange(pipe, &line, deadline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aeos_agent_core::keys::{Action, SwitcherStep};
    use interprocess::local_socket::{GenericNamespaced, ListenerOptions, prelude::*};
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use windows::Win32::{
        Storage::FileSystem::PIPE_ACCESS_DUPLEX,
        System::Pipes::{CreateNamedPipeW, PIPE_TYPE_BYTE},
    };

    #[test]
    fn matches_waku_protocol() -> Result<()> {
        assert_eq!(
            pipe_name(r"C:\Users\Test\AppData\Local\Programs\Aeos")?,
            r"\\.\pipe\waku-02390af702f2"
        );
        assert_eq!(
            command(&[
                "call".into(),
                "".into(),
                "a \"quote\"".into(),
                r"C:\é 2.jpg".into()
            ])?,
            "call \"\" \"a \"\"quote\"\"\" \"C:\\é 2.jpg\"\n"
        );
        assert!(command(&["x\nreload".into()]).is_err());
        assert!(command(&["é".repeat(513)]).is_err());
        assert!(verify_server(std::process::id()).is_err());
        Ok(())
    }

    #[test]
    fn only_actions_that_open_a_window_let_the_shell_take_the_focus() {
        let shell = ["app-notes".to_owned()];
        let opens =
            |action: Action| opens_window(&command(&action.wakuc_args(&shell).unwrap()).unwrap());
        for action in [
            Action::Launcher,
            Action::Power,
            Action::PowerUser,
            Action::Shortcuts,
            Action::Overview,
            Action::Switcher(SwitcherStep::Commit),
            Action::Terminal,
            Action::Files,
            Action::Shell(0),
        ] {
            assert!(opens(action), "{action:?}");
        }
        assert!(!opens(Action::Switcher(SwitcherStep::Next)));
        assert!(!opens(Action::Reload));
        assert!(!opens_window("taskbar show\n"));
    }

    #[test]
    fn a_shell_that_failed_to_load_reports_its_whole_error() -> Result<()> {
        assert_eq!(
            parse_status("running; pid=8724; windows=1; safe=no; error=none")?,
            (8724, None)
        );
        assert_eq!(
            parse_status("running; pid=1; windows=0; safe=yes; error=shell.qml:3; error=x")?,
            (1, Some("shell.qml:3; error=x".into()))
        );
        assert!(parse_status("ok").is_err());
        Ok(())
    }

    #[test]
    fn pipe_requires_a_complete_success_reply() -> Result<()> {
        let name = format!("aeos-waku-test-{}", std::process::id());
        let listener = ListenerOptions::new()
            .name(name.as_str().to_ns_name::<GenericNamespaced>()?)
            .create_sync()?;
        let request = |response| -> Result<_> {
            let client = connect(&format!(r"\\.\pipe\{name}"))?;
            let mut peer = listener.accept()?;
            if let Some(reply) = response {
                peer.write_all(reply)?;
            }
            exchange(
                client,
                "status\n",
                Instant::now() + Duration::from_millis(50),
            )
        };
        assert_eq!(
            request(None).unwrap_err().to_string(),
            "Shell command timed out."
        );
        assert!(request(Some(b"error: failed\n")).is_err());
        assert!(request(Some(b"\xff\n")).is_err());
        assert_eq!(request(Some(b"ok\n"))?, "ok");
        let pipe = connect(&format!(r"\\.\pipe\{name}"))?;
        drop(listener.accept()?);
        assert!(exchange(pipe, "status\n", Instant::now() + TIMEOUT).is_err());
        Ok(())
    }

    #[test]
    fn a_shell_that_takes_no_more_connections_is_not_missing() -> Result<()> {
        let name = format!("aeos-waku-frozen-{}", std::process::id());
        let path = format!(r"\\.\pipe\{name}");
        assert!(crate::pipe::is_missing(&*connect(&path).unwrap_err()));
        let _frozen = ListenerOptions::new()
            .name(name.as_str().to_ns_name::<GenericNamespaced>()?)
            .create_sync()?;
        let _first = connect(&path)?;
        assert!(!crate::pipe::is_missing(&*connect(&path).unwrap_err()));
        Ok(())
    }

    #[test]
    fn a_command_waits_until_the_shell_is_ready_to_read() -> Result<()> {
        let path = format!(r"\\.\pipe\aeos-waku-unready-{}", std::process::id());
        // Without a buffer, the pipe takes a write only while its server is reading.
        let server = File::from(unsafe {
            OwnedHandle::from_raw_handle(
                CreateNamedPipeW(
                    &HSTRING::from(path.as_str()),
                    PIPE_ACCESS_DUPLEX,
                    PIPE_TYPE_BYTE,
                    1,
                    0,
                    0,
                    0,
                    None,
                )
                .0,
            )
        });
        let client = connect(&path)?;
        let shell = thread::spawn(move || {
            let mut server = server;
            thread::sleep(Duration::from_millis(100));
            let mut line = [0; 7];
            server.read_exact(&mut line).unwrap();
            server.write_all(b"ok\n").unwrap();
            line
        });
        assert_eq!(
            exchange(client, "status\n", Instant::now() + TIMEOUT)?,
            "ok"
        );
        assert_eq!(&shell.join().unwrap(), b"status\n");
        Ok(())
    }

    #[test]
    #[ignore = "requires the installed shell"]
    fn installed_status() -> Result<()> {
        assert!(send(&["status".into()])?.contains("error=none"));
        Ok(())
    }
}
