use crate::{hex, manifest::Requirements};
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};

/// The large files an update package leaves out, as they are on this PC. `None` means missing or
/// unreadable, which never matches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Assets {
    /// Version of the installed waku package, such as `0.13.4`.
    pub waku: Option<String>,
    pub waku_package: Option<String>,
    pub font: Option<String>,
    pub wallpapers: Option<String>,
}

impl Assets {
    /// Hashes the files in the installation folder. The installer checks them again before it relies
    /// on them.
    pub fn read(app: &Path, waku: Option<String>) -> Self {
        Self {
            waku,
            waku_package: file_hash(&app.join("waku.msix")).ok(),
            font: file_hash(&app.join("IosevkaNerdFont-Regular.ttf")).ok(),
            wallpapers: folder_hash(&app.join("shell").join("wallpapers")).ok(),
        }
    }

    pub(crate) fn meet(&self, waku: &str, requires: &Requirements) -> bool {
        self.waku.as_deref() == Some(waku)
            && self.waku_package.as_ref() == Some(&requires.waku_package)
            && self.font.as_ref() == Some(&requires.font)
            && self.wallpapers.as_ref() == Some(&requires.wallpapers)
    }
}

pub(crate) fn file_hash(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut buffer = vec![0; 1 << 16];
    let mut hasher = Sha256::new();
    loop {
        match io::Read::read(&mut file, &mut buffer)? {
            0 => return Ok(hex(hasher.finalize())),
            read => hasher.update(&buffer[..read]),
        }
    }
}

/// The same hash as `Get-FolderHash` in installer/assets.ps1.
fn folder_hash(folder: &Path) -> io::Result<String> {
    let mut lines = vec![];
    let mut folders = vec![(folder.to_owned(), String::new())];
    while let Some((folder, prefix)) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            if entry.file_type()?.is_dir() {
                folders.push((entry.path(), format!("{name}/")));
            } else {
                lines.push(format!("{name} {}", file_hash(&entry.path())?));
            }
        }
    }
    lines.sort();
    Ok(hex(Sha256::digest(lines.join("\n"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_hashes_match_the_installer() {
        let folder = std::env::temp_dir().join(format!("aeos-update-{}", std::process::id()));
        fs::create_dir_all(folder.join("b").join("c")).unwrap();
        for (name, text) in [("b/c/one.png", "one"), ("b/two.png", "two"), ("a.png", "")] {
            fs::write(folder.join(name), text).unwrap();
        }
        let hash = folder_hash(&folder);
        fs::remove_dir_all(&folder).unwrap();
        // installer/test-setup.ps1 expects the same value for these files.
        assert_eq!(
            hash.unwrap(),
            "1768F055C45382B3DC0219827388AC0AC949C547BBBEC17ACCA532EA3C0103C4"
        );
        assert_eq!(Assets::read(&folder, None), Assets::default());
    }
}
