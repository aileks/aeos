use crate::{Channel, Error};
use semver::Version;
use serde::Deserialize;
use std::{io::Read, thread, time::Duration};
use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

pub(crate) const DOWNLOADS: &str = "https://github.com/aileks/aeos/releases/download";
const API: &str = "https://api.github.com/repos/aileks/aeos/releases";
/// Far above what a manifest, its signature, or GitHub's list of releases needs.
const TEXT_LIMIT: u64 = 10_000_000;
const RETRY_DELAYS: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(4)];

/// Where releases come from. Tests use their own.
pub trait Source {
    /// `None` means the address doesn't exist.
    fn open(&self, url: &str) -> Result<Option<Box<dyn Read>>, Error>;

    fn wait(&self, delay: Duration) {
        thread::sleep(delay);
    }
}

pub struct GitHub(Agent);

impl GitHub {
    pub fn new() -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .tls_config(tls)
            .https_only(true)
            .user_agent("aeos")
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_per_read(Some(Duration::from_secs(30)))
            .build();
        Self(config.new_agent())
    }
}

impl Source for GitHub {
    fn open(&self, url: &str) -> Result<Option<Box<dyn Read>>, Error> {
        let response = self
            .0
            .get(url)
            .call()
            .map_err(|error| Error::Network(error.to_string()))?;
        match response.status().as_u16() {
            200 => Ok(Some(Box::new(response.into_body().into_reader()))),
            404 => Ok(None),
            status @ 500.. => Err(Error::Network(format!("error {status}"))),
            status => Err(Error::Refused(status)),
        }
    }
}

/// Runs a request again after a network error, waiting longer each time.
pub(crate) fn retry<T>(
    source: &dyn Source,
    mut request: impl FnMut() -> Result<T, Error>,
) -> Result<T, Error> {
    for delay in RETRY_DELAYS {
        match request() {
            Err(Error::Network(_)) => source.wait(delay),
            result => return result,
        }
    }
    request()
}

pub(crate) fn read(source: &dyn Source, url: &str) -> Result<Option<Vec<u8>>, Error> {
    retry(source, || {
        let Some(body) = source.open(url)? else {
            return Ok(None);
        };
        let mut bytes = vec![];
        body.take(TEXT_LIMIT)
            .read_to_end(&mut bytes)
            .map_err(|error| Error::Network(error.to_string()))?;
        Ok(Some(bytes))
    })
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
}

impl Release {
    /// The version of a published release, if the channel offers it.
    fn version(&self, channel: Channel) -> Option<Version> {
        let version = Version::parse(self.tag_name.strip_prefix('v')?).ok()?;
        let is_offered = version.pre.is_empty() == (channel == Channel::Stable);
        (!self.draft && is_offered).then_some(version)
    }

    fn manifests(&self) -> Vec<String> {
        let is_uploaded = |name: &str| {
            let mut assets = self.assets.iter();
            assets.any(|asset| asset.name == name && asset.state == "uploaded")
        };
        self.assets
            .iter()
            .map(|asset| &asset.name)
            .filter(|name| name.starts_with("update") && name.ends_with(".json"))
            .filter(|name| is_uploaded(name) && is_uploaded(&format!("{name}.sig")))
            .map(|name| format!("{DOWNLOADS}/{}/{name}", self.tag_name))
            .collect()
    }
}

/// Addresses of the signed manifests in a channel's newest release. While a Nightly is replaced, its
/// release can hold two.
pub(crate) fn manifests(source: &dyn Source, channel: Channel) -> Result<Vec<String>, Error> {
    let url = match channel {
        Channel::Nightly => format!("{API}/tags/nightly"),
        Channel::Stable | Channel::Beta => format!("{API}?per_page=100"),
    };
    let Some(json) = read(source, &url)? else {
        return Ok(vec![]);
    };
    let unreadable = |_| Error::Network("GitHub's answer can't be read".to_owned());
    if channel == Channel::Nightly {
        let release: Release = serde_json::from_slice(&json).map_err(unreadable)?;
        return Ok(release.manifests());
    }
    let releases: Vec<Release> = serde_json::from_slice(&json).map_err(unreadable)?;
    let newest = releases
        .iter()
        .filter_map(|release| Some((release.version(channel)?, release)))
        .max_by(|a, b| a.0.cmp(&b.0));
    Ok(newest.map_or_else(Vec::new, |(_, release)| release.manifests()))
}
