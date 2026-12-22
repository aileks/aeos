//! Checks signed update manifests and picks the installer an installation can use.

mod assets;
mod manifest;

pub use assets::Assets;
pub use manifest::{Architecture, Channel, Manifest, Package, PackageType, Requirements};

use std::{fmt, io};

#[derive(Debug)]
pub enum Error {
    /// No trusted key signed the manifest. Nothing in it can be used.
    Untrusted,
    /// A trusted key signed the manifest, but this version can't use what it says.
    Unusable(String),
    /// A downloaded installer isn't the one the manifest describes.
    Altered,
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Untrusted => f.write_str("The update isn't signed by Aeos."),
            Error::Unusable(reason) => write!(f, "The update can't be used: {reason}."),
            Error::Altered => f.write_str("The downloaded installer doesn't match the update."),
            Error::Io(error) => error.fmt(f),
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
