use crate::{
    Build, Channel, Error, PackageType,
    assets::Assets,
    installed::{chosen_channel, owns_waku},
    manifest::{Manifest, Package, TRUSTED_KEYS},
    notes, platform,
    source::{self, GitHub, Source},
};
use serde::{Deserialize, Serialize};
use std::{
    cell::OnceCell,
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::{fs::OpenOptionsExt, io::OwnedHandle},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const FILE_SHARE_READ: u32 = 1;
const SETUP_POLL: Duration = Duration::from_millis(100);
const MANIFEST: &str = "update.json";
const SIGNATURE: &str = "update.json.sig";
/// The update the last check found. It may not be downloaded yet.
const FOUND: &str = "found.json";
const FOUND_SIGNATURE: &str = "found.json.sig";

/// Finds, downloads, and starts updates for one installation. The shell and aeosctl share its folder.
pub struct Updater {
    /// The installation, which only administrators can change.
    app: PathBuf,
    /// `%LOCALAPPDATA%\aeos`.
    local: PathBuf,
    source: Box<dyn Source>,
    keys: String,
    waku: Option<String>,
    setup_is_running: fn() -> bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub installed: Build,
    pub recovery_pending: bool,
    pub channel: Channel,
    pub update: Option<Update>,
    /// When this channel was last checked, in seconds since 1970.
    pub checked: Option<u64>,
    /// Whether the Stable channel has a release.
    pub has_stable: bool,
    /// When the user signed in to Windows, for reminders at the next sign-in.
    pub signed_in: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub channel: Channel,
    pub version: String,
    pub display: String,
    pub commit: String,
    pub package: PackageType,
    pub size: u64,
    pub is_downloaded: bool,
    /// The release text GitHub already returned when checking for this update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Why setup went back to the installed version after an earlier attempt.
    pub failure: Option<String>,
    /// The waku version to install first, if Aeos doesn't manage waku here.
    pub needs_waku: Option<String>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct State {
    /// Setup was started for this build, and nothing has looked at the result yet.
    installing: Option<Attempt>,
    failed: Option<Failure>,
    checked: Option<Check>,
    has_stable: bool,
    /// The commit of the installed build, to notice when another one replaces it.
    installed: Option<String>,
    /// The commit of the build it replaced.
    previous: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct Check {
    channel: Channel,
    notes: Option<source::ReleaseNotes>,
    /// Seconds since 1970.
    time: u64,
}

#[derive(Deserialize, Serialize)]
struct Attempt {
    commit: String,
    /// Seconds since 1970.
    started: u64,
}

#[derive(Deserialize, Serialize)]
struct Failure {
    commit: String,
    reason: String,
}

/// What an operation needs to know, held under the lock.
struct Session {
    installed: Build,
    recovery_pending: bool,
    channel: Channel,
    assets: OnceCell<Assets>,
    state: State,
    _lock: File,
}

impl Session {
    fn release_notes(&self, update: &Manifest) -> Option<&str> {
        let check = self.state.checked.as_ref()?;
        let notes = check.notes.as_ref()?;
        // A Nightly can have the version of the last release.
        (update.channel != Channel::Nightly && notes.version == update.version)
            .then_some(notes.body.as_str())
    }
}

/// A build found on GitHub, with the exact bytes that were signed.
struct Found {
    manifest: Manifest,
    json: Vec<u8>,
    signature: Vec<u8>,
}

/// An installer that nothing can change while this exists.
pub struct ReadyUpdate {
    pub update: Update,
    installer: PathBuf,
    session: Session,
    _installer_lock: File,
}

fn check_build(
    expected: Option<&str>,
    channel: Channel,
    version: &semver::Version,
    commit: &str,
) -> Result<(), Error> {
    let Some(expected) = expected else {
        return Ok(());
    };
    let channel = match channel {
        Channel::Stable => "stable",
        Channel::Beta => "beta",
        Channel::Nightly => "nightly",
    };
    if expected != format!("{channel}:{version}:{commit}") {
        return Err(Error::BuildChanged);
    }
    Ok(())
}

impl Updater {
    /// Works on the installation this program belongs to.
    pub fn new() -> Result<Self, Error> {
        let program = env::current_exe()?;
        let app = program.parent().ok_or(Error::NotOfficial)?.to_owned();
        Ok(Self {
            app,
            local: platform::local_app_data()?.join("aeos"),
            source: Box::new(GitHub::new()),
            keys: TRUSTED_KEYS.to_owned(),
            waku: platform::waku_version(),
            setup_is_running: platform::setup_is_running,
        })
    }

    /// Describes the installation and the last update found without using the network.
    pub fn status(&self) -> Result<Status, Error> {
        let session = self.begin()?;
        let update = self
            .known(&session)?
            .map(|manifest| self.describe(&session, &manifest))
            .transpose()?;
        Ok(status(&session, update))
    }

    /// What changed in the last update found, or in the installed build without one. In Markdown, and
    /// empty if GitHub has no notes.
    pub fn notes(&self) -> Result<String, Error> {
        self.notes_for(None)
    }

    pub fn notes_for(&self, expected: Option<&str>) -> Result<String, Error> {
        let session = self.begin()?;
        let source = &*self.source;
        let Some(update) = self.known(&session)? else {
            let installed = &session.installed;
            check_build(
                expected,
                installed.channel,
                &installed.version,
                &installed.commit,
            )?;
            return self.installed_notes(&session);
        };
        check_build(expected, update.channel, &update.version, &update.commit)?;
        if update.channel != Channel::Nightly {
            if let Some(notes) = session.release_notes(&update) {
                return Ok(notes.to_owned());
            }
            return source::release_notes(source, &update.version);
        }
        let changes = source::changes(source, &session.installed.commit, &update.commit)?;
        Ok(notes::from_commits(&changes))
    }

    /// A Nightly lists the changes since the build it replaced. If that isn't known, or GitHub doesn't
    /// have it, they start at the last release.
    fn installed_notes(&self, session: &Session) -> Result<String, Error> {
        let source = &*self.source;
        let installed = &session.installed;
        if installed.channel == Channel::Nightly {
            if let Some(previous) = &session.state.previous {
                match source::changes(source, previous, &installed.commit) {
                    Ok(changes) if !changes.is_empty() => return Ok(notes::from_commits(&changes)),
                    Ok(_) | Err(Error::Refused(404)) => {}
                    Err(error) => return Err(error),
                }
            }
            if let Some(release) = source::last_release(source, &installed.version)? {
                let changes = source::changes(source, &format!("v{release}"), &installed.commit)?;
                if !changes.is_empty() {
                    return Ok(notes::from_commits(&changes));
                }
            }
        }
        source::release_notes(source, &installed.version)
    }

    /// Looks for an update without downloading its installer.
    pub fn check(&self) -> Result<Status, Error> {
        let mut session = self.begin()?;
        let update = self
            .find(&mut session)?
            .map(|found| self.describe(&session, &found.manifest))
            .transpose()?;
        Ok(status(&session, update))
    }

    /// Downloads the newest update unless it's already here. Reports the bytes received so far.
    pub fn download(&self, mut progress: impl FnMut(u64, u64)) -> Result<Status, Error> {
        let mut session = self.begin()?;
        let Some(found) = self.find(&mut session)? else {
            return Ok(status(&session, None));
        };
        let package = found
            .manifest
            .package(session.installed.architecture, self.assets(&session));
        if !self.is_downloaded(&session, &found.manifest)? {
            self.clear_download(&session)?;
            let partial = self.folder().join("download.partial");
            source::retry(&*self.source, || {
                self.save(package, &partial, &mut progress)
            })?;
            package.verify(&partial)?;
            fs::rename(&partial, self.folder().join(package.file_name()))?;
            // The manifest goes last, because it marks the download as complete.
            fs::write(self.folder().join(SIGNATURE), &found.signature)?;
            fs::write(self.folder().join(MANIFEST), &found.json)?;
        }
        let update = self.describe(&session, &found.manifest)?;
        Ok(status(&session, Some(update)))
    }

    /// Checks the downloaded update again and keeps other programs from changing it.
    pub fn prepare(&self) -> Result<ReadyUpdate, Error> {
        self.prepare_for(None)
    }

    pub fn prepare_for(&self, expected: Option<&str>) -> Result<ReadyUpdate, Error> {
        let session = self.begin()?;
        if session.recovery_pending {
            return Err(Error::RecoveryPending);
        }
        let manifest = self.downloaded(&session)?.ok_or(Error::NotDownloaded)?;
        check_build(
            expected,
            manifest.channel,
            &manifest.version,
            &manifest.commit,
        )?;
        let package = manifest.package(session.installed.architecture, self.assets(&session));
        let installer = self.folder().join(package.file_name());
        // Without write or delete sharing, the file can't change between this check and setup.
        let lock = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&installer)
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => Error::WrongPackage,
                _ => Error::Io(error),
            })?;
        package.verify(&installer)?;
        let update = self.describe(&session, &manifest)?;
        if let Some(version) = &update.needs_waku {
            return Err(Error::NeedsWaku(version.clone()));
        }
        Ok(ReadyUpdate {
            update,
            installer,
            session,
            _installer_lock: lock,
        })
    }

    /// Starts setup and waits until it's running. Call this only after the user confirms. Aeos closes and
    /// restarts during setup, so the next command reports a failure.
    pub fn install(&self, ready: ReadyUpdate) -> Result<(), Error> {
        self.launch(ready, platform::start_setup)
    }

    fn launch(
        &self,
        mut ready: ReadyUpdate,
        start: impl FnOnce(&Path) -> Result<Option<OwnedHandle>, Error>,
    ) -> Result<(), Error> {
        if self.recovery_pending()? {
            return Err(Error::RecoveryPending);
        }
        let state = &mut ready.session.state;
        state.installing = Some(Attempt {
            commit: ready.update.commit.clone(),
            started: now(),
        });
        // This attempt decides whether the build failed. Closing setup must not bring the old failure back.
        let failed = state.failed.take();
        self.save_state(state)?;
        match start(&ready.installer) {
            Ok(setup) => {
                // setup.exe unpacks itself before it creates its mutex. Until then, only this lock keeps
                // another command from clearing the attempt.
                if let Some(setup) = setup {
                    while !(self.setup_is_running)() && !platform::has_ended(&setup, SETUP_POLL) {}
                }
                Ok(())
            }
            Err(error) => {
                state.installing = None;
                state.failed = failed;
                self.save_state(state)?;
                Err(error)
            }
        }
    }

    fn folder(&self) -> PathBuf {
        self.local.join("update")
    }

    fn recovery_pending(&self) -> Result<bool, Error> {
        Ok(self.app.join("upgrade").join("state.txt").try_exists()?)
    }

    fn begin(&self) -> Result<Session, Error> {
        let installed = Build::read(&self.app)?;
        if (self.setup_is_running)() {
            return Err(Error::Busy);
        }
        fs::create_dir_all(self.folder())?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(self.folder().join("lock"))
            .map_err(|_| Error::Busy)?;
        let state = fs::read(self.folder().join("state.json"))
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        let mut session = Session {
            recovery_pending: self.recovery_pending()?,
            channel: chosen_channel(&self.local).unwrap_or(installed.channel),
            assets: OnceCell::new(),
            installed,
            state,
            _lock: lock,
        };
        self.settle(&mut session)?;
        // A download can stop being an update after a channel change or a manual upgrade.
        if self.downloaded(&session)?.is_none() {
            self.clear_download(&session)?;
        }
        Ok(session)
    }

    /// Records how the last attempt ended and which build the installed one replaced.
    fn settle(&self, session: &mut Session) -> Result<(), Error> {
        // Until the recovery task undoes an interrupted upgrade, the result isn't known.
        if session.recovery_pending {
            return Ok(());
        }
        let commit = &session.installed.commit;
        let state = &mut session.state;
        let is_replaced = state.installed.as_ref() != Some(commit);
        if is_replaced {
            state.previous = state.installed.replace(commit.clone());
        }
        let attempt = state.installing.take();
        if !is_replaced && attempt.is_none() {
            return Ok(());
        }
        if let Some(attempt) = attempt {
            if attempt.commit == *commit {
                state.failed = None;
            } else if let Some(reason) = self.rollback_reason(&attempt) {
                state.failed = Some(Failure {
                    commit: attempt.commit,
                    reason,
                });
            }
        }
        self.save_state(state)
    }

    /// setup.ps1 logs a rollback. Without one, setup stopped before it changed anything.
    fn rollback_reason(&self, attempt: &Attempt) -> Option<String> {
        let read = |path: PathBuf| {
            let started = UNIX_EPOCH + Duration::from_secs(attempt.started);
            let is_current = path.metadata().ok()?.modified().ok()? >= started;
            is_current.then(|| fs::read(path).ok())?
        };
        let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).trim().to_owned();
        let log = text(read(self.app.join("setup.log"))?);
        if !log.contains("Setup restored Aeos") {
            return None;
        }
        let first = log.lines().next().unwrap_or_default().to_owned();
        if !first.starts_with("User setup failed") {
            return Some(first);
        }
        Some(read(self.local.join("setup.log")).map_or(first, text))
    }

    fn save_state(&self, state: &State) -> Result<(), Error> {
        let path = self.folder().join("state.json");
        let temporary = path.with_extension("tmp");
        fs::write(
            &temporary,
            serde_json::to_vec(state).map_err(io::Error::from)?,
        )?;
        Ok(fs::rename(temporary, path)?)
    }

    /// The newest signed build the channel offers, if it updates the installed one.
    fn find(&self, session: &mut Session) -> Result<Option<Found>, Error> {
        let mut newest: Option<Found> = None;
        let mut is_missing = false;
        let offer = source::offer(&*self.source, session.channel)?;
        for url in offer.manifests {
            // A Nightly can be replaced between two requests.
            let Some(json) = source::read(&*self.source, &url)? else {
                is_missing = true;
                continue;
            };
            let Some(signature) = source::read(&*self.source, &format!("{url}.sig"))? else {
                is_missing = true;
                continue;
            };
            let manifest = Manifest::open(&self.keys, &json, &signature)?;
            if !session.channel.includes(manifest.channel) {
                return Err(Error::Unusable("it belongs to another channel".to_owned()));
            }
            if newest
                .as_ref()
                .is_none_or(|other| manifest.order > other.manifest.order)
            {
                newest = Some(Found {
                    manifest,
                    json,
                    signature,
                });
            }
        }
        let update = newest.filter(|found| found.manifest.updates(&session.installed));
        // The missing file can describe an update, so keep what the last check found.
        if update.is_none() && is_missing {
            return Err(Error::Network("a release file is missing".to_owned()));
        }
        session.state.checked = Some(Check {
            channel: session.channel,
            notes: offer.notes,
            time: now(),
        });
        session.state.has_stable = offer.has_stable;
        self.save_state(&session.state)?;
        if let Some(found) = &update {
            fs::write(self.folder().join(FOUND), &found.json)?;
            fs::write(self.folder().join(FOUND_SIGNATURE), &found.signature)?;
        } else {
            self.remove([FOUND, FOUND_SIGNATURE])?;
        }
        Ok(update)
    }

    /// The update from the last check, if it's still one.
    fn known(&self, session: &Session) -> Result<Option<Manifest>, Error> {
        self.open(session, FOUND, FOUND_SIGNATURE)
    }

    /// The manifest of a complete download that's still an update. Its installer isn't checked here.
    fn downloaded(&self, session: &Session) -> Result<Option<Manifest>, Error> {
        self.open(session, MANIFEST, SIGNATURE)
    }

    fn open(
        &self,
        session: &Session,
        manifest: &str,
        signature: &str,
    ) -> Result<Option<Manifest>, Error> {
        Ok(self
            .verified(manifest, signature)?
            .filter(|manifest| session.channel.includes(manifest.channel))
            .filter(|manifest| manifest.updates(&session.installed)))
    }

    /// `None` if a file is missing or no trusted key signed it. A file another program has locked is an
    /// error, because it can still be good.
    fn verified(&self, manifest: &str, signature: &str) -> Result<Option<Manifest>, Error> {
        let read = |name| match fs::read(self.folder().join(name)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            result => result.map(Some),
        };
        let (Some(json), Some(signature)) = (read(manifest)?, read(signature)?) else {
            return Ok(None);
        };
        Ok(Manifest::open(&self.keys, &json, &signature).ok())
    }

    fn assets<'a>(&self, session: &'a Session) -> &'a Assets {
        session
            .assets
            .get_or_init(|| Assets::read(&self.app, self.waku.clone()))
    }

    fn is_downloaded(&self, session: &Session, manifest: &Manifest) -> Result<bool, Error> {
        if self.downloaded(session)?.as_ref() != Some(manifest) {
            return Ok(false);
        }
        let package = manifest.package(session.installed.architecture, self.assets(session));
        match package.verify(&self.folder().join(package.file_name())) {
            Ok(()) => Ok(true),
            Err(Error::Altered) => Ok(false),
            Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn clear_download(&self, session: &Session) -> Result<(), Error> {
        let previous = self.verified(MANIFEST, SIGNATURE)?;
        // The manifest goes first, so an interruption never leaves one without its installer.
        self.remove([MANIFEST, SIGNATURE, "download.partial"])?;
        if let Some(manifest) = previous {
            for package in manifest.packages_for(session.installed.architecture) {
                if package
                    .verify(&self.folder().join(package.file_name()))
                    .is_ok()
                {
                    self.remove([package.file_name()])?;
                }
            }
        }
        Ok(())
    }

    fn remove<const N: usize>(&self, names: [&str; N]) -> Result<(), Error> {
        for name in names {
            match fs::remove_file(self.folder().join(name)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
                _ => {}
            }
        }
        Ok(())
    }

    fn save(
        &self,
        package: &Package,
        path: &Path,
        progress: &mut impl FnMut(u64, u64),
    ) -> Result<(), Error> {
        let missing = || Error::Network("the installer is missing".to_owned());
        let mut body = self.source.open(&package.url)?.ok_or_else(missing)?;
        let mut file = File::create(path)?;
        let mut buffer = vec![0; 1 << 16];
        let mut received = 0;
        loop {
            let read = body
                .read(&mut buffer)
                .map_err(|error| Error::Network(error.to_string()))?;
            if read == 0 {
                break;
            }
            received += read as u64;
            if received > package.size {
                return Err(Error::Altered);
            }
            file.write_all(&buffer[..read])?;
            progress(received, package.size);
        }
        if received < package.size {
            return Err(Error::Network("the download stopped early".to_owned()));
        }
        Ok(file.sync_all()?)
    }

    fn describe(&self, session: &Session, manifest: &Manifest) -> Result<Update, Error> {
        let package = manifest.package(session.installed.architecture, self.assets(session));
        let failed = session.state.failed.as_ref();
        let has_waku = self.waku.as_ref() == Some(&manifest.waku) || owns_waku(&self.local);
        Ok(Update {
            channel: manifest.channel,
            version: manifest.version.to_string(),
            display: manifest.display.clone(),
            commit: manifest.commit.clone(),
            package: package.package_type,
            size: package.size,
            is_downloaded: self.is_downloaded(session, manifest)?,
            notes: session.release_notes(manifest).map(str::to_owned),
            failure: failed
                .filter(|failure| failure.commit == manifest.commit)
                .map(|failure| failure.reason.clone()),
            needs_waku: (!has_waku).then(|| manifest.waku.clone()),
        })
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn status(session: &Session, update: Option<Update>) -> Status {
    let checked = session.state.checked.as_ref();
    Status {
        installed: session.installed.clone(),
        recovery_pending: session.recovery_pending,
        channel: session.channel,
        update,
        // Another channel's check says nothing about this one.
        checked: checked
            .filter(|check| check.channel == session.channel)
            .map(|check| check.time),
        has_stable: session.state.has_stable || session.installed.channel == Channel::Stable,
        signed_in: platform::signed_in(),
    }
}

#[cfg(test)]
#[path = "updater_tests.rs"]
mod tests;
