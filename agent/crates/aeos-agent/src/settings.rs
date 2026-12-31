//! Parse untrusted settings independently so an invalid section falls back to its own defaults.

use crate::log::Level;
use aeos_agent_core::{
    keys::{Modifier, Overrides},
    tiling::{Tiling, TilingSettings},
};
use serde_json::Value;
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// Bound memory use for IDs from untrusted settings.
const MAX_ID_LENGTH: usize = 64;

/// The user's settings. A missing file means the defaults.
fn read_file() -> Result<Value, String> {
    match std::env::var_os("LOCALAPPDATA") {
        Some(folder) => read_from(&PathBuf::from(folder).join(r"aeos\settings.json")),
        None => Ok(Value::Null),
    }
}

fn read_from(path: &Path) -> Result<Value, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Value::Null),
        Err(e) => return Err(format!("Can't read settings.json: {e}")),
    };
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(settings) if settings.is_object() => Ok(settings),
        Ok(_) => Err("settings.json must hold an object".into()),
        Err(e) => Err(format!("settings.json is invalid: {e}")),
    }
}

pub struct Keys {
    pub modifier: Modifier,
    pub overrides: Overrides,
    /// Shell action ids, in file order.
    pub shell: Vec<String>,
    /// What Win does by itself without Explorer, which otherwise opens Start.
    pub win_tap_opens_launcher: bool,
    pub error: Option<String>,
}

fn shell_ids(settings: &Value) -> Result<Vec<String>, String> {
    let Some(actions) = settings.get("shellActions") else {
        return Ok(vec![]);
    };
    let actions = actions
        .as_object()
        .ok_or("shellActions must be an object")?;
    actions
        .keys()
        .map(|id| {
            let valid = !id.is_empty()
                && id.len() <= MAX_ID_LENGTH
                && id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
            valid
                .then(|| id.clone())
                .ok_or_else(|| format!("Invalid shell action id {id:?}"))
        })
        .collect()
}

/// How much to log. Fails if the file can't be read, because the user may have disabled logging there.
pub fn log_level() -> Result<Level, String> {
    Ok(log_level_from(&read_file()?))
}

fn log_level_from(settings: &Value) -> Level {
    serde_json::from_value(settings["logs"]["level"].clone()).unwrap_or_default()
}

pub fn is_app(id: &str) -> bool {
    read_file().is_ok_and(|settings| settings["shellActions"][id]["type"] == "app")
}

/// Shortcut settings. Fails only if the whole file can't be read.
pub fn keys() -> Result<Keys, String> {
    let settings = read_file()?;
    let section = &settings["keys"];
    let modifier = serde_json::from_value(section["modifier"].clone()).unwrap_or_default();
    let mut error = None;
    let overrides = match section.get("bindings") {
        None => Overrides::new(),
        Some(bindings) => serde_json::from_value(bindings.clone()).unwrap_or_else(|e| {
            error = Some(format!("Custom shortcuts are invalid: {e}"));
            Overrides::new()
        }),
    };
    let shell = shell_ids(&settings).unwrap_or_else(|e| {
        error = Some(e);
        vec![]
    });
    Ok(Keys {
        modifier,
        overrides,
        shell,
        win_tap_opens_launcher: section["winTap"] == "launcher",
        error,
    })
}

/// Tiling settings, or the defaults and why the file's settings were refused. Fails only if the
/// whole file can't be read.
pub fn tiling() -> Result<(Tiling, Option<String>), String> {
    Ok(tiling_from(&read_file()?))
}

fn tiling_from(settings: &Value) -> (Tiling, Option<String>) {
    let Some(section) = settings.get("tiling") else {
        return (Tiling::default(), None);
    };
    match serde_json::from_value::<TilingSettings>(section.clone())
        .map_err(|e| e.to_string())
        .and_then(Tiling::read)
    {
        Ok((tiling, skipped)) if skipped.is_empty() => (tiling, None),
        Ok((tiling, skipped)) => (
            tiling,
            Some(format!(
                "Some tiling rules are ignored: {}",
                skipped.join("; ")
            )),
        ),
        Err(e) => (
            Tiling::default(),
            Some(format!("Tiling settings are invalid: {e}")),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn logging_is_basic_until_the_user_changes_it() {
        for (settings, expected) in [
            (Value::Null, Level::Basic),
            (json!({"logs":{}}), Level::Basic),
            (json!({"logs":{"level":"disabled"}}), Level::Disabled),
            (json!({"logs":{"level":"detailed"}}), Level::Detailed),
            (json!({"logs":{"level":"loud"}}), Level::Basic),
        ] {
            assert_eq!(log_level_from(&settings), expected, "{settings}");
        }
    }

    #[test]
    fn only_a_missing_file_means_the_defaults() -> crate::Result<()> {
        let folder = std::env::temp_dir().join(format!("aeos-settings-{}", std::process::id()));
        fs::create_dir(&folder)?;
        let path = folder.join("settings.json");
        let missing = read_from(&path);
        let folder_instead = read_from(&folder);
        fs::write(&path, r#"{"keys":{"modifier":"alt"}}"#)?;
        let valid = read_from(&path);
        let mut refused = vec![];
        for text in ["", "{\"keys\":", "[]", "null"] {
            fs::write(&path, text)?;
            refused.push(read_from(&path));
        }
        fs::remove_dir_all(&folder)?;
        assert_eq!(missing, Ok(Value::Null));
        assert!(folder_instead.is_err());
        assert_eq!(valid?["keys"]["modifier"], "alt");
        assert!(refused.iter().all(Result::is_err), "{refused:?}");
        Ok(())
    }
}
