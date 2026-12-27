//! Finds, checks, downloads, and starts Aeos updates. This runs as the user. Only setup is elevated,
//! after the user confirms.

mod assets;
mod installed;
mod manifest;
mod notes;
mod platform;
mod source;
mod updater;

pub use installed::Build;
pub use manifest::{Architecture, Channel, PackageType};
pub use updater::{Status, Update, Updater};

use std::{fmt, io};
use windows::Win32::Foundation::{ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION};

#[derive(Debug)]
pub enum Error {
    /// No trusted key signed the manifest. Nothing in it can be used.
    Untrusted,
    /// A trusted key signed the manifest, but this version can't use what it says.
    Unusable(String),
    /// An installer isn't the one the manifest describes.
    Altered,
    /// Trying again later can help.
    Network(String),
    /// GitHub answered with an error status.
    Refused(u16),
    /// Setup or another update command is running.
    Busy,
    /// An earlier upgrade still has steps to finish or undo.
    RecoveryPending,
    /// A development build, or no installation beside this program.
    NotOfficial,
    NotDownloaded,
    BuildChanged,
    /// The installation changed since the download, so the update package no longer works for it.
    WrongPackage,
    /// The user installed waku, so setup can't replace it with this version.
    NeedsWaku(String),
    Unconfirmed,
    Canceled,
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Untrusted => f.write_str("The update isn't signed by Aeos."),
            Error::Unusable(reason) => write!(f, "The update can't be used: {reason}."),
            Error::Altered => f.write_str("The downloaded installer doesn't match the update."),
            Error::Network(reason) => write!(f, "Couldn't reach GitHub: {reason}."),
            Error::Refused(status) => {
                write!(
                    f,
                    "GitHub refused the request (error {status}). Try again later."
                )
            }
            Error::Busy => f.write_str("Aeos setup or another update command is running."),
            Error::RecoveryPending => f.write_str(
                "Update postponed. Aeos needs to finish an earlier installation. Sign out and back in or run the installer again.",
            ),
            Error::NotOfficial => f.write_str("Only installed official builds can update."),
            Error::BuildChanged => f.write_str("The downloaded build changed. Confirm the new build before installing."),
            Error::NotDownloaded => {
                f.write_str("No update is downloaded. Run aeosctl update download.")
            }
            Error::WrongPackage => f.write_str(
                "Your installation changed since the download. Run aeosctl update download again.",
            ),
            Error::NeedsWaku(version) => {
                write!(
                    f,
                    "This update needs waku {version}. Install that version first."
                )
            }
            Error::Unconfirmed => {
                f.write_str("Aeos will restart during the update. Add --confirm to install it.")
            }
            Error::Canceled => f.write_str("Canceled. The update is still downloaded."),
            Error::Io(error) => error.fmt(f),
        }
    }
}

impl Error {
    /// Whether the same request can work later without anyone doing something first.
    pub fn is_temporary(&self) -> bool {
        match self {
            Error::Network(_) | Error::Refused(_) | Error::Busy => true,
            // Another program has the file open.
            Error::Io(error) => [ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION]
                .iter()
                .any(|code| error.raw_os_error() == Some(code.0 as i32)),
            _ => false,
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}

/// Uppercase, like PowerShell's `Get-FileHash`.
fn hex(digest: impl AsRef<[u8]>) -> String {
    digest
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect()
}
