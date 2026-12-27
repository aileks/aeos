use super::*;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    io::Cursor,
    os::windows::io::AsHandle,
    process::{self, Command, Stdio},
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering},
};

const JSON: &str = include_str!("../tests/update.json");
const SIGNED: &str = include_str!("../tests/update.json.sig");
const KEY: &str = include_str!("../tests/keys.txt");
const LIST: &str = "https://api.github.com/repos/aileks/aeos/releases?per_page=100";
const RELEASE: &str = "https://github.com/aileks/aeos/releases/download/v1.0.0-beta.10";
const FULL: &str = "aeos-1.0.0-beta.10-x64.exe";
const SMALL: &str = "aeos-1.0.0-beta.10-update-x64.exe";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// GitHub's answers by address. A request that isn't here gets a 404.
#[derive(Clone, Default)]
struct Answers(
    Rc<RefCell<BTreeMap<String, Vec<u8>>>>,
    Rc<RefCell<Vec<String>>>,
);

impl Answers {
    fn set(&self, url: &str, answer: &str) {
        self.0.borrow_mut().insert(url.to_owned(), answer.into());
    }

    /// Addresses requested since the last call, without the release list and the manifest.
    fn installers(&self) -> Vec<String> {
        let requests = self.1.take();
        let installers = requests.iter().filter(|url| url.ends_with(".exe"));
        installers
            .map(|url| url.rsplit('/').next().unwrap().to_owned())
            .collect()
    }
}

impl Source for Answers {
    fn open(&self, url: &str) -> Result<Option<Box<dyn Read>>, Error> {
        self.1.borrow_mut().push(url.to_owned());
        match self.0.borrow().get(url) {
            Some(bytes) if bytes == b"offline" => Err(Error::Network("offline".to_owned())),
            Some(bytes) => Ok(Some(Box::new(Cursor::new(bytes.clone())))),
            None => Ok(None),
        }
    }

    fn wait(&self, _: Duration) {
        self.1.borrow_mut().push("wait".to_owned());
    }
}

struct Fixture {
    root: PathBuf,
    answers: Answers,
    updater: Updater,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Fixture {
    /// Beta 9 with every large file the update package needs, and Beta 10 on GitHub.
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let root = env::temp_dir().join(format!("aeos-updater-{}-{count}", process::id()));
        let (app, local) = (root.join("app"), root.join("local"));
        let pictures = app.join("shell").join("wallpapers");
        fs::create_dir_all(pictures.join("b").join("c")).unwrap();
        fs::create_dir_all(&local).unwrap();
        for (path, text) in [
            (app.join("waku.msix"), "waku x64"),
            (app.join("IosevkaNerdFont-Regular.ttf"), "font"),
            (pictures.join("b/c/one.png"), "one"),
            (pictures.join("b/two.png"), "two"),
            (pictures.join("a.png"), ""),
        ] {
            fs::write(path, text).unwrap();
        }
        let answers = Answers::default();
        let file = |name: &str| format!(r#"{{"name":"{name}","state":"uploaded"}}"#);
        let release = |tag: &str, draft: bool, files: &[&str]| {
            let files: Vec<_> = files.iter().map(|name| file(name)).collect();
            let files = files.join(",");
            format!(r#"{{"tag_name":"{tag}","draft":{draft},"assets":[{files}]}}"#)
        };
        let signed = ["update.json.sig", "update.json", FULL];
        let releases = [
            release(
                "nightly",
                false,
                &["update-abcdef0.json", "update-abcdef0.json.sig"],
            ),
            release("v1.0.0-beta.9", false, &signed),
            release("v1.0.0-beta.10", false, &signed),
            release("v1.0.0-beta.11", true, &signed),
        ];
        answers.set(LIST, &format!("[{}]", releases.join(",")));
        answers.set(&format!("{RELEASE}/update.json"), JSON);
        answers.set(&format!("{RELEASE}/update.json.sig"), SIGNED);
        answers.set(&format!("{RELEASE}/{FULL}"), "x64 full");
        answers.set(&format!("{RELEASE}/{SMALL}"), "x64 update");
        let fixture = Self {
            updater: Updater {
                app,
                local,
                source: Box::new(answers.clone()),
                keys: KEY.to_owned(),
                waku: Some("0.13.4".to_owned()),
                setup_is_running: || false,
            },
            answers,
            root,
        };
        fixture.set_installed(&"a".repeat(40), 41);
        fixture
    }

    fn set_nightly(&self, commit: &str) {
        let json = format!(
            r#"{{"channel":"nightly","version":"1.0.0-beta.11","display":"Nightly","commit":"{commit}",
            "order":50,"architecture":"x64","waku":"0.13.4"}}"#
        );
        fs::write(self.updater.app.join("build.json"), json).unwrap();
    }

    fn set_changes(&self, from: &str, to: &str, message: &str) {
        let url = "https://api.github.com/repos/aileks/aeos/compare";
        let entry = format!(r#"{{"commit":{{"message":"{message}"}},"parents":[{{}}]}}"#);
        let entries = if message.is_empty() { "" } else { &entry };
        self.answers.set(
            &format!("{url}/{from}...{to}?per_page=100&page=1"),
            &format!(r#"{{"commits":[{entries}]}}"#),
        );
    }

    fn set_installed(&self, commit: &str, order: u32) {
        let number = if commit == COMMIT { 10 } else { 9 };
        let json = format!(
            r#"{{"channel":"beta","version":"1.0.0-beta.{number}","display":"Beta {number}","commit":"{commit}",
            "order":{order},"architecture":"x64","waku":"0.13.4"}}"#
        );
        fs::write(self.updater.app.join("build.json"), json).unwrap();
    }

    fn check(&self) -> Option<Update> {
        self.updater.check().unwrap().update
    }

    fn download(&self) -> Result<Option<Update>, Error> {
        self.updater.download(|_, _| {}).map(|status| status.update)
    }

    fn files(&self) -> Vec<String> {
        let folder = fs::read_dir(self.updater.folder()).unwrap();
        let names = folder.map(|entry| entry.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<_> = names
            .filter(|name| {
                name != "lock" && name != "state.json" && !name.starts_with("found.json")
            })
            .collect();
        names.sort();
        names
    }

    fn start_setup(&self) {
        let ready = self.updater.prepare().unwrap();
        self.updater.launch(ready, |_| Ok(None)).unwrap();
    }
}

#[test]
fn check_finds_the_newest_published_release_without_downloading_it() {
    let fixture = Fixture::new();
    let status = fixture.updater.check().unwrap();
    assert_eq!(status.channel, Channel::Beta);
    let update = status.update.unwrap();
    assert_eq!(update.display, "Beta 10");
    assert_eq!((update.package, update.size), (PackageType::Update, 10));
    assert!(!update.is_downloaded);
    assert!(fixture.answers.installers().is_empty());
    fixture.set_installed(&"b".repeat(40), 43);
    assert_eq!(fixture.check(), None);
}

#[test]
fn a_chosen_channel_decides_which_builds_count() {
    let fixture = Fixture::new();
    let choose = |channel: &str| {
        let settings = format!(r#"{{"updates":{{"channel":"{channel}"}}}}"#);
        fs::write(fixture.updater.local.join("settings.json"), settings).unwrap();
    };
    fixture.download().unwrap();
    // There's no Nightly yet, so Beta 10 is the newest build here too.
    choose("nightly");
    assert!(
        fixture
            .updater
            .status()
            .unwrap()
            .update
            .unwrap()
            .is_downloaded
    );
    assert_eq!(fixture.check().unwrap().display, "Beta 10");
    choose("stable");
    assert_eq!(fixture.check(), None);
    assert_eq!(fixture.files(), Vec::<String>::new());
    choose("beta");
    assert!(fixture.check().is_some());
}

#[test]
fn each_channel_includes_the_more_stable_ones() {
    let answers = Answers::default();
    let release = |tag: &str| {
        format!(
            r#"{{"tag_name":"{tag}","draft":false,"body":"{tag}","assets":[
            {{"name":"update.json","state":"uploaded"}},{{"name":"update.json.sig","state":"uploaded"}}]}}"#
        )
    };
    answers.set(
        "https://api.github.com/repos/aileks/aeos/releases/tags/nightly",
        &release("nightly"),
    );
    let offered = |tags: [&str; 3], channel| {
        answers.set(LIST, &format!("[{}]", tags.map(release).join(",")));
        let offer = source::offer(&answers, channel).unwrap();
        let tag = |url: &String| url.rsplit('/').nth(1).unwrap().to_owned();
        offer.manifests.iter().map(tag).collect::<Vec<_>>()
    };
    let promoted = ["nightly", "v1.0.0-rc", "v1.0.0"];
    let next_beta = ["v1.1.0-beta.1", "nightly", "v1.0.0"];
    for (tags, channel, expected) in [
        (promoted, Channel::Stable, vec!["v1.0.0"]),
        (promoted, Channel::Beta, vec!["v1.0.0"]),
        (promoted, Channel::Nightly, vec!["v1.0.0", "nightly"]),
        (next_beta, Channel::Stable, vec!["v1.0.0"]),
        (next_beta, Channel::Beta, vec!["v1.1.0-beta.1"]),
        (
            next_beta,
            Channel::Nightly,
            vec!["v1.1.0-beta.1", "nightly"],
        ),
    ] {
        assert_eq!(offered(tags, channel), expected, "{channel:?}");
    }
}

#[test]
fn a_nightly_never_shows_the_notes_of_a_release_with_its_version() {
    let fixture = Fixture::new();
    let releases = r#"[{"tag_name":"v1.0.0-beta.10","draft":false,"body":"Ten","assets":[]}]"#;
    fixture.answers.set(LIST, releases);
    assert_eq!(fixture.check(), None);
    let session = fixture.updater.begin().unwrap();
    let mut build = Manifest::open(KEY, JSON.as_bytes(), SIGNED.as_bytes()).unwrap();
    assert_eq!(session.release_notes(&build), Some("Ten"));
    build.channel = Channel::Nightly;
    assert_eq!(session.release_notes(&build), None);
}

#[test]
fn confirmation_only_covers_the_displayed_build() {
    let fixture = Fixture::new();
    let update = fixture.download().unwrap().unwrap();
    let expected = format!("beta:{}:{}", update.version, update.commit);
    assert!(fixture.updater.prepare_for(Some(&expected)).is_ok());
    for other in [
        expected.replace("beta:", "nightly:"),
        expected.replace(&update.version, "1.0.0"),
        expected.replace(&update.commit, &"c".repeat(40)),
    ] {
        assert!(matches!(
            fixture.updater.prepare_for(Some(&other)),
            Err(Error::BuildChanged)
        ));
        assert!(matches!(
            fixture.updater.notes_for(Some(&other)),
            Err(Error::BuildChanged)
        ));
    }
}

#[test]
fn cleanup_requires_a_signed_manifest_before_removing_installers() {
    let missing = Fixture::new();
    missing.updater.status().unwrap();
    let folder = missing.updater.folder();
    fs::write(folder.join("unrelated.exe"), "keep").unwrap();
    fs::write(folder.join("download.partial"), "partial").unwrap();
    missing.updater.status().unwrap();
    assert!(!folder.join("download.partial").exists());
    assert_eq!(missing.files(), ["unrelated.exe"]);
    for corrupt in [false, true] {
        let fixture = Fixture::new();
        fixture.download().unwrap();
        let folder = fixture.updater.folder();
        fs::write(folder.join("unrelated.exe"), "keep").unwrap();
        fs::write(folder.join(FULL), "not the signed package").unwrap();
        if corrupt {
            fs::write(folder.join(SIGNATURE), "invalid").unwrap();
        }
        fixture.set_installed(&"b".repeat(40), 43);
        fixture.updater.status().unwrap();
        assert_eq!(fs::read(folder.join("unrelated.exe")).unwrap(), b"keep");
        assert_eq!(
            fs::read(folder.join(FULL)).unwrap(),
            b"not the signed package"
        );
        assert_eq!(folder.join(SMALL).exists(), corrupt);
    }
}

#[test]
fn a_download_is_reused_until_it_changes() {
    let fixture = Fixture::new();
    let mut seen = vec![];
    let status = fixture
        .updater
        .download(|received, size| seen.push((received, size)));
    assert!(status.unwrap().update.unwrap().is_downloaded);
    assert_eq!(seen, [(10, 10)]);
    assert_eq!(fixture.files(), [SMALL, "update.json", "update.json.sig"]);
    assert_eq!(fixture.answers.installers(), [SMALL]);
    assert!(fixture.check().unwrap().is_downloaded);
    fixture.download().unwrap();
    assert!(fixture.answers.installers().is_empty());
    fs::write(fixture.updater.folder().join(SMALL), "x64 updatE").unwrap();
    assert!(!fixture.check().unwrap().is_downloaded);
    fixture.download().unwrap();
    assert_eq!(fixture.answers.installers(), [SMALL]);
}

#[test]
fn a_changed_file_needs_the_full_installer() {
    let fixture = Fixture::new();
    fixture.download().unwrap();
    fs::write(fixture.updater.app.join("waku.msix"), "other").unwrap();
    assert!(matches!(
        fixture.updater.prepare(),
        Err(Error::WrongPackage)
    ));
    let update = fixture.download().unwrap().unwrap();
    assert_eq!(update.package, PackageType::Full);
    assert_eq!(fixture.files(), [FULL, "update.json", "update.json.sig"]);
    assert!(fixture.updater.prepare().is_ok());
}

#[test]
fn a_bad_answer_never_becomes_a_download() {
    let installer = format!("{RELEASE}/{SMALL}");
    let manifest = format!("{RELEASE}/update.json");
    for (url, answer, expected) in [
        (&installer, "x64 updatE", "Altered"),
        (&installer, "x64 update and more", "Altered"),
        (&installer, "x64", "Network"),
        (&installer, "offline", "Network"),
        (&manifest, "{}", "Untrusted"),
        (&manifest, "offline", "Network"),
    ] {
        let fixture = Fixture::new();
        fixture.answers.set(url, answer);
        let error = fixture.download().unwrap_err();
        assert!(
            format!("{error:?}").starts_with(expected),
            "{answer}: {error:?}"
        );
        assert!(matches!(
            fixture.updater.prepare(),
            Err(Error::NotDownloaded)
        ));
        let requests = fixture.answers.1.take();
        let waits = requests.iter().filter(|request| *request == "wait").count();
        assert_eq!(waits, if expected == "Network" { 2 } else { 0 }, "{answer}");
    }
}

#[test]
fn nothing_can_change_an_installer_between_the_check_and_setup() {
    let fixture = Fixture::new();
    fixture.download().unwrap();
    let ready = fixture.updater.prepare().unwrap();
    let path = ready.installer.clone();
    assert!(fs::write(&path, "x").is_err());
    assert!(fs::remove_file(&path).is_err());
    assert!(fs::rename(&path, path.with_extension("old")).is_err());
    assert!(matches!(fixture.updater.check(), Err(Error::Busy)));
    drop(ready);

    // Windows can still start a locked program.
    let program = fixture.root.join("where.exe");
    let system = env::var_os("SystemRoot").unwrap();
    fs::copy(Path::new(&system).join(r"System32\where.exe"), &program).unwrap();
    let _lock = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&program)
        .unwrap();
    assert!(Command::new(&program).arg("/?").output().is_ok());

    fs::write(&path, "x64 updatE").unwrap();
    assert!(matches!(fixture.updater.prepare(), Err(Error::Altered)));
}

#[test]
fn a_canceled_prompt_keeps_the_download() {
    let fixture = Fixture::new();
    fixture.download().unwrap();
    let ready = fixture.updater.prepare().unwrap();
    let result = fixture.updater.launch(ready, |_| Err(Error::Canceled));
    assert!(matches!(result, Err(Error::Canceled)));
    let update = fixture.check().unwrap();
    assert!(update.is_downloaded && update.failure.is_none());
}

/// Until setup creates its mutex, only the updater's lock keeps other commands from clearing the attempt.
#[test]
fn the_lock_lasts_until_setup_takes_over_or_ends() {
    static CHECKS: AtomicU32 = AtomicU32::new(0);
    let start = |arguments: &[&str]| {
        Command::new("ping.exe")
            .args(arguments)
            .stdout(Stdio::null())
            .spawn()
            .unwrap()
    };
    let mut fixture = Fixture::new();
    fixture.download().unwrap();
    let ready = fixture.updater.prepare().unwrap();
    fixture.updater.setup_is_running = || CHECKS.fetch_add(1, Ordering::Relaxed) >= 3;
    let mut setup = start(&["-n", "30", "127.0.0.1"]);
    let process = setup.as_handle().try_clone_to_owned().unwrap();
    fixture
        .updater
        .launch(ready, |_| Ok(Some(process)))
        .unwrap();
    let is_open = setup.try_wait().unwrap().is_none();
    setup.kill().unwrap();
    assert!(is_open);
    assert_eq!(CHECKS.load(Ordering::Relaxed), 4);

    fixture.updater.setup_is_running = || false;
    let ready = fixture.updater.prepare().unwrap();
    let mut setup = start(&["-n", "1", "127.0.0.1"]);
    let process = setup.as_handle().try_clone_to_owned().unwrap();
    fixture
        .updater
        .launch(ready, |_| Ok(Some(process)))
        .unwrap();
    assert!(setup.try_wait().unwrap().is_some());
}

#[test]
fn recovery_postpones_setup_and_keeps_the_download() {
    let fixture = Fixture::new();
    fixture.download().unwrap();
    let updater = &fixture.updater;
    let ready = updater.prepare().unwrap();
    let folder = updater.app.join("upgrade");
    fs::create_dir_all(&folder).unwrap();
    let marker = folder.join("state.txt");
    fs::write(&marker, "complete").unwrap();
    assert!(matches!(
        updater.launch(ready, |_| panic!("started setup during recovery")),
        Err(Error::RecoveryPending)
    ));
    for phase in ["started", "complete"] {
        fs::write(&marker, phase).unwrap();
        let status = updater.status().unwrap();
        assert!(status.recovery_pending);
        assert!(status.update.unwrap().is_downloaded);
        assert!(matches!(updater.prepare(), Err(Error::RecoveryPending)));
    }
    fs::remove_file(marker).unwrap();
    assert!(!updater.status().unwrap().recovery_pending);
    fixture.start_setup();
}

#[test]
fn a_rolled_back_update_says_why_it_failed() {
    let fixture = Fixture::new();
    let log = fixture.updater.app.join("setup.log");
    let failure = || fixture.check().unwrap().failure;
    // An old log isn't about this attempt.
    let rolled_back = "The agent did not stop\nSetup restored Aeos Beta 9.";
    fs::write(&log, rolled_back).unwrap();
    let yesterday = SystemTime::now() - Duration::from_secs(86400);
    let file = OpenOptions::new().write(true).open(&log).unwrap();
    file.set_modified(yesterday).unwrap();
    drop(file);
    fixture.download().unwrap();
    fixture.start_setup();
    assert_eq!(failure(), None);

    fixture.start_setup();
    let interrupted = fixture.updater.app.join("upgrade");
    fs::create_dir_all(&interrupted).unwrap();
    fs::write(interrupted.join("state.txt"), "started").unwrap();
    fs::write(&log, rolled_back).unwrap();
    assert_eq!(failure(), None);
    fs::remove_dir_all(interrupted).unwrap();
    assert_eq!(failure().unwrap(), "The agent did not stop");

    fixture.start_setup();
    let user_log = fixture.updater.local.join("setup.log");
    fs::write(
        &log,
        "User setup failed (exit code 1).\nSetup restored Aeos Beta 9.",
    )
    .unwrap();
    fs::write(user_log, "The shell reported an error: shell.qml:1\r\n").unwrap();
    assert_eq!(
        failure().unwrap(),
        "The shell reported an error: shell.qml:1"
    );

    let ready = fixture.updater.prepare().unwrap();
    let canceled = fixture.updater.launch(ready, |_| Err(Error::Canceled));
    assert!(canceled.is_err());
    assert!(failure().is_some());

    // Setup closes before it changes anything.
    let file = OpenOptions::new().write(true).open(&log).unwrap();
    file.set_modified(yesterday).unwrap();
    drop(file);
    fixture.start_setup();
    assert_eq!(failure(), None);

    // The next attempt works.
    fixture.start_setup();
    fixture.set_installed(COMMIT, 42);
    assert_eq!(fixture.check(), None);
    assert_eq!(fixture.files(), Vec::<String>::new());
    fixture.set_installed(&"a".repeat(40), 41);
    assert_eq!(failure(), None);
}

#[test]
fn updates_leave_a_waku_the_user_installed_alone() {
    let mut fixture = Fixture::new();
    fixture.updater.waku = Some("0.13.5".to_owned());
    fixture.download().unwrap();
    assert_eq!(fixture.check().unwrap().needs_waku.unwrap(), "0.13.4");
    assert!(matches!(
        fixture.updater.prepare(),
        Err(Error::NeedsWaku(_))
    ));
    let receipt = fixture.updater.local.join("installation.json");
    fs::write(receipt, r#"{"package":"JanDeDobbeleer.Waku_0.13.5.0"}"#).unwrap();
    assert!(fixture.check().unwrap().needs_waku.is_none());
    assert!(fixture.updater.prepare().is_ok());
}

#[test]
fn only_an_idle_official_installation_updates() {
    let mut fixture = Fixture::new();
    fixture.updater.setup_is_running = || true;
    assert!(matches!(fixture.updater.check(), Err(Error::Busy)));
    fixture.updater.setup_is_running = || false;
    let build = fixture.updater.app.join("build.json");
    let development = r#"{"channel":"dev","version":"1.0.0-beta.9","display":"Development",
        "commit":null,"order":null,"architecture":"x64"}"#;
    fs::write(&build, development).unwrap();
    assert!(matches!(fixture.updater.check(), Err(Error::NotOfficial)));
    fs::remove_file(build).unwrap();
    assert!(matches!(fixture.updater.check(), Err(Error::NotOfficial)));
}

#[test]
fn status_describes_the_last_check_without_the_network() {
    let fixture = Fixture::new();
    let status = fixture.updater.status().unwrap();
    assert_eq!((status.checked, status.has_stable), (None, false));
    assert!(status.update.is_none() && status.signed_in.is_some());
    let before = now();
    fixture.check().unwrap();
    let update = fixture.updater.status().unwrap().update.unwrap();
    assert_eq!((&*update.display, update.is_downloaded), ("Beta 10", false));
    fixture.download().unwrap();
    fixture.answers.1.take();
    let status = fixture.updater.status().unwrap();
    assert!(status.checked.unwrap() >= before);
    assert!(status.update.unwrap().is_downloaded);
    assert!(fixture.answers.1.take().is_empty());
    // A new channel hasn't been checked. Nightly offers Beta 10 too, and Stable doesn't.
    let settings = fixture.updater.local.join("settings.json");
    for (channel, is_offered) in [("nightly", true), ("stable", false)] {
        let chosen = format!(r#"{{"updates":{{"channel":"{channel}"}}}}"#);
        fs::write(&settings, chosen).unwrap();
        let status = fixture.updater.status().unwrap();
        assert_eq!(
            (status.checked, status.update.is_some()),
            (None, is_offered)
        );
    }
}

#[test]
fn a_failed_check_does_not_count_as_a_check() {
    let fixture = Fixture::new();
    fixture.answers.set(LIST, "offline");
    assert!(fixture.updater.check().unwrap_err().is_temporary());
    assert_eq!(fixture.updater.status().unwrap().checked, None);
}

#[test]
fn a_manifest_counts_only_once_it_and_its_signature_are_uploaded() {
    for name in ["update.json", "update.json.sig"] {
        let fixture = Fixture::new();
        let list = String::from_utf8(fixture.answers.0.borrow()[LIST].clone()).unwrap();
        let uploading = list.replace(
            &format!(r#""{name}","state":"uploaded""#),
            &format!(r#""{name}","state":"starter""#),
        );
        assert_ne!(uploading, list);
        fixture.answers.set(LIST, &uploading);
        assert_eq!(fixture.check(), None, "{name}");
    }
}

#[test]
fn a_missing_release_file_does_not_hide_the_update() {
    let manifest = format!("{RELEASE}/update.json");
    let signature = format!("{manifest}.sig");
    for url in [LIST, &manifest, &signature] {
        let fixture = Fixture::new();
        fixture.download().unwrap();
        let before = fixture.updater.status().unwrap();
        fixture.answers.0.borrow_mut().remove(url);
        let error = fixture.updater.check().unwrap_err();
        assert!(error.is_temporary(), "{url}: {error:?}");
        assert_eq!(fixture.updater.status().unwrap(), before, "{url}");
        assert!(fixture.updater.prepare().is_ok(), "{url}");
    }
}

#[test]
fn a_locked_file_does_not_invalidate_the_download() {
    let fixture = Fixture::new();
    fixture.download().unwrap();
    let files = fixture.files();
    for name in [SIGNATURE, MANIFEST, SMALL] {
        let lock = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(fixture.updater.folder().join(name))
            .unwrap();
        let error = fixture.updater.status().unwrap_err();
        assert!(error.is_temporary(), "{name}: {error:?}");
        assert!(fixture.updater.download(|_, _| {}).is_err(), "{name}");
        assert_eq!(fixture.files(), files, "{name}");
        drop(lock);
        assert!(fixture.updater.prepare().is_ok(), "{name}");
    }
}

#[test]
fn a_final_release_makes_stable_available_on_every_channel() {
    let fixture = Fixture::new();
    let draft = r#"[{"tag_name":"v1.0.0","draft":true,"assets":[]}]"#;
    fixture.answers.set(LIST, draft);
    assert!(!fixture.updater.check().unwrap().has_stable);
    fixture.answers.set(LIST, &draft.replace("true", "false"));
    assert!(fixture.updater.check().unwrap().has_stable);
    assert!(fixture.updater.status().unwrap().has_stable);
}

#[test]
fn the_install_prompt_keeps_the_notes_from_the_download() {
    let fixture = Fixture::new();
    let releases = r#"[{"tag_name":"v1.0.0-beta.10","draft":false,"body":"Ten","assets":[
            {"name":"update.json","state":"uploaded"},{"name":"update.json.sig","state":"uploaded"}
        ]}]"#;
    fixture.answers.set(LIST, releases);
    let update = fixture.download().unwrap().unwrap();
    fixture.answers.1.take();
    fixture.answers.set(
        "https://api.github.com/repos/aileks/aeos/releases/tags/v1.0.0-beta.10",
        "offline",
    );
    assert_eq!(fixture.updater.notes().unwrap(), "Ten");
    assert_eq!(update.notes.as_deref(), Some("Ten"));
    assert_eq!(fixture.updater.status().unwrap().update.unwrap(), update);
    assert!(fixture.answers.1.take().is_empty());

    // A different tag pointing at the same signed manifest can't supply its notes.
    let other = RELEASE.replace("beta.10", "beta.11");
    fixture.answers.set(&format!("{other}/update.json"), JSON);
    fixture
        .answers
        .set(&format!("{other}/update.json.sig"), SIGNED);
    fixture
        .answers
        .set(LIST, &releases.replace("beta.10", "beta.11"));
    assert!(fixture.check().unwrap().notes.is_none());
}

#[test]
fn notes_come_from_the_release_and_are_optional() {
    let fixture = Fixture::new();
    fixture.check().unwrap();
    assert_eq!(fixture.updater.notes().unwrap(), "");
    let url = "https://api.github.com/repos/aileks/aeos/releases/tags/v1.0.0-beta.10";
    fixture
        .answers
        .set(url, r####"{"body":"### Fixes\n\n- One"}"####);
    assert_eq!(fixture.updater.notes().unwrap(), "### Fixes\n\n- One");
    fixture.answers.set(url, "offline");
    assert!(fixture.updater.notes().is_err());
    assert!(fixture.check().is_some());
}

#[test]
fn without_an_update_notes_describe_the_installed_release() {
    let fixture = Fixture::new();
    let url = "https://api.github.com/repos/aileks/aeos/releases/tags/v1.0.0-beta.9";
    fixture.answers.set(url, r#"{"body":"Nine"}"#);
    assert_eq!(fixture.updater.notes().unwrap(), "Nine");
}

#[test]
fn an_installed_nightly_lists_the_changes_since_the_build_it_replaced() {
    let fixture = Fixture::new();
    let notes = || fixture.updater.notes().unwrap();
    // Beta 11 is still a draft.
    fixture.set_changes("v1.0.0-beta.10", "one", "fix: since beta 10");
    fixture.set_nightly("one");
    assert_eq!(notes(), "### Fixes\n\n- Since beta 10");
    fixture.set_changes("one", "two", "feat: since one");
    fixture.set_nightly("two");
    assert_eq!(notes(), "### New Features\n\n- Since one");
    assert_eq!(notes(), "### New Features\n\n- Since one");
    // Going back to an older build adds nothing to the one it replaced.
    fixture.set_changes("two", "one", "");
    fixture.set_nightly("one");
    assert_eq!(notes(), "### Fixes\n\n- Since beta 10");
    let page = "https://api.github.com/repos/aileks/aeos/compare/two...one?per_page=100&page=1";
    fixture.answers.set(page, "offline");
    assert!(fixture.updater.notes().unwrap_err().is_temporary());
}

#[test]
fn nightly_changes_cover_every_page_without_merges() {
    let answers = Answers::default();
    let entry = |message: &str, parents: &str| {
        format!(r#"{{"commit":{{"message":"{message}"}},"parents":[{parents}]}}"#)
    };
    let page = |number: u32, entries: Vec<String>| {
        let url = "https://api.github.com/repos/aileks/aeos/compare/a...b?per_page=100";
        let commits = entries.join(",");
        let json = format!(r#"{{"commits":[{commits}]}}"#);
        answers.set(&format!("{url}&page={number}"), &json);
    };
    page(1, vec![entry("fix: one\\n\\ndetails", "{}"); 100]);
    page(
        2,
        vec![entry("Merge dev", "{},{}"), entry("feat: two", "{}")],
    );
    let changes = source::changes(&answers, "a", "b").unwrap();
    assert_eq!(changes.len(), 101);
    assert_eq!((&*changes[0], &*changes[100]), ("fix: one", "feat: two"));
    assert!(source::changes(&answers, "x", "b").is_err());
}
