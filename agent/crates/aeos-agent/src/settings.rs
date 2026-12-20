//! Reads what the agent needs from the user's settings: keys modifier, custom shortcuts, shell
//! action ids, and tiling. The file is untrusted. Each part is parsed strictly. A failed part keeps
//! the defaults and reports why.

use aeos_agent_core::{
    keys::{Modifier, Overrides},
    tiling::{Tiling, TilingSettings},
};
use serde_json::Value;
use std::{fs, path::PathBuf};

/// Longer ids are refused, so a broken file can't make the agent hold much.
const MAX_ID_LENGTH: usize = 64;

fn read_file() -> Value {
    let Some(folder) = std::env::var_os("LOCALAPPDATA") else {
        return Value::Null;
    };
    fs::read(PathBuf::from(folder).join(r"aeos\settings.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Value::Null)
}

pub struct Keys {
    pub modifier: Modifier,
    pub overrides: Overrides,
    /// Shell action ids, in file order.
    pub shell: Vec<String>,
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

/// Whether a shell action starts an app rather than running a command.
pub fn is_app(id: &str) -> bool {
    read_file()["shellActions"][id]["type"] == "app"
}

pub fn keys() -> Keys {
    let settings = read_file();
    let section = &settings["keys"];
    // Unknown modifier means the default, as before custom shortcuts.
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
    Keys {
        modifier,
        overrides,
        shell,
        error,
    }
}

/// Tiling settings, or the defaults and why the file's settings were refused.
pub fn tiling() -> (Tiling, Option<String>) {
    let settings = read_file();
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
