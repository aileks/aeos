use super::*;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    io::Cursor,
    process::{self, Command},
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
        let mut names: Vec<_> = names.filter(|name| name != "lock").collect();
        names.sort();
        names
    }

    fn start_setup(&self) {
        let ready = self.updater.prepare().unwrap();
        self.updater.launch(ready, |_| Ok(())).unwrap();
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
fn a_chosen_channel_decides_where_to_look() {
    let fixture = Fixture::new();
    let choose = |channel: &str| {
        let settings = format!(r#"{{"updates":{{"channel":"{channel}"}}}}"#);
        fs::write(fixture.updater.local.join("settings.json"), settings).unwrap();
    };
    fixture.download().unwrap();
    choose("stable");
    assert_eq!(fixture.check(), None);
    assert_eq!(fixture.files(), Vec::<String>::new());
    // The Nightly release doesn't exist yet.
    choose("nightly");
    assert_eq!(fixture.check(), None);
    choose("beta");
    assert!(fixture.check().is_some());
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

    // The next attempt works.
    fixture.start_setup();
    fixture.set_installed(COMMIT, 42);
    assert_eq!(fixture.check(), None);
    assert_eq!(fixture.files(), ["state.json"]);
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
