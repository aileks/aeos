use aeos_agent_core::{Change, Request};
use clap::{Parser, Subcommand};
use serde_json::json;
use std::process::ExitCode;

#[derive(Parser)]
struct Cli {
    #[arg(long, global = true, help = "Return JSON (default)")]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Status,
    /// Record a wallpaper choice before the unelevated shell applies it.
    PrepareWallpaper {
        path: String,
    },
    ConfirmWallpaper,
    Notifications,
    /// List the key bindings, or read the keys modifier from the settings again.
    Keys {
        #[arg(value_parser=["reload"])]
        verb: Option<String>,
    },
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

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::PrepareWallpaper { path } => aeos_agent::send(Request::PrepareWallpaper(path)),
        Command::ConfirmWallpaper => aeos_agent::send(Request::ConfirmWallpaper),
        Command::Status => aeos_agent::send(Request::Status),
        Command::Notifications => aeos_agent::send(Request::Notifications),
        Command::Keys { verb: None } => aeos_agent::send(Request::Keys),
        Command::Keys { verb: Some(_) } => aeos_agent::send(Request::ReloadKeys),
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
