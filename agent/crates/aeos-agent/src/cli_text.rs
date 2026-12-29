//! Readable answers for people. The shell and the installer read `--json`.

use crate::{Command, KeyVerb, Target, WindowVerb};
use serde_json::{Value, json};

pub fn answer(command: &Command, reply: &Value) -> String {
    match command {
        Command::Status => status(reply),
        Command::InternetAddress => reply["address"].as_str().unwrap_or_default().into(),
        Command::Config => config(reply),
        Command::SquareCorners => format!("Square corners: {}", state(&reply["square"])),
        Command::ConfigureSignIn => "Automatic sign-in is set up.".into(),
        Command::EnableSystemProtection => "System Protection is on.".into(),
        Command::Approve { .. } => "Approved.".into(),
        Command::PrepareWallpaper { .. } => "Recorded the current wallpaper.".into(),
        Command::ConfirmWallpaper => "Wallpaper change confirmed.".into(),
        Command::FocusDelay { ms } => format!("Focus delay set to {ms} ms."),
        Command::Notifications { .. } => notifications(reply),
        Command::Reload => lines(["Settings reloaded.".into()], problems(reply)),
        Command::Keys { verb } => match verb {
            None => keys(reply),
            Some(KeyVerb::Record { .. }) => {
                let available = format!("{} is available.", word(&reply["keys"]));
                match reply["replaces"].as_str() {
                    Some(effect) => format!("{available} In Windows, it {effect}."),
                    None => available,
                }
            }
            Some(KeyVerb::CheckModifier { modifier }) => {
                format!("Every shortcut works with {}.", word(&json!(modifier)))
            }
            Some(KeyVerb::Restart) => lines(["Hooks reinstalled.".into()], problems(reply)),
            Some(KeyVerb::Diagnose) => diagnostics(reply),
            Some(KeyVerb::StopDiagnostics) => "Diagnostics stopped.".into(),
        },
        Command::Windows { verb } => match verb {
            None => windows(reply),
            Some(WindowVerb::Workspace { number, .. }) => format!("Showing workspace {number}."),
            Some(WindowVerb::Send { number, .. }) => {
                format!("Moved the window to workspace {number}.")
            }
            Some(WindowVerb::Show { .. }) => "Showing the window.".into(),
            Some(WindowVerb::Layout { .. }) => "Switched to the next layout.".into(),
            Some(WindowVerb::Restore) => {
                "Every window is shown. Workspaces stay off until the agent restarts.".into()
            }
        },
        Command::Apply { target, .. } => changes("Applied", "Nothing to apply.", target, reply),
        Command::Revert(target) => changes("Restored", "Nothing to restore.", target, reply),
        Command::Theme { .. } => results("Synced", "No theme settings to sync.", reply),
        Command::RevertAll { .. } => "Restored every recorded change.".into(),
        Command::CheckTitle { .. } => "Rules can use this title pattern.".into(),
        Command::Logs => format!("Saved {}", word(&reply["path"])),
        Command::Update { .. } | Command::Watch => String::new(),
    }
}

pub fn failure(reply: &Value) -> String {
    if reply["canceled"] == true {
        return "Canceled.".into();
    }
    let error = reply["error"].as_str().unwrap_or("The request failed.");
    lines([format!("Error: {error}")], outcomes("Completed", reply))
}

fn lines(first: impl IntoIterator<Item = String>, rest: Vec<String>) -> String {
    first.into_iter().chain(rest).collect::<Vec<_>>().join("\n")
}

/// Window titles come from other apps, so control characters must not reach the terminal.
fn word(value: &Value) -> String {
    match value {
        Value::String(text) => text.chars().filter(|c| !c.is_control()).collect(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn state(value: &Value) -> &'static str {
    if value == true { "Enabled" } else { "Disabled" }
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Pads every column to its widest cell.
fn align(rows: &[Vec<String>]) -> Vec<String> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|column| {
            let cells = rows.iter().filter_map(|row| row.get(column));
            cells.map(|cell| cell.chars().count()).max().unwrap_or(0)
        })
        .collect();
    rows.iter()
        .map(|row| {
            let cells = row.iter().zip(&widths);
            let line: String = cells
                .map(|(cell, &width)| format!("{cell:width$}  "))
                .collect();
            line.trim_end().to_owned()
        })
        .collect()
}

/// Groups rows by heading in the order the headings first appear.
fn sections(rows: Vec<(String, Vec<String>)>) -> String {
    let (headings, cells): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    let mut groups: Vec<(String, String)> = vec![];
    for (heading, line) in headings.into_iter().zip(align(&cells)) {
        let index = groups
            .iter()
            .position(|(name, _)| *name == heading)
            .unwrap_or_else(|| {
                groups.push((heading.clone(), heading));
                groups.len() - 1
            });
        groups[index].1.push_str(&format!("\n  {line}"));
    }
    let texts: Vec<_> = groups.into_iter().map(|(_, text)| text).collect();
    texts.join("\n\n")
}

/// Messages from the reply's error fields, whichever are set.
fn messages(reply: &Value, fields: &[&str]) -> Vec<String> {
    fields
        .iter()
        .filter_map(|&field| reply[field].as_str().map(str::to_owned))
        .collect()
}

fn problems(reply: &Value) -> Vec<String> {
    let mut problems = messages(
        reply,
        &[
            "disabledReason",
            "hookError",
            "journalError",
            "bindingError",
        ],
    );
    if let Some(error) = reply["commandError"].as_str() {
        problems.push(format!("Last action failed: {error}"));
    }
    problems
}

fn status(reply: &Value) -> String {
    let (agent, shell) = (&reply["agent"], &reply["shell"]);
    let mut rows = vec![
        vec!["  Agent".to_owned(), process(agent)],
        vec!["  Shell".to_owned(), process(shell)],
    ];
    if let Some(shortcuts) = reply.get("shortcuts") {
        let state = match (shortcuts["error"].is_string(), shortcuts["active"] == true) {
            (true, _) => "Unknown".into(),
            (false, true) => format!("Enabled, modifier {}", word(&shortcuts["modifier"])),
            (false, false) => "Disabled".into(),
        };
        rows.push(vec!["  Shortcuts".to_owned(), state]);
    }
    if let Some(workspaces) = reply.get("workspaces") {
        let count = match workspaces["windows"].as_u64().unwrap_or(0) {
            1 => "1 window".to_owned(),
            count => format!("{count} windows"),
        };
        let state = if workspaces["error"].is_string() {
            "Unknown".into()
        } else if workspaces["suspended"].is_string() {
            format!("Paused, {count}")
        } else if workspaces["active"] == true {
            format!("Enabled, {count}")
        } else {
            "Disabled".into()
        };
        rows.push(vec!["  Workspaces".to_owned(), state]);
    }
    let mut found = vec![];
    if agent["running"] == false {
        found.push("Check \"Aeos agent\" in Task Scheduler.".into());
    }
    if shell == &json!({"running":false}) {
        found.push("Check \"waku\" in Task Scheduler.".into());
    }
    found.extend(messages(agent, &["error"]));
    found.extend(messages(shell, &["error"]));
    found.extend(messages(&reply["shortcuts"], &["error"]));
    found.extend(problems(&reply["shortcuts"]));
    found.extend(messages(
        &reply["workspaces"],
        &[
            "error",
            "suspended",
            "reason",
            "settingsError",
            "stateError",
        ],
    ));
    let title = format!("Aeos {}", word(&reply["version"]))
        .trim_end()
        .to_owned();
    let summary = lines([title], align(&rows));
    if found.is_empty() {
        return summary;
    }
    format!("{summary}\n\n{}", found.join("\n"))
}

fn process(process: &Value) -> String {
    if process["running"] == true {
        let uptime = process["uptimeSeconds"].as_u64();
        let running = uptime.map_or("Running".into(), |uptime| {
            format!("Running for {}", duration(uptime))
        });
        return format!("{running}, PID {}", process["pid"]);
    }
    if process["error"].is_string() {
        return "Not answering".into();
    }
    "Not running".into()
}

fn duration(seconds: u64) -> String {
    let (minutes, hours, days) = (seconds / 60, seconds / 3600, seconds / 86_400);
    match (days, hours, minutes) {
        (0, 0, 0) => format!("{seconds} s"),
        (0, 0, _) => format!("{minutes} min"),
        (0, _, _) => format!("{hours} h {} min", minutes % 60),
        _ => format!("{days} d {} h", hours % 24),
    }
}

fn config(reply: &Value) -> String {
    let rows = list(&reply["changes"]).iter().map(|change| {
        let state = if change["value"].is_number() {
            format!("{} ms", change["value"])
        } else {
            match (change["recorded"] == true, change["applied"] == true) {
                (true, true) => "Enabled by Aeos".into(),
                (true, false) => "Changed outside Aeos".into(),
                (false, true) => "Enabled in Windows".into(),
                (false, false) => match change["unavailable"].as_str() {
                    Some(reason) => reason.into(),
                    None => "Disabled".into(),
                },
            }
        };
        let group = change["group"].as_str().unwrap_or("other").to_owned();
        (group, vec![word(&change["change"]), state])
    });
    sections(rows.collect())
}

fn keys(reply: &Value) -> String {
    let summary = format!(
        "Shortcuts: {}. Modifier: {}. Recovery: {}.",
        state(&reply["active"]),
        word(&reply["modifier"]),
        word(&reply["recovery"])
    );
    let actions = list(&reply["actions"]).iter().map(|action| {
        let keys = action["keys"].as_str().unwrap_or("Not set").to_owned();
        let changed = action["default"].is_string() && action["default"] != action["keys"];
        let default = changed.then(|| format!("default {}", word(&action["default"])));
        let cells = [keys, word(&action["action"]), word(&action["id"])];
        (
            word(&action["category"]),
            cells.into_iter().chain(default).collect(),
        )
    });
    let extras = list(&reply["extras"]).iter().map(|extra| {
        let cells = vec![word(&extra["keys"]), word(&extra["action"])];
        ("optional".to_owned(), cells)
    });
    let shortcuts = sections(actions.chain(extras).collect());
    format!("{}\n\n{shortcuts}", lines([summary], problems(reply)))
}

fn diagnostics(reply: &Value) -> String {
    let summary = format!(
        "Diagnostics: Enabled. Matched {}, dropped {}, hook attempts {}.",
        reply["matched"], reply["dropped"], reply["hookAttempts"]
    );
    let mut text = lines([summary], problems(reply));
    let recent = list(&reply["recent"]);
    if recent.is_empty() {
        return text + "\nTry the shortcut, then run this again.";
    }
    let heading = ["action", "queued", "took", "error"]
        .map(str::to_owned)
        .to_vec();
    let rows = recent.iter().map(|action| {
        vec![
            word(&action["action"]),
            format!("{} ms", action["queueMs"]),
            format!("{} ms", action["durationMs"]),
            word(&action["error"]),
        ]
    });
    for line in align(&[heading].into_iter().chain(rows).collect::<Vec<_>>()) {
        text.push_str(&format!("\n  {line}"));
    }
    text
}

fn windows(reply: &Value) -> String {
    let mut text = messages(
        reply,
        &["suspended", "reason", "settingsError", "stateError"],
    );
    for monitor in list(&reply["monitors"]) {
        let device = word(&monitor["device"]);
        text.push(format!(
            "{}, monitor {}",
            device.trim_start_matches(r"\\.\"),
            monitor["handle"]
        ));
        let spaces: Vec<_> = list(&monitor["workspaces"])
            .iter()
            .filter(|space| {
                space["number"] == monitor["active"] || !list(&space["windows"]).is_empty()
            })
            .collect();
        let rows: Vec<_> = spaces
            .iter()
            .flat_map(|space| list(&space["windows"]))
            .map(|window| {
                let flags = ["floating", "minimized"].into_iter();
                let flags: Vec<_> = flags.filter(|&flag| window[flag] == true).collect();
                vec![
                    word(&window["hwnd"]),
                    word(&window["title"]),
                    flags.join(", "),
                ]
            })
            .collect();
        let mut windows = align(&rows).into_iter();
        for space in spaces {
            let shown = if space["number"] == monitor["active"] {
                ", shown"
            } else {
                ""
            };
            text.push(format!(
                "  {}  {}{shown}",
                space["number"],
                word(&space["layout"])
            ));
            let count = list(&space["windows"]).len();
            text.extend(
                windows
                    .by_ref()
                    .take(count)
                    .map(|line| format!("     {line}")),
            );
        }
    }
    text.join("\n")
}

fn notifications(reply: &Value) -> String {
    let summary = [
        format!("Aeos pop-ups: {}", state(&reply["enabled"])),
        format!("Shown for: {} ms", reply["durationMs"]),
    ];
    lines(summary, messages(reply, &["warning"]))
}

fn changes(done: &str, nothing: &str, target: &Target, reply: &Value) -> String {
    match target.change {
        Some(_) if reply["unchanged"] == true => nothing.into(),
        Some(change) => format!("{done}: {}", word(&json!(change))),
        None => results(done, nothing, reply),
    }
}

fn results(done: &str, nothing: &str, reply: &Value) -> String {
    let outcomes = outcomes(done, reply);
    if outcomes.is_empty() {
        return nothing.into();
    }
    outcomes.join("\n")
}

fn outcomes(done: &str, reply: &Value) -> Vec<String> {
    let finished: Vec<_> = list(&reply["done"]).iter().map(word).collect();
    let finished = (!finished.is_empty()).then(|| format!("{done}: {}", finished.join(", ")));
    let skipped = list(&reply["skipped"]).iter().map(|skip| {
        format!(
            "Skipped {}: {}",
            word(&skip["change"]),
            word(&skip["reason"])
        )
    });
    finished.into_iter().chain(skipped).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cli;
    use clap::Parser;

    fn text(command: &str, reply: Value) -> String {
        let words = ["aeosctl"].into_iter().chain(command.split(' '));
        answer(&Cli::try_parse_from(words).unwrap().command, &reply)
    }

    #[test]
    fn windows_lists_each_workspace_with_the_handles_other_commands_take() {
        let reply = json!({"ok":true, "active":true, "current":65537, "suspended":null,
        "settingsError":null, "stateError":null, "monitors":[
            {"handle":65537, "device":"\\\\.\\DISPLAY1", "active":2, "layout":"bsp", "workspaces":[
                {"number":1, "layout":"bsp", "windows":[
                    {"hwnd":459492, "title":"Inbox\u{1b}[31m", "floating":false, "minimized":false}]},
                {"number":2, "layout":"columns", "windows":[]},
                {"number":3, "layout":"bsp", "windows":[]},
                {"number":9, "layout":"bsp", "windows":[
                    {"hwnd":66, "title":"OpenRGB", "floating":true, "minimized":true}]}]}]});
        assert_eq!(
            text("windows", reply),
            "\
DISPLAY1, monitor 65537
  1  bsp
     459492  Inbox[31m
  2  columns, shown
  9  bsp
     66      OpenRGB    floating, minimized"
        );
    }

    #[test]
    fn windows_says_why_workspaces_are_paused_or_off() {
        let paused = json!({"ok":true, "active":true, "suspended":"Workspaces paused, retrying: Explorer is down",
            "settingsError":"Rule 1: bad title", "monitors":[]});
        assert_eq!(
            text("windows", paused),
            "Workspaces paused, retrying: Explorer is down\nRule 1: bad title"
        );
        let off = json!({"ok":true, "active":false, "reason":"Workspaces aren't running.", "monitors":[]});
        assert_eq!(text("windows", off), "Workspaces aren't running.");
    }

    #[test]
    fn keys_lists_shortcuts_by_category_with_their_ids() {
        let reply = json!({"ok":true, "active":true, "modifier":"win", "canRestart":true,
        "disabledReason":null, "hookError":null, "journalError":null, "commandError":null,
        "bindingError":"Unknown shortcut: Win+Foo", "recovery":"Win+Ctrl+Alt+Backspace",
        "actions":[
            {"id":"terminal", "category":"apps", "action":"Open Terminal", "keys":"Win+Enter", "default":"Win+Enter"},
            {"id":"launcher", "category":"panels", "action":"Open launcher", "keys":"Win+Space", "default":"Win+D"},
            {"id":"mail", "category":"apps", "action":"Mail", "keys":null, "default":null}],
        "extras":[{"keys":"Caps Lock", "action":"act as Ctrl"}]});
        assert_eq!(
            text("keys", reply.clone()),
            "\
Shortcuts: Enabled. Modifier: win. Recovery: Win+Ctrl+Alt+Backspace.
Unknown shortcut: Win+Foo

apps
  Win+Enter  Open Terminal  terminal
  Not set    Mail           mail

panels
  Win+Space  Open launcher  launcher  default Win+D

optional
  Caps Lock  act as Ctrl"
        );
        assert_eq!(
            text("reload", reply),
            "Settings reloaded.\nUnknown shortcut: Win+Foo"
        );
    }

    #[test]
    fn status_reports_the_agent_and_the_shell() {
        let reply = json!({"ok":true, "version":"Development 2612ed5",
            "agent":{"running":true, "pid":12132, "uptimeSeconds":11530},
            "shell":{"running":true, "pid":8724, "uptimeSeconds":42, "error":null},
            "shortcuts":{"active":true, "modifier":"win", "bindingError":"Unknown shortcut: Win+Foo"},
            "workspaces":{"active":true, "suspended":null, "windows":1}});
        assert_eq!(
            text("status", reply),
            "\
Aeos Development 2612ed5
  Agent       Running for 3 h 12 min, PID 12132
  Shell       Running for 42 s, PID 8724
  Shortcuts   Enabled, modifier win
  Workspaces  Enabled, 1 window

Unknown shortcut: Win+Foo"
        );
    }

    #[test]
    fn status_says_what_is_down_and_why() {
        let down = json!({"ok":false, "version":null, "agent":{"running":false},
            "shell":{"running":false, "error":"Shell command timed out."}});
        assert_eq!(
            text("status", down),
            "\
Aeos
  Agent  Not running
  Shell  Not answering

Check \"Aeos agent\" in Task Scheduler.
Shell command timed out."
        );
        let paused = json!({"ok":true, "version":"1.0.0",
            "agent":{"running":true, "pid":1, "uptimeSeconds":60},
            "shell":{"running":true, "pid":2, "uptimeSeconds":90_000, "error":"shell.qml:3 failed"},
            "shortcuts":{"active":false, "modifier":"alt", "disabledReason":"Recovery disabled hotkeys."},
            "workspaces":{"active":true, "suspended":"Workspaces paused, retrying: Refused", "windows":3}});
        assert_eq!(
            text("status", paused),
            "\
Aeos 1.0.0
  Agent       Running for 1 min, PID 1
  Shell       Running for 1 d 1 h, PID 2
  Shortcuts   Disabled
  Workspaces  Paused, 3 windows

shell.qml:3 failed
Recovery disabled hotkeys.
Workspaces paused, retrying: Refused"
        );
    }

    #[test]
    fn config_tells_aeos_changes_apart_from_windows_settings() {
        let change = |name: &str, group: Value, recorded: bool, applied: bool| {
            json!({"change":name, "group":group, "recorded":recorded, "applied":applied,
                "unavailable":null})
        };
        let mut missing = change("recall", json!("ai"), false, false);
        missing["unavailable"] = json!("Not installed");
        let mut delay = change("focus-delay", json!("pointer"), true, true);
        delay["value"] = json!(250);
        let reply = json!({"ok":true, "changes":[
            change("snap-bar", Value::Null, false, true),
            change("copilot-app", json!("ai"), true, true),
            missing,
            change("click-to-do", json!("ai"), true, false),
            change("taskbar-ads", json!("ads"), false, false),
            delay]});
        assert_eq!(
            text("config", reply),
            "\
other
  snap-bar     Enabled in Windows

ai
  copilot-app  Enabled by Aeos
  recall       Not installed
  click-to-do  Changed outside Aeos

ads
  taskbar-ads  Disabled

pointer
  focus-delay  250 ms"
        );
    }

    #[test]
    fn group_changes_list_what_was_done_skipped_and_failed() {
        let reply = json!({"ok":true, "error":"", "done":["copilot-app"],
            "skipped":[{"change":"recall", "reason":"Not installed"}], "failed":[]});
        assert_eq!(
            text("apply --group ai", reply),
            "Applied: copilot-app\nSkipped recall: Not installed"
        );
        let failed = json!({"ok":false, "error":"recall: Access denied", "done":["copilot-app"],
            "skipped":[], "failed":[{"change":"recall", "error":"Access denied"}]});
        assert_eq!(
            failure(&failed),
            "Error: recall: Access denied\nCompleted: copilot-app"
        );
        assert_eq!(
            text(
                "revert --group ai",
                json!({"ok":true, "done":[], "skipped":[], "failed":[]})
            ),
            "Nothing to restore."
        );
    }

    #[test]
    fn short_answers_say_what_happened() {
        let ok = || json!({"ok":true});
        assert_eq!(text("windows workspace 3", ok()), "Showing workspace 3.");
        assert_eq!(
            text("windows send 66 4", ok()),
            "Moved the window to workspace 4."
        );
        assert_eq!(text("apply recall", ok()), "Applied: recall");
        assert_eq!(text("revert recall", ok()), "Restored: recall");
        assert_eq!(
            text("revert recall", json!({"ok":true, "unchanged":true})),
            "Nothing to restore."
        );
        assert_eq!(text("focus-delay 250", ok()), "Focus delay set to 250 ms.");
        assert_eq!(
            text(
                "keys record close",
                json!({"ok":true, "keys":"Win+E", "replaces":"opens File Explorer"})
            ),
            "Win+E is available. In Windows, it opens File Explorer."
        );
        assert_eq!(failure(&json!({"ok":false, "canceled":true})), "Canceled.");
        assert_eq!(
            failure(&json!({"ok":false, "error":"The Aeos agent isn't running"})),
            "Error: The Aeos agent isn't running"
        );
    }
}
