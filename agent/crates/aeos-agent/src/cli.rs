use aeos_agent_core::{Change, Group, Request};
use clap::{Parser, Subcommand};
use serde::de::DeserializeOwned;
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
    /// List bindings, reload the modifier, or restart the hooks.
    Keys {
        verb: Option<KeyVerb>,
    },
    /// Turn on one change, or every change in an optional group.
    Apply {
        #[command(flatten)]
        target: Target,
        /// Also remove apps or Windows features. The shell asks the user before passing it.
        #[arg(long)]
        confirm_removal: bool,
    },
    /// Turn off one change, or every change in an optional group.
    Revert(Target),
    RevertAll {
        #[arg(long)]
        offline: bool,
    },
}

#[derive(Clone, clap::ValueEnum)]
enum KeyVerb {
    Reload,
    Restart,
}

#[derive(clap::Args)]
#[group(required = true, multiple = false)]
struct Target {
    #[arg(value_parser=parse_name::<Change>)]
    change: Option<Change>,
    #[arg(long, value_parser=parse_name::<Group>)]
    group: Option<Group>,
}

fn parse_name<T: DeserializeOwned>(name: &str) -> Result<T, String> {
    serde_json::from_value(json!(name)).map_err(|e| e.to_string())
}

fn request(target: Target, one: fn(Change) -> Request, all: fn(Group) -> Request) -> Request {
    match (target.change, target.group) {
        (Some(change), _) => one(change),
        (None, Some(group)) => all(group),
        (None, None) => unreachable!("clap requires a change or a group"),
    }
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::PrepareWallpaper { path } => aeos_agent::send(Request::PrepareWallpaper(path)),
        Command::ConfirmWallpaper => aeos_agent::send(Request::ConfirmWallpaper),
        Command::Status => aeos_agent::send(Request::Status),
        Command::Notifications => aeos_agent::send(Request::Notifications),
        Command::Keys { verb } => aeos_agent::send(match verb {
            None => Request::Keys,
            Some(KeyVerb::Reload) => Request::ReloadKeys,
            Some(KeyVerb::Restart) => Request::RestartKeys,
        }),
        Command::Apply {
            target,
            confirm_removal: false,
        } => aeos_agent::send(request(target, Request::Apply, Request::ApplyGroup)),
        Command::Apply {
            target,
            confirm_removal: true,
        } => aeos_agent::send(request(
            target,
            Request::ConfirmedApply,
            Request::ConfirmedApplyGroup,
        )),
        Command::Revert(target) => {
            aeos_agent::send(request(target, Request::Revert, Request::RevertGroup))
        }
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
