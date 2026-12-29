//! Collects every log in one zip for a bug report. This runs in aeosctl, as the user.

use crate::{Result, log, restore, status};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};
use windows::Win32::{
    System::{Com::CoTaskMemFree, SystemInformation::GetLocalTime},
    UI::Shell::{FOLDERID_Downloads, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
};

/// Inno Setup writes a log for each installer the user runs, not only for Aeos.
const SETUP_LOGS: usize = 3;

pub fn save() -> Result<Value> {
    let local = PathBuf::from(env::var("LOCALAPPDATA")?).join("aeos");
    let program = PathBuf::from(env::var("ProgramFiles")?).join("aeos");
    let mut files: Vec<(PathBuf, String)> = vec![
        (program.join("setup.log"), "setup/setup.log".into()),
        (local.join("setup.log"), "setup/user-setup.log".into()),
        (program.join("build.json"), "setup/build.json".into()),
        (local.join(r"update\state.json"), "setup/update.json".into()),
    ];
    for (index, path) in setup_logs(&env::temp_dir()).into_iter().enumerate() {
        files.push((path, format!("setup/installer-{}.log", index + 1)));
    }
    files.extend(runtime_logs(&log::folder()?));
    let time = unsafe { GetLocalTime() };
    let name = format!(
        "aeos-logs-{:04}-{:02}-{:02}-{:02}{:02}{:02}.zip",
        time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
    );
    let archive = downloads()?.join(name);
    let summary = serde_json::to_string_pretty(&status())?;
    write_archive(&archive, &files, &summary)?;
    Ok(json!({"ok":true, "path":archive}))
}

fn runtime_logs(folder: &Path) -> Vec<(PathBuf, String)> {
    let mut logs = Vec::new();
    for name in ["agent.log", "shell.log", "waku.log"] {
        for suffix in ["", ".1", ".2", ".3"] {
            let file = format!("{name}{suffix}");
            logs.push((folder.join(&file), file));
        }
    }
    logs
}

/// The newest logs of Aeos's own installers.
fn setup_logs(folder: &Path) -> Vec<PathBuf> {
    let mut logs: Vec<(SystemTime, PathBuf)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with("Setup Log ") && name.ends_with(".txt")
        })
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .filter(|(_, path)| {
            fs::read(path)
                .is_ok_and(|text| String::from_utf8_lossy(&text).contains(r"\aeos\aeosctl.exe"))
        })
        .collect();
    logs.sort();
    logs.into_iter()
        .rev()
        .map(|(_, path)| path)
        .take(SETUP_LOGS)
        .collect()
}

fn downloads() -> Result<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None)?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        Ok(text?.into())
    }
}

/// Copies the files first, because tar can't open a log that waku still writes. Skips missing ones.
fn write_archive(archive: &Path, files: &[(PathBuf, String)], summary: &str) -> Result<()> {
    let folder = env::temp_dir().join(format!("aeos-logs-{}", std::process::id()));
    fs::create_dir(&folder)?;
    let result = (|| {
        fs::create_dir(folder.join("setup"))?;
        fs::write(folder.join("status.json"), summary)?;
        for (from, to) in files {
            if from.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
                fs::copy(from, folder.join(to))?;
            }
        }
        // File Explorer can't read names that start with "./", which tar adds for a whole folder.
        let names = fs::read_dir(&folder)?
            .map(|entry| Ok(entry?.file_name()))
            .collect::<Result<Vec<_>>>()?;
        // Windows' own tar picks the format from the file name.
        let output = Command::new(format!(r"{}\System32\tar.exe", restore::windows_folder()?))
            .args(["-a", "-c", "-f"])
            .arg(archive)
            .arg("-C")
            .arg(&folder)
            .args(names)
            .output()?;
        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Couldn't save the logs: {}", error.trim()).into());
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&folder);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn a_zip_holds_open_logs_and_skips_missing_ones() -> Result<()> {
        let folder = env::temp_dir().join(format!("aeos-archive-test-{}", std::process::id()));
        fs::create_dir(&folder)?;
        let mut open = fs::File::create(folder.join("waku.log"))?;
        open.write_all(b"line")?;
        let archive = folder.join("logs.zip");
        for name in [
            "status.json",
            "private.txt",
            "agent.log.3",
            "agent.log.4",
            "other.log",
        ] {
            fs::write(folder.join(name), "test")?;
        }
        let files = runtime_logs(&folder);
        let saved = write_archive(&archive, &files, "{}");
        let report = Command::new("tar.exe")
            .arg("-xOf")
            .arg(&archive)
            .arg("status.json")
            .output();
        let start = fs::read(&archive).map(|zip| zip[..2].to_vec());
        let listed = Command::new("tar.exe").arg("-tf").arg(&archive).output();
        drop(open);
        fs::remove_dir_all(&folder)?;
        saved?;
        assert_eq!(report?.stdout, b"{}");
        assert_eq!(start?, b"PK");
        let listed = String::from_utf8(listed?.stdout)?;
        let mut names: Vec<_> = listed.lines().collect();
        names.sort_unstable();
        assert_eq!(names, ["agent.log.3", "setup/", "status.json", "waku.log"]);
        Ok(())
    }

    #[test]
    fn only_the_newest_aeos_installer_logs_count() -> Result<()> {
        let folder = env::temp_dir().join(format!("aeos-setup-logs-{}", std::process::id()));
        fs::create_dir(&folder)?;
        let own = r"Dest filename: C:\Program Files\aeos\aeosctl.exe";
        for (name, text) in [
            ("Setup Log 2026-12-24 #001.txt", own),
            ("Setup Log 2026-12-24 #002.txt", "Another program"),
            ("notes.txt", own),
        ] {
            fs::write(folder.join(name), text)?;
        }
        let found = setup_logs(&folder);
        fs::remove_dir_all(&folder)?;
        assert_eq!(found, [folder.join("Setup Log 2026-12-24 #001.txt")]);
        Ok(())
    }
}
