use crate::{Channel, Error};
use semver::Version;
use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
};
use std::{io::Read, thread, time::Duration};
use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

pub(crate) const DOWNLOADS: &str = "https://github.com/aileks/aeos/releases/download";
const API: &str = "https://api.github.com/repos/aileks/aeos";
/// Far above what a manifest, its signature, or GitHub's list of releases needs.
const TEXT_LIMIT: u64 = 10_000_000;
/// The most commits GitHub lists at once.
const PAGE: usize = 100;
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
        if !exists(response.status().as_u16())? {
            return Ok(None);
        }
        Ok(Some(Box::new(response.into_body().into_reader())))
    }
}

/// Reads GitHub's status code. `retry` repeats a request after a failure on GitHub's side.
fn exists(status: u16) -> Result<bool, Error> {
    match status {
        200 => Ok(true),
        404 => Ok(false),
        500.. => Err(Error::Network(format!("error {status}"))),
        _ => Err(Error::Refused(status)),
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
    body: Option<String>,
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
        let own = if version.pre.is_empty() {
            Channel::Stable
        } else {
            Channel::Beta
        };
        (!self.draft && channel.includes(own)).then_some(version)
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

/// What GitHub offers in one channel.
pub(crate) struct Offer {
    /// Addresses of the signed manifests in the channel's newest version and, for Nightly, in the Nightly
    /// release. While a Nightly is replaced, its release can hold two. The version comes first, so it wins
    /// over a Nightly of the same commit.
    pub manifests: Vec<String>,
    pub notes: Option<ReleaseNotes>,
    /// Whether any final release is out.
    pub has_stable: bool,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct ReleaseNotes {
    pub version: Version,
    pub body: String,
}

fn json<T: DeserializeOwned>(source: &dyn Source, url: &str) -> Result<Option<T>, Error> {
    let unreadable = |_| Error::Network("GitHub's answer can't be read".to_owned());
    read(source, url)?
        .map(|json| serde_json::from_slice(&json).map_err(unreadable))
        .transpose()
}

fn releases(source: &dyn Source) -> Result<Vec<Release>, Error> {
    json(source, &format!("{API}/releases?per_page=100"))?
        .ok_or_else(|| Error::Network("the release list is missing".to_owned()))
}

pub(crate) fn offer(source: &dyn Source, channel: Channel) -> Result<Offer, Error> {
    let releases = releases(source)?;
    let mut offer = Offer {
        manifests: Vec::new(),
        notes: None,
        has_stable: releases
            .iter()
            .any(|release| release.version(Channel::Stable).is_some()),
    };
    let newest = releases
        .into_iter()
        .filter_map(|release| Some((release.version(channel)?, release)))
        .max_by(|a, b| a.0.cmp(&b.0));
    if let Some((version, release)) = newest {
        offer.manifests = release.manifests();
        offer.notes = release
            .body
            .filter(|body| !body.is_empty())
            .map(|body| ReleaseNotes { version, body });
    }
    if channel == Channel::Nightly {
        // Newer releases can push it off the first page of the list.
        let url = format!("{API}/releases/tags/nightly");
        if let Some(release) = json::<Release>(source, &url)? {
            offer.manifests.extend(release.manifests());
        }
    }
    Ok(offer)
}

/// The newest published version up to this one. A Nightly's own version may not be released yet.
pub(crate) fn last_release(
    source: &dyn Source,
    version: &Version,
) -> Result<Option<Version>, Error> {
    let releases = releases(source)?;
    let published = releases
        .iter()
        .filter_map(|release| release.version(Channel::Beta));
    Ok(published.filter(|release| release <= version).max())
}

/// The release notes in Markdown, or nothing if GitHub has none.
pub(crate) fn release_notes(source: &dyn Source, version: &Version) -> Result<String, Error> {
    #[derive(Deserialize)]
    struct Notes {
        body: Option<String>,
    }
    let notes: Option<Notes> = json(source, &format!("{API}/releases/tags/v{version}"))?;
    Ok(notes.and_then(|notes| notes.body).unwrap_or_default())
}

/// The first lines of the commits between two builds, oldest first. Leaves out merge commits. Fails if
/// GitHub doesn't have both builds.
pub(crate) fn changes(source: &dyn Source, from: &str, to: &str) -> Result<Vec<String>, Error> {
    #[derive(Deserialize)]
    struct Page {
        commits: Vec<Entry>,
    }
    #[derive(Deserialize)]
    struct Entry {
        commit: Commit,
        parents: Vec<IgnoredAny>,
    }
    #[derive(Deserialize)]
    struct Commit {
        message: String,
    }
    let mut changes = vec![];
    for page in 1.. {
        let url = format!("{API}/compare/{from}...{to}?per_page={PAGE}&page={page}");
        let commits = json::<Page>(source, &url)?
            .ok_or(Error::Refused(404))?
            .commits;
        let is_last = commits.len() < PAGE;
        let own = commits.into_iter().filter(|entry| entry.parents.len() < 2);
        changes
            .extend(own.filter_map(|entry| Some(entry.commit.message.lines().next()?.to_owned())));
        if is_last {
            break;
        }
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_failures_on_githubs_side_are_retried() {
        assert!(matches!((exists(200), exists(404)), (Ok(true), Ok(false))));
        for status in [500, 503] {
            assert!(matches!(exists(status), Err(Error::Network(_))), "{status}");
        }
        assert!(matches!(exists(403), Err(Error::Refused(403))));
    }
}
