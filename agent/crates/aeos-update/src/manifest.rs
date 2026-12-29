use crate::{
    Build, Error,
    assets::{Assets, file_hash},
    source::DOWNLOADS,
};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Public keys that can sign a manifest. More than one makes it possible to replace a key.
pub(crate) const TRUSTED_KEYS: &str = include_str!("../update-keys.txt");
const FORMAT: u32 = 1;
const MAX_SIZE: u64 = 500_000_000;

/// From the most stable to the least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Stable,
    Beta,
    Nightly,
}

impl Channel {
    /// Each channel also offers the builds of the more stable ones.
    pub(crate) fn includes(self, build: Channel) -> bool {
        build <= self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Architecture {
    X64,
    Arm64,
}

impl Architecture {
    fn name(self) -> &'static str {
        match self {
            Architecture::X64 => "x64",
            Architecture::Arm64 => "arm64",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageType {
    Full,
    /// Leaves out waku, the font, and the wallpapers, so the installation must already have them.
    Update,
}

/// SHA-256 checksums of the installed files an update package relies on.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Requirements {
    pub waku_package: String,
    pub font: String,
    pub wallpapers: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Package {
    pub architecture: Architecture,
    #[serde(rename = "type")]
    pub package_type: PackageType,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub requires: Option<Requirements>,
}

/// An official build. `Get-UpdateManifest` in tools/release.ps1 writes these.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Manifest {
    pub channel: Channel,
    pub version: Version,
    /// Name shown to users, such as `1.0.0 Beta 8`.
    pub display: String,
    pub commit: String,
    /// First-parent commits up to this build, so builds from every channel have one order.
    pub order: u32,
    /// The waku version this build needs.
    pub waku: String,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Format {
    format: u32,
}

fn unusable(reason: impl Into<String>) -> Error {
    Error::Unusable(reason.into())
}

fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl Manifest {
    /// Reads a manifest only if a trusted key signed exactly these bytes.
    pub fn open(keys: &str, json: &[u8], signature: &[u8]) -> Result<Self, Error> {
        let signature = str::from_utf8(signature).map_err(|_| Error::Untrusted)?;
        let signature = Signature::decode(signature).map_err(|_| Error::Untrusted)?;
        let is_trusted = trusted_keys(keys).any(|key| key.verify(json, &signature, false).is_ok());
        if !is_trusted {
            return Err(Error::Untrusted);
        }
        Self::parse(json)
    }

    fn parse(json: &[u8]) -> Result<Self, Error> {
        let read = |error: serde_json::Error| unusable(error.to_string());
        let Format { format } = serde_json::from_slice(json).map_err(read)?;
        if format != FORMAT {
            return Err(unusable("it needs a newer version of Aeos"));
        }
        let manifest: Self = serde_json::from_slice(json).map_err(read)?;
        manifest.validate()?;
        Ok(manifest)
    }

    fn validate(&self) -> Result<(), Error> {
        let is_prerelease = !self.version.pre.is_empty();
        let is_expected_version = match self.channel {
            Channel::Stable => !is_prerelease,
            Channel::Beta => is_prerelease,
            Channel::Nightly => true,
        };
        if !is_expected_version || !is_hex(&self.commit, 40) || self.order == 0 {
            return Err(unusable("its build details don't match"));
        }
        let (tag, name) = match self.channel {
            Channel::Nightly => {
                let short = &self.commit[..7];
                let date = self
                    .display
                    .strip_prefix("Nightly ")
                    .and_then(|rest| rest.strip_suffix(&format!(" ({short})")))
                    .ok_or_else(|| unusable("its build details don't match"))?;
                ("nightly".to_owned(), format!("nightly-{date}-{short}"))
            }
            Channel::Stable | Channel::Beta => {
                (format!("v{}", self.version), self.version.to_string())
            }
        };
        for architecture in [Architecture::X64, Architecture::Arm64] {
            for package_type in [PackageType::Full, PackageType::Update] {
                let mut found = self.packages.iter().filter(|package| {
                    package.architecture == architecture && package.package_type == package_type
                });
                let (Some(package), None) = (found.next(), found.next()) else {
                    return Err(unusable("it doesn't list each installer once"));
                };
                let is_update = package_type == PackageType::Update;
                let kind = if is_update { "-update" } else { "" };
                let architecture = architecture.name();
                let url = format!("{DOWNLOADS}/{tag}/aeos-{name}{kind}-{architecture}.exe");
                if package.url != url
                    || !(1..=MAX_SIZE).contains(&package.size)
                    || !is_hex(&package.sha256, 64)
                    || package.requires.is_some() != is_update
                {
                    return Err(unusable("an installer's details don't match"));
                }
            }
        }
        Ok(())
    }

    /// Whether this build should replace the installed one. A switch to another channel never goes back
    /// to an older build. The same commit counts only if it moved from a Nightly to a release, or from
    /// one release to a later one.
    pub fn updates(&self, installed: &Build) -> bool {
        let is_nightly = [self.channel, installed.channel].map(|c| c == Channel::Nightly);
        let is_later_version = self.version > installed.version;
        if self.commit == installed.commit {
            let is_promoted = match is_nightly {
                [true, _] => false,
                [false, true] => true,
                [false, false] => is_later_version,
            };
            return is_promoted && self.order == installed.order;
        }
        self.order > installed.order && (is_nightly.contains(&true) || is_later_version)
    }

    pub(crate) fn packages_for(
        &self,
        architecture: Architecture,
    ) -> impl Iterator<Item = &Package> + Clone {
        self.packages
            .iter()
            .filter(move |package| package.architecture == architecture)
    }

    /// The smallest installer that works here: the update package if the installation has every file
    /// it leaves out, or the full one.
    pub fn package(&self, architecture: Architecture, installed: &Assets) -> &Package {
        let mut packages = self.packages_for(architecture);
        let is_usable = |package: &&Package| {
            package
                .requires
                .as_ref()
                .is_some_and(|requires| installed.meet(&self.waku, requires))
        };
        packages
            .clone()
            .find(is_usable)
            .or_else(|| packages.find(|package| package.package_type == PackageType::Full))
            .expect("validate checked that both packages exist")
    }
}

impl Package {
    pub(crate) fn file_name(&self) -> &str {
        self.url.rsplit('/').next().unwrap_or_default()
    }

    /// Checks a downloaded installer's size and checksum.
    pub fn verify(&self, installer: &Path) -> Result<(), Error> {
        if installer.metadata()?.len() != self.size
            || !file_hash(installer)?.eq_ignore_ascii_case(&self.sha256)
        {
            return Err(Error::Altered);
        }
        Ok(())
    }
}

fn trusted_keys(list: &str) -> impl Iterator<Item = PublicKey> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| PublicKey::from_base64(line).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::fs;

    // Get-UpdateManifest wrote this. It was signed with a key made for this test.
    const JSON: &str = include_str!("../tests/update.json");
    const SIGNATURE: &str = include_str!("../tests/update.json.sig");
    const KEY: &str = include_str!("../tests/keys.txt");

    fn changed(change: impl FnOnce(&mut Value)) -> Result<Manifest, Error> {
        let mut json: Value = serde_json::from_str(JSON).unwrap();
        change(&mut json);
        Manifest::parse(json.to_string().as_bytes())
    }

    fn installed(manifest: &Manifest, architecture: Architecture) -> Assets {
        let requires = manifest
            .packages
            .iter()
            .filter(|package| package.architecture == architecture)
            .find_map(|package| package.requires.clone())
            .unwrap();
        Assets {
            waku: Some(manifest.waku.clone()),
            waku_package: Some(requires.waku_package),
            font: Some(requires.font),
            wallpapers: Some(requires.wallpapers),
        }
    }

    #[test]
    fn every_listed_key_can_be_read() {
        let lines = TRUSTED_KEYS.lines().map(str::trim);
        let listed = lines.filter(|line| !line.is_empty() && !line.starts_with('#'));
        assert_eq!(listed.count(), trusted_keys(TRUSTED_KEYS).count());
    }

    #[test]
    fn only_an_unchanged_manifest_from_a_trusted_key_opens() {
        let json = JSON.as_bytes();
        let manifest = Manifest::open(KEY, json, SIGNATURE.as_bytes()).unwrap();
        assert_eq!(manifest.display, "Beta 10");
        // A new key can come before or after the current one.
        let other = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
        for keys in [format!("{other}\n{KEY}"), format!("{KEY}\n{other}")] {
            assert!(Manifest::open(&keys, json, SIGNATURE.as_bytes()).is_ok());
        }
        let altered = JSON.replacen("\"order\"", "\"Order\"", 1);
        for (keys, json, signature) in [
            (other, JSON, SIGNATURE),
            ("", JSON, SIGNATURE),
            (KEY, &altered, SIGNATURE),
            (KEY, JSON, ""),
        ] {
            let result = Manifest::open(keys, json.as_bytes(), signature.as_bytes());
            assert!(matches!(result, Err(Error::Untrusted)), "{result:?}");
        }
    }

    #[test]
    fn a_signed_manifest_still_has_to_describe_one_official_build() {
        assert!(changed(|_| {}).is_ok());
        assert!(changed(|json| json["added later"] = json!(1)).is_ok());
        let changes: [(&str, Value); 12] = [
            ("/format", json!(2)),
            ("/channel", json!("stable")),
            ("/channel", json!("nightly")),
            ("/version", json!("1.0.0-beta.9")),
            ("/commit", json!("abc")),
            ("/order", json!(0)),
            ("/packages/0/architecture", json!("arm64")),
            ("/packages/0/type", json!("update")),
            ("/packages/0/size", json!(0)),
            ("/packages/0/sha256", json!("abc")),
            ("/packages/1/requires", Value::Null),
            (
                "/packages/0/url",
                json!("https://example.com/aeos-1.0.0-beta.10-x64.exe"),
            ),
        ];
        for (field, value) in changes {
            let result = changed(|json| *json.pointer_mut(field).unwrap() = value.clone());
            assert!(matches!(result, Err(Error::Unusable(_))), "{field} {value}");
        }
    }

    #[test]
    fn only_a_later_build_or_a_promotion_is_an_update() {
        let build = |channel, version: &str, commit: &str, order| Build {
            channel,
            version: Version::parse(version).unwrap(),
            display: String::new(),
            commit: commit.repeat(40),
            order,
            architecture: Architecture::X64,
        };
        let updates = |new: &Build, old: &Build| {
            let mut manifest = changed(|_| {}).unwrap();
            manifest.channel = new.channel;
            manifest.version = new.version.clone();
            manifest.commit = new.commit.clone();
            manifest.order = new.order;
            manifest.updates(old)
        };
        use Channel::{Beta, Nightly, Stable};
        let beta = build(Beta, "1.0.0-beta.9", "a", 50);
        for (new, expected) in [
            (build(Beta, "1.0.0-beta.10", "b", 60), true),
            (build(Beta, "1.0.0-rc", "b", 60), true),
            (build(Stable, "1.0.0", "a", 50), true),
            (build(Nightly, "1.0.0-beta.9", "b", 51), true),
            (beta.clone(), false),
            // Already newer than what the other channel has.
            (build(Nightly, "1.0.0-beta.9", "b", 49), false),
            (build(Nightly, "1.0.0-beta.9", "a", 50), false),
            // Builds that disagree with themselves.
            (build(Beta, "1.0.0-beta.10", "b", 50), false),
            (build(Beta, "1.0.0-beta.8", "b", 60), false),
            (build(Beta, "1.0.0-beta.10", "a", 60), false),
        ] {
            assert_eq!(updates(&new, &beta), expected, "{new:?}");
        }
        let nightly = build(Nightly, "1.0.0-beta.9", "a", 50);
        assert!(updates(&beta, &nightly));
        assert!(!updates(&build(Beta, "1.0.0-beta.9", "b", 40), &nightly));
        assert!(updates(&build(Nightly, "1.0.0-beta.9", "b", 51), &nightly));
    }

    #[test]
    fn nightly_installers_come_from_the_nightly_release() {
        let nightly = |display: &str| {
            changed(|json| {
                let short = json["commit"].as_str().unwrap()[..7].to_owned();
                json["channel"] = json!("nightly");
                json["display"] = json!(display.replace("SHORT", &short));
                for package in json["packages"].as_array_mut().unwrap() {
                    let url = package["url"].as_str().unwrap();
                    let name = format!("nightly-2026.12.22-{short}");
                    let url = url
                        .replace("v1.0.0-beta.10/", "nightly/")
                        .replace("1.0.0-beta.10", &name);
                    package["url"] = json!(url);
                }
            })
        };
        assert!(nightly("Nightly 2026.12.22 (SHORT)").is_ok());
        assert!(nightly("Nightly 2026.12.23 (SHORT)").is_err());
        assert!(nightly("Nightly 2026.12.22 (0000000)").is_err());
    }

    #[test]
    fn each_architecture_gets_the_smallest_package_that_works() {
        let manifest = changed(|_| {}).unwrap();
        for architecture in [Architecture::X64, Architecture::Arm64] {
            let assets = installed(&manifest, architecture);
            let choose = |assets: &Assets| {
                let package = manifest.package(architecture, assets);
                assert_eq!(package.architecture, architecture);
                package.package_type
            };
            assert_eq!(choose(&assets), PackageType::Update);
            assert_eq!(choose(&Assets::default()), PackageType::Full);
            let edits: [fn(&mut Assets); 4] = [
                |assets| assets.waku = Some("0.13.3".to_owned()),
                |assets| assets.waku_package = None,
                |assets| assets.font = Some("0".repeat(64)),
                |assets| assets.wallpapers = None,
            ];
            for edit in edits {
                let mut assets = assets.clone();
                edit(&mut assets);
                assert_eq!(choose(&assets), PackageType::Full, "{assets:?}");
            }
        }
    }

    #[test]
    fn an_altered_installer_is_rejected() {
        let path = std::env::temp_dir().join(format!("aeos-installer-{}", std::process::id()));
        let mut package = changed(|_| {}).unwrap().packages.remove(0);
        fs::write(&path, "installer").unwrap();
        package.size = 9;
        package.sha256 = file_hash(&path).unwrap().to_lowercase();
        let result = package.verify(&path);
        for text in ["Installer", "installer and more"] {
            fs::write(&path, text).unwrap();
            assert!(matches!(package.verify(&path), Err(Error::Altered)));
        }
        fs::remove_file(&path).unwrap();
        assert!(result.is_ok());
        assert!(matches!(package.verify(&path), Err(Error::Io(_))));
    }
}
