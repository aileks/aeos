use crate::{Result, execute, identity};
use aeos_agent_core::Request;
use interprocess::{
    local_socket::{GenericNamespaced, ListenerOptions, Stream, prelude::*},
    os::windows::{local_socket::ListenerOptionsExt, security_descriptor::SecurityDescriptor},
};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    os::windows::io::{AsHandle, AsRawHandle},
    thread,
    time::{Duration, Instant},
};
use widestring::U16CString;
use windows::Win32::{Foundation::HANDLE, System::Pipes::PeekNamedPipe};

fn name() -> Result<String> {
    Ok(format!("aeos-{}", identity::sid()?))
}

fn read(stream: &mut Stream) -> Result<Vec<u8>> {
    let Stream::NamedPipe(pipe) = &*stream;
    let handle = HANDLE(pipe.inner().as_handle().as_raw_handle());
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut buffer = [0; 1024];
    let mut bytes = Vec::new();
    while bytes.len() < 4096 && Instant::now() < deadline {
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
        if bytes.ends_with(b"\n") {
            return Ok(bytes);
        }
    }
    Err("Missing or invalid agent response".into())
}

fn handle(stream: &mut Stream) -> Result<Value> {
    let pid = stream.peer_creds()?.pid().ok_or("Missing client PID")?;
    identity::check_client(pid)?;
    execute(serde_json::from_slice(&read(stream)?)?)
}

pub fn serve() -> Result<()> {
    if !identity::elevated() {
        return Err("The sign-in task must run elevated".into());
    }
    let _lock = identity::single_instance()?;
    let listener = listener(name()?)?;
    crate::keys::start();
    for client in listener.incoming() {
        let mut stream = client?;
        let result =
            handle(&mut stream).unwrap_or_else(|e| json!({"ok":false,"error":e.to_string()}));
        let _ = writeln!(stream, "{result}");
    }
    Ok(())
}

fn listener(name: String) -> Result<interprocess::local_socket::Listener> {
    let sddl = U16CString::from_str(format!("D:P(A;;GRGW;;;{})", identity::sid()?))?;
    Ok(ListenerOptions::new()
        .name(name.to_ns_name::<GenericNamespaced>()?)
        .security_descriptor(SecurityDescriptor::deserialize(&sddl)?)
        .create_sync()?)
}

pub fn send(request: Request) -> Result<Value> {
    let mut stream = Stream::connect(name()?.to_ns_name::<GenericNamespaced>()?)?;
    writeln!(stream, "{}", serde_json::to_string(&request)?)?;
    Ok(serde_json::from_slice(&read(&mut stream)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_user_can_query_the_catalog_without_changing_windows() -> Result<()> {
        let name = format!("aeos-test-{}", std::process::id());
        let listener = listener(name.clone())?;
        let client = thread::spawn(move || {
            let mut stream =
                Stream::connect(name.to_ns_name::<GenericNamespaced>().unwrap()).unwrap();
            writeln!(stream, "\"status\"").unwrap();
            serde_json::from_slice::<Value>(&read(&mut stream).unwrap()).unwrap()
        });
        let mut stream = listener.accept()?;
        let status = handle(&mut stream)?;
        writeln!(stream, "{status}")?;
        assert_eq!(
            client.join().unwrap()["changes"].as_array().unwrap().len(),
            aeos_agent_core::CATALOG.len()
        );
        Ok(())
    }
}
