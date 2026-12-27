use aeos_update::{Channel, Error, Status, Update, Updater};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::{
    io::{self, IsTerminal, Write},
    process::ExitCode,
};

/// Updates Aeos. aeosctl update runs this.
#[derive(Parser)]
struct Cli {
    /// Print JSON for scripts. A download prints its progress first, one line at a time.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the installed build and the last update found without using the network.
    Status,
    /// Check for an update without downloading it.
    Check,
    /// Show what changed in the last update found, or in the installed build without one.
    Notes {
        /// The build shown above the notes in the shell.
        #[arg(long)]
        expected_build: Option<String>,
    },
    /// Download the newest update.
    Download,
    /// Install the downloaded update. Aeos restarts during setup.
    Install {
        /// Install without asking first. Windows still asks for administrator rights.
        #[arg(long)]
        confirm: bool,
        /// The channel, version, and full commit shown in the shell's confirmation.
        #[arg(long)]
        expected_build: Option<String>,
    },
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
}

fn channel_name(channel: Channel) -> &'static str {
    match channel {
        Channel::Stable => "Stable",
        Channel::Beta => "Beta",
        Channel::Nightly => "Nightly",
    }
}

fn describe(status: &Status) -> String {
    let Some(update) = &status.update else {
        let channel = channel_name(status.channel);
        return format!(
            "No update on the {channel} channel. You have {}.",
            status.installed.display
        );
    };
    let mut lines = vec![if update.is_downloaded {
        format!("{} is ready. Run aeosctl update install.", update.display)
    } else {
        let size = megabytes(update.size);
        format!(
            "{} is available ({size}). Run aeosctl update download.",
            update.display
        )
    }];
    if let Some(reason) = &update.failure {
        lines.push(format!("It didn't start last time: {reason}"));
    }
    if let Some(version) = &update.needs_waku {
        lines.push(format!("Install waku {version} first."));
    }
    if status.recovery_pending {
        lines.push(Error::RecoveryPending.to_string());
    }
    lines.join("\n")
}

/// The answer has to come from a person, so a script needs `--confirm`.
fn confirm(update: &Update) -> Result<(), Error> {
    if !io::stdin().is_terminal() {
        return Err(Error::Unconfirmed);
    }
    print!("Install {}? Aeos will restart. [y/N] ", update.display);
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    match answer.trim().to_lowercase().as_str() {
        "y" | "yes" => Ok(()),
        _ => Err(Error::Canceled),
    }
}

fn run(cli: &Cli) -> Result<(String, Value), Error> {
    let updater = Updater::new()?;
    let status = match cli.command {
        Command::Status => updater.status()?,
        Command::Check => updater.check()?,
        Command::Notes { ref expected_build } => {
            let notes = updater.notes_for(expected_build.as_deref())?;
            return Ok((notes.clone(), json!({"notes":notes})));
        }
        Command::Download => {
            let mut shown = 0;
            updater.download(|received, size| {
                let percent = received * 100 / size;
                if cli.json && percent != shown {
                    println!("{}", json!({"received":received, "size":size}));
                }
                shown = percent;
            })?
        }
        Command::Install {
            confirm: confirmed,
            ref expected_build,
        } => {
            let ready = updater.prepare_for(expected_build.as_deref())?;
            if !confirmed {
                if cli.json {
                    return Err(Error::Unconfirmed);
                }
                confirm(&ready.update)?;
            }
            let name = ready.update.display.clone();
            updater.install(ready)?;
            return Ok((
                format!("Setup is installing {name}. Aeos will restart."),
                json!({}),
            ));
        }
    };
    Ok((describe(&status), json!(status)))
}

/// Whether the shell should read the status again, because it offers a download setup can't use.
fn refreshes_download(command: &Command, error: &Error) -> bool {
    match error {
        Error::BuildChanged | Error::NotDownloaded | Error::WrongPackage | Error::NeedsWaku(_) => {
            true
        }
        // A new download that doesn't match would only be downloaded again.
        Error::Altered => matches!(command, Command::Install { .. }),
        _ => false,
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = run(&cli);
    let is_ok = result.is_ok();
    let (text, mut reply) = result.unwrap_or_else(|error| {
        let mut reply = json!({"error":error.to_string()});
        reply["temporary"] = json!(error.is_temporary());
        if refreshes_download(&cli.command, &error) {
            reply["refreshDownload"] = json!(true);
        }
        if matches!(error, Error::Canceled) {
            reply["canceled"] = json!(true);
        }
        if matches!(error, Error::RecoveryPending) {
            reply["recoveryPending"] = json!(true);
        }
        (error.to_string(), reply)
    });
    reply["ok"] = json!(is_ok);
    if cli.json {
        println!("{reply}");
    } else if is_ok {
        println!("{text}");
    } else {
        eprintln!("{text}");
    }
    if is_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_installer_refreshes_the_download_only_when_installing() {
        let install = Command::Install {
            confirm: true,
            expected_build: None,
        };
        assert!(refreshes_download(&install, &Error::Altered));
        assert!(!refreshes_download(&Command::Download, &Error::Altered));
        assert!(refreshes_download(&install, &Error::NotDownloaded));
        assert!(!refreshes_download(&install, &Error::Busy));
    }
}
