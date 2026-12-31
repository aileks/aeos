mod cli_text;

use aeos_agent_core::{Approval, Change, Group, Request, keys::Modifier, theme::Theme};
use clap::{Parser, Subcommand};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::{
    env, io,
    os::windows::ffi::OsStrExt,
    process::{self, ExitCode},
};
use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_CANCELLED},
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
            Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
        },
        UI::{
            Shell::{
                SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
            },
            WindowsAndMessaging::SW_HIDE,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

#[derive(Parser)]
struct Cli {
    /// Print one line of JSON for scripts.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Subcommand)]
enum Command {
    /// Show whether the agent and the shell are running, and any problems.
    Status,
    /// Keep an installed shell connected until either side stops.
    #[command(hide = true)]
    Watch,
    /// Read the address of the current internet connection for the network pop-up.
    #[command(hide = true)]
    InternetAddress,
    /// Show the Windows settings Aeos can change and their current state.
    Config,
    #[command(hide = true)]
    SquareCorners,
    #[command(hide = true)]
    ConfigureSignIn,
    /// Turn on System Protection for the Windows drive, so Aeos can create restore points.
    EnableSystemProtection,
    /// Allow changes for all accounts. aeosctl runs this as administrator when a change needs it.
    #[command(hide = true)]
    Approve {
        #[arg(required = true, value_parser = parse_name::<Approval>)]
        approvals: Vec<Approval>,
    },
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
    /// Check a window rule's title pattern without the agent.
    #[command(hide = true)]
    CheckTitle {
        #[arg(long, require_equals = true)]
        pattern: String,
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
        /// as in --confirm-removal=copilot-app,recall.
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
    /// Save every log in one zip in Downloads, for a bug report.
    Logs,
    /// Check for, download, or install an Aeos update.
    Update {
        #[command(subcommand)]
        verb: UpdateVerb,
    },
}

/// aeos-update.exe does the work, so neither aeosctl nor the agent needs network access.
#[derive(Clone, Copy, Subcommand)]
enum UpdateVerb {
    /// Check for an update without downloading it.
    Check,
    /// Download the newest update.
    Download,
    /// Install the downloaded update. Aeos restarts during setup.
    Install {
        /// Install without asking first. Windows still asks for administrator rights.
        #[arg(long)]
        confirm: bool,
    },
}

#[derive(Clone, Subcommand)]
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
#[derive(Clone, Subcommand)]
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

#[derive(Clone, clap::Args)]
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

/// A group confirms only the removals it names, so a removal that became available after the user
/// confirmed stays.
fn apply_request(target: Target, confirmed: Option<Vec<Change>>) -> Result<Request, String> {
    Ok(match (target.change, target.group, confirmed) {
        (Some(change), _, Some(list)) if list.is_empty() || list.contains(&change) => {
            Request::ConfirmedApply(change)
        }
        (Some(change), _, _) => Request::Apply(change),
        (None, Some(group), None) => Request::ApplyGroup(group),
        (None, Some(_), Some(list)) if list.is_empty() => {
            return Err("Name the removals to confirm, as in --confirm-removal=recall".into());
        }
        (None, Some(group), Some(removals)) => Request::ConfirmedApplyGroup { group, removals },
        (None, None, _) => unreachable!("clap requires a change or a group"),
    })
}

fn run(command: Command) -> aeos_agent::Result<Value> {
    let request = match command {
        Command::PrepareWallpaper { path, lock_screen } => {
            Request::PrepareWallpaper { path, lock_screen }
        }
        Command::ConfirmWallpaper => Request::ConfirmWallpaper,
        Command::FocusDelay { ms } => Request::FocusDelay(ms),
        Command::Status => return Ok(aeos_agent::status()),
        Command::Watch => return aeos_agent::watch(),
        Command::InternetAddress => {
            return Ok(json!({"ok":true, "address":aeos_agent::internet_address()?}));
        }
        Command::Logs => return aeos_agent::save_logs(),
        Command::CheckTitle { pattern } => {
            aeos_agent_core::tiling::check_title(&pattern)?;
            return Ok(json!({"ok":true}));
        }
        Command::Config => Request::Config,
        Command::SquareCorners => Request::SquareCorners,
        Command::ConfigureSignIn => Request::ConfigureSignIn,
        Command::EnableSystemProtection => Request::EnableSystemProtection,
        Command::Approve { approvals } => Request::Approve(approvals),
        Command::Notifications { listener } => match listener {
            Some(available) => Request::NotificationListener { available },
            None => Request::Notifications,
        },
        Command::Reload => Request::Reload,
        Command::Keys { verb } => match verb {
            None => Request::Keys,
            Some(KeyVerb::Record { id }) => Request::RecordKey(id),
            Some(KeyVerb::CheckModifier { modifier }) => Request::CheckModifier(modifier),
            Some(KeyVerb::Restart) => Request::RestartKeys,
            Some(KeyVerb::Diagnose) => Request::DiagnoseKeys,
            Some(KeyVerb::StopDiagnostics) => Request::StopKeyDiagnostics,
        },
        Command::Windows { verb } => match verb {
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
        },
        Command::Apply {
            target,
            confirm_removal,
        } => apply_request(target, confirm_removal)?,
        Command::Revert(target) => match (target.change, target.group) {
            (Some(change), _) => Request::Revert(change),
            (None, Some(group)) => Request::RevertGroup(group),
            (None, None) => unreachable!("clap requires a change or a group"),
        },
        Command::Theme {
            light,
            accent,
            border,
            bar,
            text,
        } => Request::Theme(Theme {
            light,
            accent,
            border,
            bar,
            text,
        }),
        Command::RevertAll { offline: false } => Request::RevertAll,
        Command::RevertAll { offline: true } => return aeos_agent::offline_revert(),
        Command::Update { .. } => unreachable!("main runs the updater"),
    };
    let reply = aeos_agent::send(request.clone())?;
    let Some(approvals) = reply.get("needsApproval") else {
        return Ok(reply);
    };
    ask_for_approval(serde_json::from_value(approvals.clone())?)?;
    aeos_agent::send(request)
}

/// Windows asks the user before it runs `aeosctl approve` as administrator.
fn ask_for_approval(approvals: Vec<String>) -> aeos_agent::Result<()> {
    let program: Vec<u16> = env::current_exe()?
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let arguments = HSTRING::from(format!("approve {}", approvals.join(" ")));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(program.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    let mut code = 1;
    unsafe {
        // The shell can use COM to start a program.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        match ShellExecuteExW(&mut info) {
            Err(error) if error.code() == ERROR_CANCELLED.to_hresult() => {
                return Err("Canceled. Nothing changed.".into());
            }
            result => result?,
        }
        if !info.hProcess.is_invalid() {
            WaitForSingleObject(info.hProcess, INFINITE);
            let _ = GetExitCodeProcess(info.hProcess, &mut code);
            let _ = CloseHandle(info.hProcess);
        }
    }
    if code != 0 {
        return Err("Aeos couldn't get the approval. Nothing changed.".into());
    }
    Ok(())
}

/// Lets the updater write its own answer. It shows progress and asks for confirmation.
fn update(verb: UpdateVerb, json: bool) -> io::Result<ExitCode> {
    let mut updater = process::Command::new(env::current_exe()?.with_file_name("aeos-update.exe"));
    match verb {
        UpdateVerb::Check => updater.arg("check"),
        UpdateVerb::Download => updater.arg("download"),
        UpdateVerb::Install { confirm } => {
            updater.arg("install").args(confirm.then_some("--confirm"))
        }
    };
    let status = updater.args(json.then_some("--json")).status()?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Update { verb } => match update(verb, cli.json) {
            Ok(code) => return code,
            Err(e) => Err(format!("Couldn't start the updater: {e}").into()),
        },
        ref command => run(command.clone()),
    };
    // Setup stops the agent for a while, and the supervisor has its own pop-up, so the shell doesn't warn then.
    let reply = result.unwrap_or_else(|e| {
        json!({"ok":false, "error":e.to_string(), "setupRunning":aeos_agent::setup_is_running(),
            "supervised":aeos_agent::is_agent_supervised()})
    });
    let ok = reply["ok"] == true;
    if cli.json {
        println!("{reply}");
    } else if ok || matches!(cli.command, Command::Status) {
        println!("{}", cli_text::answer(&cli.command, &reply));
    } else {
        eprintln!("{}", cli_text::failure(&reply));
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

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
    fn json_is_opt_in_before_or_after_the_command() {
        let json = |args: &[&str]| Cli::try_parse_from(args).unwrap().json;
        assert!(!json(&["aeosctl", "windows"]));
        assert!(json(&["aeosctl", "windows", "--json"]));
        assert!(json(&["aeosctl", "--json", "windows", "restore"]));
    }

    #[test]
    fn a_title_pattern_is_never_read_as_an_option() {
        for text in ["- Mail$", "--json", r#"say "hi""#, ""] {
            let cli = Cli::try_parse_from(["aeosctl", "check-title", &format!("--pattern={text}")]);
            assert!(
                matches!(cli.unwrap().command, Command::CheckTitle { pattern } if pattern == text)
            );
        }
    }

    #[test]
    fn approvals_reach_the_elevated_command_unchanged() {
        let approvals = [Approval::Change(Change::Recall), Approval::SystemProtection];
        let names: Vec<String> = serde_json::from_value(json!(approvals)).unwrap();
        assert_eq!(names, ["recall", "system-protection"]);
        let cli = Cli::try_parse_from(
            ["aeosctl".into(), "approve".into()]
                .into_iter()
                .chain(names),
        );
        assert!(
            matches!(cli.unwrap().command, Command::Approve { approvals: read } if read == approvals)
        );
        assert!(Cli::try_parse_from(["aeosctl", "approve"]).is_err());
        assert!(Cli::try_parse_from(["aeosctl", "approve", "everything"]).is_err());
    }

    #[test]
    fn the_removal_example_in_help_works() {
        let mut cli = Cli::command();
        let help = cli.find_subcommand_mut("apply").unwrap().render_help();
        let help = help.to_string();
        let example = help
            .split_whitespace()
            .find_map(|word| word.strip_prefix("--confirm-removal=copilot"))
            .unwrap();
        let example = format!("--confirm-removal=copilot{}", example.trim_end_matches('.'));
        assert!(matches!(
            apply(&["--group", "ai", &example]),
            Ok(Request::ConfirmedApplyGroup { removals, .. })
                if removals == [Change::CopilotApp, Change::Recall]
        ));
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
