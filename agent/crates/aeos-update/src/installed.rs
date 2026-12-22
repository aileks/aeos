use crate::{Architecture, Channel, Error};
use semver::Version;
use serde::{Deserialize, Serialize, de::IgnoredAny};
use std::{fs, path::Path};

/// The official build that's installed. `Get-BuildIdentity` in installer/release.ps1 describes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Build {
    pub channel: Channel,
    pub version: Version,
    pub display: String,
    pub commit: String,
    pub order: u32,
    pub architecture: Architecture,
}

impl Build {
    pub(crate) fn read(app: &Path) -> Result<Self, Error> {
        // Development builds have no order and their own channel, so they don't parse.
        fs::read(app.join("build.json"))
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .ok_or(Error::NotOfficial)
    }
}

/// The channel saved in Aeos settings, if any.
pub(crate) fn chosen_channel(folder: &Path) -> Option<Channel> {
    #[derive(Deserialize)]
    struct Settings {
        updates: Updates,
    }
    #[derive(Deserialize)]
    struct Updates {
        channel: Channel,
    }
    let json = fs::read(folder.join("settings.json")).ok()?;
    let settings: Settings = serde_json::from_slice(&json).ok()?;
    Some(settings.updates.channel)
}

/// Whether Aeos installed waku, so setup can replace it.
pub(crate) fn owns_waku(folder: &Path) -> bool {
    #[derive(Deserialize)]
    struct Receipt {
        package: Option<IgnoredAny>,
    }
    fs::read(folder.join("installation.json"))
        .ok()
        .and_then(|json| serde_json::from_slice::<Receipt>(&json).ok())
        .is_some_and(|receipt| receipt.package.is_some())
}
