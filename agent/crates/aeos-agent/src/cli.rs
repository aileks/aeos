use aeos_agent_core::{Change, Request};
use clap::{Parser, Subcommand};
use serde_json::json;
use std::process::ExitCode;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Parser)]
struct Cli {
    #[arg(long, global = true, help = "Return JSON (default)")]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check generated keys.conf lines from stdin before wakukeys starts.
    CheckKeys,
    Status,
    Notifications,
    Apply {
        #[arg(value_parser=parse_change)]
        change: Change,
    },
    Revert {
        #[arg(value_parser=parse_change)]
        change: Change,
    },
    RevertAll {
        #[arg(long)]
        offline: bool,
    },
}

fn parse_change(name: &str) -> Result<Change, String> {
    serde_json::from_value(json!(name)).map_err(|e| e.to_string())
}

fn check_keys() -> aeos_agent::Result<serde_json::Value> {
    let mut unavailable = Vec::new();
    for line in std::io::stdin().lines() {
        let line = line?;
        let Some((combo, _)) = line.split_once(" : ") else {
            continue;
        };
        let (keys, key) = combo.rsplit_once(" + ").ok_or("Missing modifier")?;
        let key = match key {
            "return" => VK_RETURN.0,
            "left" => VK_LEFT.0,
            "right" => VK_RIGHT.0,
            "up" => VK_UP.0,
            "down" => VK_DOWN.0,
            value if value.len() == 1 && value.as_bytes()[0].is_ascii_alphanumeric() => {
                u16::from(value.as_bytes()[0].to_ascii_uppercase())
            }
            _ => return Err("Unknown shortcut key".into()),
        };
        let mut modifiers = HOT_KEY_MODIFIERS::default();
        for part in keys.split(" + ") {
            modifiers |= match part {
                "win" => MOD_WIN,
                "alt" => MOD_ALT,
                "ctrl" => MOD_CONTROL,
                "shift" => MOD_SHIFT,
                _ => return Err("Unknown shortcut modifier".into()),
            };
        }
        unsafe {
            if RegisterHotKey(None, 1, modifiers, u32::from(key)).is_ok() {
                UnregisterHotKey(None, 1)?;
            } else {
                unavailable.push(combo.to_owned());
            }
        }
    }
    Ok(json!({"ok":true,"unavailable":unavailable}))
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::CheckKeys => check_keys(),
        Command::Status => aeos_agent::send(Request::Status),
        Command::Notifications => aeos_agent::send(Request::Notifications),
        Command::Apply { change } => aeos_agent::send(Request::Apply(change)),
        Command::Revert { change } => aeos_agent::send(Request::Revert(change)),
        Command::RevertAll { offline: false } => aeos_agent::send(Request::RevertAll),
        Command::RevertAll { offline: true } => aeos_agent::offline_revert(),
    }
    .unwrap_or_else(|e| json!({"ok":false,"error":e.to_string()}));
    println!("{result}");
    if result["ok"] == true {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
