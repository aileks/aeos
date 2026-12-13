mod catalog;
mod identity;
mod journal;
mod keys;
mod pipe;
mod restore;
mod wallpaper;

use aeos_agent_core::{CATALOG, Change, Request};
use serde_json::{Value, json};
use std::error::Error;
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub use pipe::{send, serve};

fn execute(request: Request) -> Result<Value> {
    let mut state = journal::State::load()?;
    match request {
        Request::PrepareWallpaper(path) => {
            return Ok(json!({"ok":true,"current":state.prepare_wallpaper(&path)?}));
        }
        Request::ConfirmWallpaper => state.confirm_wallpaper()?,
        Request::Status => {
            let mut changes = vec![];
            for change in CATALOG {
                let value = catalog::read(change)?;
                let recorded = state.entries.get(&change);
                changes.push(json!({"change":change,"recorded":recorded.is_some(),
                    "applied":recorded.is_some_and(|entry|entry.applied == value)}));
            }
            return Ok(
                json!({"ok":true,"changes":changes,"wallpaperRecorded":state.entries.contains_key(&Change::Wallpaper)}),
            );
        }
        Request::Notifications => {
            return Ok(
                json!({"ok":true, "bannersDisabled":false, "durationMs":catalog::message_duration_ms()?}),
            );
        }
        Request::Keys => return Ok(keys::status()),
        Request::ReloadKeys => return Ok(keys::reload()),
        Request::Apply(change) if !CATALOG.contains(&change) => {
            return Err("This change cannot be applied as a switch".into());
        }
        Request::Apply(change) => state.change(
            change,
            aeos_agent_core::apply(catalog::read(change)?, state.entries.get(&change)),
        )?,
        Request::Revert(change) => state.undo(change)?,
        Request::RevertAll => {
            let changes: Vec<Change> = state.entries.keys().copied().collect();
            let mut errors = vec![];
            for change in changes {
                if let Err(error) = state.undo(change) {
                    errors.push(format!("{change:?}: {error}"));
                }
            }
            if !errors.is_empty() {
                return Err(errors.join(", ").into());
            }
        }
    }
    Ok(json!({"ok":true}))
}

pub fn offline_revert() -> Result<Value> {
    if !identity::elevated() {
        return Err("Run offline recovery as administrator".into());
    }
    let _lock = identity::single_instance()?;
    execute(Request::RevertAll)
}
