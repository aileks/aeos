use crate::{Client, Result, execute, identity, log, settings};
use aeos_agent_core::Request;
use interprocess::{
    ConnectWaitMode,
    local_socket::{GenericNamespaced, ListenerOptions, Stream, prelude::*},
    os::windows::{
        local_socket::ListenerOptionsExt,
        named_pipe::{DuplexPipeStream, local_socket, pipe_mode::Bytes},
        security_descriptor::SecurityDescriptor,
    },
};
use serde_json::{Value, json};
use std::{
    error::Error,
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    os::windows::io::{AsHandle, AsRawHandle, OwnedHandle},
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard,
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};
use widestring::U16CString;
use windows::Win32::{
    Foundation::HANDLE,
    System::{
        IO::CancelIoEx,
        Pipes::{DisconnectNamedPipe, PeekNamedPipe},
    },
};
use windows_registry::LOCAL_MACHINE;

fn name() -> Result<String> {
    Ok(format!("aeos-{}", identity::sid()?))
}

pub(crate) const MAX_REQUEST_BYTES: usize = 64 * 1024;
/// Allow for workspace snapshots with hundreds of window titles.
pub(crate) const MAX_ANSWER_BYTES: usize = 8 * 1024 * 1024;
/// How long a client gets to send its request, and to read the answer.
pub(crate) const CLIENT_WAIT: Duration = Duration::from_secs(5);
/// Restore points and app removals can take minutes.
const ANSWER_WAIT: Duration = Duration::from_secs(300);
/// How long a change waits for another one. Clients wait longer, so a change never starts after its
/// client gave up.
pub(crate) const CHANGE_WAIT: Duration = Duration::from_secs(290);

fn raw(stream: &Stream) -> HANDLE {
    let Stream::NamedPipe(pipe) = stream;
    HANDLE(pipe.inner().as_handle().as_raw_handle())
}

pub(crate) fn read(mut stream: &Stream, wait: Duration, limit: usize) -> Result<Vec<u8>> {
    let handle = raw(stream);
    let deadline = Instant::now() + wait;
    let mut buffer = [0; 16 * 1024];
    let mut bytes = Vec::new();
    while bytes.len() < limit && Instant::now() < deadline {
        let mut available = 0;
        unsafe {
            PeekNamedPipe(handle, None, 0, None, Some(&mut available), None)?;
        }
        if available == 0 {
            thread::sleep(Duration::from_millis(10));
            continue;
        }
        let n = stream.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&buffer[..n]);
        if bytes.len() > limit {
            break;
        }
        if bytes.ends_with(b"\n") {
            return Ok(bytes);
        }
    }
    Err("Missing or invalid agent response".into())
}

/// Hangs up on a client that stops reading, because its thread would otherwise wait for it forever.
pub(crate) fn reply(mut stream: &Stream, answer: &Value, wait: Duration) -> Result<()> {
    let line = format!("{answer}\n");
    let pipe = raw(stream).0 as usize;
    let (written, is_written) = mpsc::channel::<()>();
    let result = thread::scope(|scope| {
        scope.spawn(move || {
            // The write can be between two calls, so cancel until it ends.
            while is_written.recv_timeout(wait) == Err(RecvTimeoutError::Timeout) {
                let _ = unsafe { CancelIoEx(HANDLE(pipe as *mut _), None) };
            }
        });
        let result = stream.write_all(line.as_bytes());
        drop(written);
        result
    });
    if result.is_err() {
        // Otherwise closing the pipe waits for the client to read the rest.
        let _ = unsafe { DisconnectNamedPipe(raw(stream)) };
    }
    Ok(result?)
}

fn handle(stream: &Arc<Stream>) -> Result<()> {
    let pid = stream.peer_creds()?.pid().ok_or("Missing client PID")?;
    identity::check_client(pid)?;
    let request = serde_json::from_slice(&read(stream, CLIENT_WAIT, MAX_REQUEST_BYTES)?)?;
    let is_elevated = identity::is_client_elevated(raw(stream))?;
    let client = Client { pid, is_elevated };
    if matches!(request, Request::Watch) {
        crate::notifications::listener(pid)?;
        let watch = WATCH.open(stream)?;
        let result =
            watch.serve(|available| execute(Request::NotificationListener { available }, client));
        drop(watch);
        thread::spawn(crate::notifications::disconnected);
        return result;
    }
    reply(stream, &execute(request, client)?, CLIENT_WAIT)
}

static WATCH: Watch = Watch(Mutex::new(None));

/// The shell's open connection. Only the installed shell can hold it.
struct Watch(Mutex<Option<Arc<Stream>>>);

impl Watch {
    fn lock(&self) -> MutexGuard<'_, Option<Arc<Stream>>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn open(&self, stream: &Arc<Stream>) -> Result<OpenWatch<'_>> {
        let mut open = self.lock();
        if open.is_some() {
            return Err("The shell is already connected".into());
        }
        reply(stream, &json!({"ok":true,"connected":true}), CLIENT_WAIT)?;
        *open = Some(Arc::clone(stream));
        Ok(OpenWatch(self, Arc::clone(stream)))
    }

    /// Holds the lock while writing, so lines from different threads can't mix.
    fn send(&self, message: &Value) -> Result<()> {
        let open = self.lock();
        let stream = open.as_ref().ok_or("The shell isn't connected")?;
        reply(stream, message, CLIENT_WAIT)
    }
}

struct OpenWatch<'a>(&'a Watch, Arc<Stream>);

impl OpenWatch<'_> {
    /// Each byte requests a fresh listener check, including the callback that proves the shell is
    /// responsive.
    fn serve(&self, check: impl Fn(bool) -> Result<Value>) -> Result<()> {
        let mut byte = [0];
        while (&*self.1).read(&mut byte)? != 0 {
            let available = match byte[0] {
                b'1' => true,
                b'0' => false,
                _ => return Err("Invalid listener request".into()),
            };
            let result =
                check(available).unwrap_or_else(|e| json!({"ok":false,"error":e.to_string()}));
            self.0.send(&result)?;
        }
        Ok(())
    }
}

impl Drop for OpenWatch<'_> {
    fn drop(&mut self) {
        *self.0.lock() = None;
    }
}

/// Sends a line to the connected shell without waiting for it to ask.
pub(crate) fn tell_shell(message: &Value) -> Result<()> {
    WATCH.send(message)
}

/// Block on the agent even when the shell has no notification requests to send.
pub fn watch() -> Result<Value> {
    let mut connecting = Some(report_if_slow());
    let mut stream = connect()?;
    writeln!(stream, "{}", serde_json::to_string(&Request::Watch)?)?;
    let reader = Arc::new(stream);
    let writer = Arc::clone(&reader);
    thread::spawn(move || {
        let mut byte = [0];
        while io::stdin().read_exact(&mut byte).is_ok() {
            if (&*writer).write_all(&byte).is_err() {
                return;
            }
        }
        // waku closed stdin on shutdown or reload. The other thread is blocked on the agent.
        std::process::exit(0);
    });
    let mut reader = BufReader::new(&*reader);
    let mut line = Vec::new();
    loop {
        line.clear();
        reader
            .by_ref()
            .take(MAX_ANSWER_BYTES as u64)
            .read_until(b'\n', &mut line)?;
        if !line.ends_with(b"\n") {
            return Err("The Aeos agent disconnected".into());
        }
        drop(connecting.take());
        io::stdout().write_all(&line)?;
        io::stdout().flush()?;
    }
}

pub fn serve() -> Result<()> {
    if !identity::elevated() {
        return Err("The sign-in task must run elevated".into());
    }
    let _lock = identity::single_instance()?;
    let listener = listener(name()?)?;
    // Without the settings, the agent can't tell whether the user disabled logging.
    log::start(
        settings::log_level().unwrap_or(log::Level::Disabled),
        "agent.log",
    );
    log::basic(started());
    crate::active_tracking::restore_saved();
    crate::keys::start();
    crate::notifications::start();
    crate::wm::start();
    crate::supervision::expect_supervisor();
    if let Ok(state) = crate::journal::State::load() {
        crate::frames::start(&state.entries);
    }
    // One thread per request, so status checks answer while a slow change runs.
    for client in listener.incoming() {
        // A client that disconnects before the agent accepts it must not stop the agent.
        let Ok(stream) = client else {
            thread::sleep(Duration::from_millis(50));
            continue;
        };
        thread::spawn(move || {
            let stream = Arc::new(stream);
            if let Err(error) = handle(&stream) {
                let result = json!({"ok":false,"error":error.to_string()});
                let _ = reply(&stream, &result, CLIENT_WAIT);
            }
        });
    }
    Ok(())
}

/// The versions a bug report needs.
fn started() -> String {
    let windows = LOCAL_MACHINE
        .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| {
            let build = key.get_string("CurrentBuildNumber")?;
            let edition = key.get_string("EditionID")?;
            Ok(format!("{edition} {build}.{}", key.get_u32("UBR")?))
        })
        .unwrap_or_else(|_| "unknown".into());
    format!(
        "Agent {} ({}) started. Windows {windows}",
        env!("CARGO_PKG_VERSION"),
        crate::BUILD.unwrap_or("local build")
    )
}

pub(crate) fn listener(name: String) -> Result<interprocess::local_socket::Listener> {
    let sddl = U16CString::from_str(format!("D:P(A;;GRGW;;;{})", identity::sid()?))?;
    Ok(ListenerOptions::new()
        .name(name.to_ns_name::<GenericNamespaced>()?)
        .security_descriptor(SecurityDescriptor::deserialize(&sddl)?)
        .create_sync()?)
}

/// A stuck server accepts nothing, and `Stream::connect` in interprocess 2.4.11 would wait for it forever.
pub(crate) fn open(name: &str, wait: Duration) -> Result<Stream> {
    let pipe = DuplexPipeStream::<Bytes>::connect_by_path_with_wait_mode(
        format!(r"\\.\pipe\{name}"),
        ConnectWaitMode::Timeout(wait),
    )?;
    let stream = OwnedHandle::try_from(pipe)
        .ok()
        .and_then(|handle| local_socket::Stream::try_from(handle).ok())
        .ok_or("Couldn't use the pipe")?;
    Ok(Stream::NamedPipe(stream))
}

fn connect() -> Result<Stream> {
    let stream = open(&name()?, CLIENT_WAIT)?;
    let pid = stream.peer_creds()?.pid().ok_or("Missing agent PID")?;
    check_server(pid, &agent_paths()?)?;
    Ok(stream)
}

/// The agent beside this program, or the installed one for a development build of aeosctl.
fn agent_paths() -> Result<[PathBuf; 2]> {
    let installed = PathBuf::from(std::env::var("ProgramFiles")?).join(r"aeos\aeos-agent.exe");
    Ok([
        std::env::current_exe()?.with_file_name("aeos-agent.exe"),
        installed,
    ])
}

/// Any program can open the pipe name while the agent is stopped.
fn check_server(pid: u32, agents: &[PathBuf]) -> Result<()> {
    let path = identity::image_path(pid)?;
    let server = fs::canonicalize(&path)?;
    if agents
        .iter()
        .any(|agent| fs::canonicalize(agent).is_ok_and(|agent| agent == server))
    {
        return Ok(());
    }
    Err(format!("Another program answered instead of the Aeos agent: {path}").into())
}

/// Nothing has opened the pipe, so its program isn't running.
pub fn is_missing(error: &(dyn Error + 'static)) -> bool {
    let error = error.downcast_ref::<io::Error>();
    error.is_some_and(|error| error.kind() == io::ErrorKind::NotFound)
}

/// Process ID of the running agent.
pub fn server() -> Result<u32> {
    let pid = connect()?.peer_creds()?.pid();
    pid.ok_or_else(|| "Missing agent PID".into())
}

/// Tells the supervisor if the agent takes too long, until dropped. Slow changes are fine, because the
/// supervisor checks before it acts.
fn report_if_slow() -> mpsc::Sender<()> {
    let (answered, waiting) = mpsc::channel();
    thread::spawn(move || {
        if waiting.recv_timeout(CLIENT_WAIT) == Err(RecvTimeoutError::Timeout) {
            crate::supervisor::report(crate::supervision::Part::Agent);
        }
    });
    answered
}

pub fn send(request: Request) -> Result<Value> {
    let _answered = report_if_slow();
    ask(request, ANSWER_WAIT).map_err(|error| {
        if is_missing(&*error) {
            return "The Aeos agent isn't running".into();
        }
        error
    })
}

pub fn ask(request: Request, wait: Duration) -> Result<Value> {
    let mut stream = connect()?;
    writeln!(stream, "{}", serde_json::to_string(&request)?)?;
    Ok(serde_json::from_slice(&read(
        &stream,
        wait,
        MAX_ANSWER_BYTES,
    )?)?)
}

/// Like `ask`, but an answer with `ok: false` is an error.
pub(crate) fn ask_ok(request: Request, wait: Duration) -> Result<Value> {
    accepted(ask(request, wait)?)
}

fn accepted(reply: Value) -> Result<Value> {
    if reply["ok"] == true {
        return Ok(reply);
    }
    let error = reply["error"].as_str();
    Err(error.unwrap_or("The agent refused the request").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;
    use windows::Win32::Storage::FileSystem::{SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT};

    #[test]
    fn current_user_can_query_the_catalog_without_changing_windows() -> Result<()> {
        let name = format!("aeos-test-{}", std::process::id());
        let listener = listener(name.clone())?;
        let client = thread::spawn(move || {
            let mut stream =
                Stream::connect(name.to_ns_name::<GenericNamespaced>().unwrap()).unwrap();
            writeln!(stream, "\"config\"").unwrap();
            serde_json::from_slice::<Value>(&read(&stream, ANSWER_WAIT, MAX_ANSWER_BYTES).unwrap())
                .unwrap()
        });
        handle(&Arc::new(listener.accept()?))?;
        assert_eq!(
            client.join().unwrap()["changes"].as_array().unwrap().len(),
            aeos_agent_core::CATALOG.len()
        );
        Ok(())
    }

    #[test]
    fn a_watch_carries_checks_and_agent_messages_and_enforces_a_single_byte_request() -> Result<()>
    {
        let name = format!("aeos-watch-test-{}", std::process::id());
        let listener = listener(name.clone())?;
        let client = thread::spawn(move || {
            let stream = Stream::connect(name.to_ns_name::<GenericNamespaced>().unwrap()).unwrap();
            let mut lines = BufReader::new(&stream).lines();
            let mut next =
                || serde_json::from_str::<Value>(&lines.next().unwrap().unwrap()).unwrap();
            assert_eq!(next()["connected"], true);
            // The agent sends this while it waits for the first byte.
            assert_eq!(next()["changed"], true);
            thread::scope(|scope| {
                scope.spawn(|| {
                    thread::sleep(Duration::from_millis(50));
                    (&stream).write_all(b"10x").unwrap();
                });
                for byte in *b"10" {
                    assert_eq!(next()["available"], byte == b'1');
                }
            });
            assert!(lines.next().is_none());
        });
        let stream = Arc::new(listener.accept()?);
        let handle = raw(&stream).0 as usize;
        let (finished, timeout) = mpsc::channel::<()>();
        let cancel = thread::spawn(move || {
            if timeout.recv_timeout(CLIENT_WAIT) == Err(RecvTimeoutError::Timeout) {
                let _ = unsafe { CancelIoEx(HANDLE(handle as *mut _), None) };
            }
        });
        let watch = Watch(Mutex::new(None));
        assert!(watch.send(&json!({})).is_err());
        let open = watch.open(&stream)?;
        assert!(watch.open(&stream).is_err());
        let error = thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_millis(50));
                watch.send(&json!({"changed":true})).unwrap();
            });
            open.serve(|available| Ok(json!({"available":available})))
                .unwrap_err()
                .to_string()
        });
        drop(open);
        assert!(watch.send(&json!({})).is_err());
        drop(finished);
        cancel.join().unwrap();
        assert_eq!(error, "Invalid listener request");
        drop(stream);
        client.join().unwrap();
        Ok(())
    }

    #[test]
    fn a_refused_request_is_an_error() -> Result<()> {
        let reply = json!({"ok":true, "windows":"One is still hidden"});
        assert_eq!(accepted(reply.clone())?, reply);
        let error = accepted(json!({"ok":false, "error":"Unexpected program"})).unwrap_err();
        assert_eq!(error.to_string(), "Unexpected program");
        assert!(accepted(json!({"ok":false})).is_err());
        assert!(accepted(json!({})).is_err());
        Ok(())
    }

    #[test]
    fn a_client_is_elevated_only_with_a_token_the_agent_can_use() -> Result<()> {
        let name = format!("aeos-test-elevated-{}", std::process::id());
        let listener = listener(name.clone())?;
        // By default, the agent can act as its client. The other client only identifies itself.
        for (flags, expected) in [
            (0, identity::elevated()),
            (SECURITY_SQOS_PRESENT.0 | SECURITY_IDENTIFICATION.0, false),
        ] {
            let mut client = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(flags)
                .open(format!(r"\\.\pipe\{name}"))?;
            client.write_all(b"\"config\"\n")?;
            let stream = listener.accept()?;
            read(&stream, CLIENT_WAIT, 100)?;
            assert_eq!(identity::is_client_elevated(raw(&stream))?, expected);
        }
        Ok(())
    }

    #[test]
    fn a_pipe_nobody_opened_counts_as_not_running() -> Result<()> {
        let name = format!("aeos-test-missing-{}", std::process::id());
        let error: Box<dyn Error> = Stream::connect(name.to_ns_name::<GenericNamespaced>()?)
            .unwrap_err()
            .into();
        assert!(is_missing(&*error));
        assert!(!is_missing(&*Box::<dyn Error>::from("Wrong account")));
        Ok(())
    }

    #[test]
    fn a_message_past_its_limit_is_refused_even_when_its_last_chunk_ends_it() -> Result<()> {
        let name = format!("aeos-test-limit-{}", std::process::id());
        let listener = listener(name.clone())?;
        let read_message = |length: usize| -> Result<Result<Vec<u8>>> {
            let name = name.clone();
            let client = thread::spawn(move || {
                let mut stream =
                    Stream::connect(name.to_ns_name::<GenericNamespaced>().unwrap()).unwrap();
                stream.write_all(&vec![b'x'; length - 1]).unwrap();
                stream.write_all(b"\n").unwrap();
                stream
            });
            let stream = listener.accept()?;
            let _client = client.join().unwrap();
            Ok(read(&stream, CLIENT_WAIT, 100))
        };
        assert_eq!(read_message(100)??.len(), 100);
        assert!(read_message(101)?.is_err());
        Ok(())
    }

    #[test]
    fn a_client_that_stops_reading_does_not_keep_the_agent_waiting() -> Result<()> {
        let name = format!("aeos-test-reply-{}", std::process::id());
        let listener = listener(name.clone())?;
        let connect = || Stream::connect(name.as_str().to_ns_name::<GenericNamespaced>().unwrap());
        let answer = json!("x".repeat(1024 * 1024));

        let _client = connect()?;
        let stream = listener.accept()?;
        let started = Instant::now();
        assert!(reply(&stream, &answer, Duration::from_millis(100)).is_err());
        drop(stream);
        assert!(started.elapsed() < CLIENT_WAIT);

        let client = connect()?;
        let stream = listener.accept()?;
        let received = thread::spawn(move || {
            read(&client, CLIENT_WAIT, MAX_ANSWER_BYTES).map_or(0, |bytes| bytes.len())
        });
        reply(&stream, &answer, CLIENT_WAIT)?;
        assert_eq!(received.join().unwrap(), 1024 * 1024 + 3);
        Ok(())
    }

    #[test]
    fn only_the_agent_program_can_answer_the_cli() -> Result<()> {
        let own = std::env::current_exe()?;
        assert!(check_server(std::process::id(), std::slice::from_ref(&own)).is_ok());
        let error = check_server(std::process::id(), &[own.with_file_name("aeos-agent.exe")]);
        assert!(!is_missing(&*error.unwrap_err()));
        Ok(())
    }

    #[test]
    fn clients_read_answers_longer_than_a_request() -> Result<()> {
        let name = format!("aeos-test-large-{}", std::process::id());
        let listener = listener(name.clone())?;
        let client = thread::spawn(move || {
            let stream = Stream::connect(name.to_ns_name::<GenericNamespaced>().unwrap()).unwrap();
            read(&stream, ANSWER_WAIT, MAX_ANSWER_BYTES).unwrap()
        });
        let mut stream = listener.accept()?;
        let title = "x".repeat(4 * MAX_REQUEST_BYTES);
        writeln!(stream, "{}", json!({ "title": title }))?;
        let answer: Value = serde_json::from_slice(&client.join().unwrap())?;
        assert_eq!(answer["title"].as_str().map(str::len), Some(title.len()));
        Ok(())
    }
}
