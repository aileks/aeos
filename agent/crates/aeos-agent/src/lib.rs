mod catalog;
mod drag;
mod floats;
mod identity;
mod journal;
mod keys;
mod pipe;
mod restore;
mod wallpaper;

use aeos_agent_core::{CATALOG, Change, Group, Request};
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
                changes.push(json!({"change":change,"group":change.group(),
                    "windowsKey":aeos_agent_core::keys::is_windows_key(change),
                    "recorded":recorded.is_some(),
                    "applied":recorded.map_or(change.target(&value) == value,
                        |entry| entry.applied == value)}));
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
        Request::RestartKeys => return keys::restart(),
        Request::Apply(change) if !CATALOG.contains(&change) => {
            return Err("This change cannot be applied as a switch".into());
        }
        Request::Apply(change) => apply(&mut state, change)?,
        Request::Revert(change) => state.undo(change)?,
        Request::ApplyGroup(group) => {
            let defaults = group_changes(group)
                .into_iter()
                .filter(|change| change.in_group_default())
                .collect();
            for_each(defaults, |change| apply(&mut state, change))?
        }
        Request::RevertGroup(group) => for_each(group_changes(group), |c| state.undo(c))?,
        Request::RevertAll => {
            let changes: Vec<Change> = state.entries.keys().copied().collect();
            for_each(changes, |change| state.undo(change))?;
        }
    }
    Ok(json!({"ok":true}))
}

fn apply(state: &mut journal::State, change: Change) -> Result<()> {
    if let Some(other) = change.excludes() {
        state.undo(other)?;
    }
    let step = aeos_agent_core::apply(change, catalog::read(change)?, state.entries.get(&change));
    state.change(change, step)
}

fn group_changes(group: Group) -> Vec<Change> {
    CATALOG
        .into_iter()
        .filter(|change| change.group() == Some(group))
        .collect()
}

/// Runs every step, then reports all failures together, so one conflict doesn't stop the rest.
fn for_each(changes: Vec<Change>, mut step: impl FnMut(Change) -> Result<()>) -> Result<()> {
    let errors: Vec<String> = changes
        .into_iter()
        .filter_map(|change| step(change).err().map(|e| format!("{change:?}: {e}")))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(", ").into())
    }
}

pub fn offline_revert() -> Result<Value> {
    if !identity::elevated() {
        return Err("Run offline recovery as administrator".into());
    }
    let _lock = identity::single_instance()?;
    execute(Request::RevertAll)
}
