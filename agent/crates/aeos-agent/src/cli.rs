use aeos_agent_core::{Change, Group, Request, keys::Modifier, theme::Theme};
use clap::{Parser, Subcommand};
use serde::de::DeserializeOwned;
use serde_json::json;
use std::process::ExitCode;

#[derive(Parser)]
struct Cli {
    #[arg(long, global = true, help = "Return JSON by default")]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show recorded Windows settings and their current state.
    Status,
    #[command(hide = true)]
    SquareCorners,
    #[command(hide = true)]
    ConfigureSignIn,
    /// Record the current wallpaper before replacing it on all desktops.
    PrepareWallpaper {
        path: String,
        /// Also record the lock screen, which the shell sets to the same image.
        #[arg(long)]
        lock_screen: bool,
    },
    /// Verify the wallpaper change.
    ConfirmWallpaper,
    /// Set how long the pointer rests on a window before focus follows, in milliseconds.
    FocusDelay { ms: u32 },
    /// Show notification preferences.
    Notifications {
        #[arg(long, hide = true)]
        listener: Option<bool>,
    },
    /// Reread shortcuts, keys modifier, and tiling from settings.
    Reload,
    /// Show bindings and hotkey status.
    Keys {
        #[command(subcommand)]
        verb: Option<KeyVerb>,
    },
    /// Show workspaces and their windows, or change them.
    Windows {
        #[command(subcommand)]
        verb: Option<WindowVerb>,
    },
    /// Apply a Windows setting or group.
    Apply {
        #[command(flatten)]
        target: Target,
        /// Confirm removal of apps or Windows features. A group removes only the listed changes,
        /// as in --confirm-removal=copilot,recall.
        #[arg(long, num_args = 0..=1, require_equals = true, value_delimiter = ',',
            value_parser = parse_name::<Change>)]
        confirm_removal: Option<Vec<Change>>,
    },
    /// Restore a Windows setting or group.
    Revert(Target),
    /// Sync the active theme with Windows. Use RRGGBB colors.
    Theme {
        /// Light theme, so Windows uses light mode.
        #[arg(long)]
        light: bool,
        #[arg(long, value_parser = parse_color)]
        accent: u32,
        /// Border of windows without the focus.
        #[arg(long, value_parser = parse_color)]
        border: u32,
        /// Title bars.
        #[arg(long, value_parser = parse_color)]
        bar: u32,
        /// Title bar text.
        #[arg(long, value_parser = parse_color)]
        text: u32,
    },
    /// Restore all recorded Windows settings.
    RevertAll {
        /// Run as administrator while the agent is stopped.
        #[arg(long)]
        offline: bool,
    },
}

#[derive(Subcommand)]
enum KeyVerb {
    /// Wait for the next shortcut for an action and check it, without saving.
    Record { id: String },
    /// Check custom shortcuts against another keys modifier.
    CheckModifier {
        #[arg(value_parser = parse_name::<Modifier>)]
        modifier: Modifier,
    },
    /// Reinstall the keyboard and mouse hooks.
    Restart,
    /// Start or read in-memory shortcut diagnostics.
    Diagnose,
    /// Stop diagnostics and clear the history.
    StopDiagnostics,
}

/// MONITOR is a handle from `aeosctl windows`. Defaults to the focused window's monitor, else the
/// pointer's.
#[derive(Subcommand)]
enum WindowVerb {
    /// Show a workspace, 1 to 9.
    Workspace {
        number: u8,
        #[arg(long, default_value_t = -1, allow_negative_numbers = true)]
        monitor: i64,
    },
    /// Move a window to a workspace. The shown workspace stays.
    Send {
        window: i64,
        number: u8,
        #[arg(long)]
        monitor: Option<i64>,
    },
    /// Show a window's workspace and focus the window.
    Show { window: i64 },
    /// Switch to the next layout.
    Layout {
        #[arg(long, default_value_t = -1, allow_negative_numbers = true)]
        monitor: i64,
    },
    /// Show every hidden window.
    Restore,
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

fn parse_color(text: &str) -> Result<u32, String> {
    let hex = text.trim_start_matches('#');
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Expected a color as RRGGBB".into());
    }
    u32::from_str_radix(hex, 16).map_err(|e| e.to_string())
}

fn request(target: Target, one: fn(Change) -> Request, all: fn(Group) -> Request) -> Request {
    match (target.change, target.group) {
        (Some(change), _) => one(change),
        (None, Some(group)) => all(group),
        (None, None) => unreachable!("clap requires a change or a group"),
    }
}

/// A group confirms only the removals it names, so a removal that became available after the user
/// confirmed stays.
fn apply_request(target: Target, confirmed: Option<Vec<Change>>) -> Result<Request, String> {
    Ok(match (target.change, target.group, confirmed) {
        (Some(change), _, None) => Request::Apply(change),
        (Some(change), _, Some(list)) if list.is_empty() || list.contains(&change) => {
            Request::ConfirmedApply(change)
        }
        (Some(change), _, Some(_)) => Request::Apply(change),
        (None, Some(group), None) => Request::ApplyGroup(group),
        (None, Some(_), Some(list)) if list.is_empty() => {
            return Err("Name the removals to confirm, as in --confirm-removal=recall".into());
        }
        (None, Some(group), Some(removals)) => Request::ConfirmedApplyGroup { group, removals },
        (None, None, _) => unreachable!("clap requires a change or a group"),
    })
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::PrepareWallpaper { path, lock_screen } => {
            aeos_agent::send(Request::PrepareWallpaper { path, lock_screen })
        }
        Command::ConfirmWallpaper => aeos_agent::send(Request::ConfirmWallpaper),
        Command::FocusDelay { ms } => aeos_agent::send(Request::FocusDelay(ms)),
        Command::Status => aeos_agent::send(Request::Status),
        Command::SquareCorners => aeos_agent::send(Request::SquareCorners),
        Command::ConfigureSignIn => aeos_agent::send(Request::ConfigureSignIn),
        Command::Notifications { listener } => aeos_agent::send(match listener {
            Some(available) => Request::NotificationListener { available },
            None => Request::Notifications,
        }),
        Command::Reload => aeos_agent::send(Request::Reload),
        Command::Keys { verb } => aeos_agent::send(match verb {
            None => Request::Keys,
            Some(KeyVerb::Record { id }) => Request::RecordKey(id),
            Some(KeyVerb::CheckModifier { modifier }) => Request::CheckModifier(modifier),
            Some(KeyVerb::Restart) => Request::RestartKeys,
            Some(KeyVerb::Diagnose) => Request::DiagnoseKeys,
            Some(KeyVerb::StopDiagnostics) => Request::StopKeyDiagnostics,
        }),
        Command::Windows { verb } => aeos_agent::send(match verb {
            None => Request::Windows,
            Some(WindowVerb::Workspace { number, monitor }) => {
                Request::Workspace { monitor, number }
            }
            Some(WindowVerb::Send {
                window,
                number,
                monitor,
            }) => Request::SendWindow {
                window,
                number,
                monitor,
            },
            Some(WindowVerb::Show { window }) => Request::ShowWindow(window),
            Some(WindowVerb::Layout { monitor }) => Request::CycleLayout(monitor),
            Some(WindowVerb::Restore) => Request::RestoreWindows,
        }),
        Command::Apply {
            target,
            confirm_removal,
        } => apply_request(target, confirm_removal)
            .map_err(Into::into)
            .and_then(aeos_agent::send),
        Command::Revert(target) => {
            aeos_agent::send(request(target, Request::Revert, Request::RevertGroup))
        }
        Command::Theme {
            light,
            accent,
            border,
            bar,
            text,
        } => aeos_agent::send(Request::Theme(Theme {
            light,
            accent,
            border,
            bar,
            text,
        })),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(args: &[&str]) -> Result<Request, String> {
        let cli = Cli::try_parse_from(["aeosctl", "apply"].iter().chain(args))
            .map_err(|e| e.to_string())?;
        let Command::Apply {
            target,
            confirm_removal,
        } = cli.command
        else {
            unreachable!()
        };
        apply_request(target, confirm_removal)
    }

    #[test]
    fn a_group_confirms_only_the_named_removals() {
        assert!(matches!(
            apply(&["--group", "ai", "--confirm-removal=recall"]),
            Ok(Request::ConfirmedApplyGroup { removals, .. }) if removals == [Change::Recall]
        ));
        assert!(apply(&["--group", "ai", "--confirm-removal"]).is_err());
        assert!(matches!(
            apply(&["--group", "ai"]),
            Ok(Request::ApplyGroup(_))
        ));
        assert!(matches!(
            apply(&["recall", "--confirm-removal"]),
            Ok(Request::ConfirmedApply(Change::Recall))
        ));
        assert!(matches!(
            apply(&["recall", "--confirm-removal=copilot-app"]),
            Ok(Request::Apply(Change::Recall))
        ));
    }
}
