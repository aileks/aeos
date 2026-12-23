//! How the agent and shell are running. This runs in aeosctl, so it works while the agent is down.

use crate::{Result, identity, pipe, waku};
use aeos_agent_core::Request;
use serde_json::{Value, json};
use std::{fs, time::Duration};

/// Leaves the agent time to report a window manager that doesn't answer, which takes up to 10 seconds.
const WAIT: Duration = Duration::from_secs(15);

pub fn status() -> Value {
    let agent = process(pipe::server().map(|pid| (pid, None)));
    let shell = process(waku::status());
    let mut reply = json!({"ok":agent["running"] == true && shell["running"] == true,
        "version":version(), "agent":agent, "shell":shell});
    if reply["agent"]["running"] == true {
        let keys = ask(Request::Keys);
        reply["agent"]["build"] = keys["build"].clone();
        reply["shortcuts"] = pick(
            &keys,
            &[
                "active",
                "modifier",
                "disabledReason",
                "hookError",
                "journalError",
                "bindingError",
                "commandError",
                "error",
            ],
        );
        let windows = ask(Request::Windows);
        reply["workspaces"] = pick(
            &windows,
            &[
                "active",
                "suspended",
                "reason",
                "settingsError",
                "stateError",
                "error",
            ],
        );
        reply["workspaces"]["windows"] = json!(count_windows(&windows));
    }
    reply
}

fn process(found: Result<(u32, Option<String>)>) -> Value {
    match found {
        Ok((pid, error)) => json!({"running":true, "pid":pid, "error":error,
            "uptimeSeconds":identity::uptime(pid).ok().map(|uptime| uptime.as_secs())}),
        Err(error) if pipe::is_missing(&*error) => json!({"running":false}),
        Err(error) => json!({"running":false, "error":error.to_string()}),
    }
}

fn ask(request: Request) -> Value {
    pipe::ask(request, WAIT).unwrap_or_else(|e| json!({"error":e.to_string()}))
}

fn pick(reply: &Value, fields: &[&str]) -> Value {
    fields
        .iter()
        .map(|&field| (field.to_owned(), reply[field].clone()))
        .collect()
}

fn count_windows(reply: &Value) -> usize {
    let lists = |value: &Value| value.as_array().cloned().unwrap_or_default();
    lists(&reply["monitors"])
        .iter()
        .flat_map(|monitor| lists(&monitor["workspaces"]))
        .map(|space| lists(&space["windows"]).len())
        .sum()
}

/// The installer writes this, with the commit for a development build.
fn version() -> Option<String> {
    let version = fs::read_to_string(format!(r"{}\version.txt", waku::shell_folder().ok()?));
    version.ok().map(|version| version.trim().to_owned())
}
