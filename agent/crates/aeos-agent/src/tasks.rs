//! Starts Aeos's own scheduled tasks. Setup fixes what each one runs and as whom, so either side can start the
//! other without passing it a program or its own rights.

use crate::{Result, join_multithreaded_apartment};
use std::{
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::System::{
        Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        TaskScheduler::{
            IExecAction, IRegisteredTask, ITaskService, TASK_STATE_RUNNING, TaskScheduler,
        },
        Variant::VARIANT,
    },
    core::{BSTR, Interface},
};

/// Runs elevated.
pub(crate) const AGENT: &str = "Aeos agent";
pub(crate) const SUPERVISOR: &str = "Aeos shell";
/// Runs Explorer as the normal user, for when the supervisor can't. Explorer ends if this task is stopped.
pub(crate) const DESKTOP: &str = "Aeos desktop";
pub(crate) const WAKU: &str = "waku";

/// How long Task Scheduler gets to notice that the last run ended.
const READY_WAIT: Duration = Duration::from_secs(5);

fn task(name: &str) -> Result<IRegisteredTask> {
    join_multithreaded_apartment()?;
    let none = VARIANT::default();
    unsafe {
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        service.Connect(&none, &none, &none, &none)?;
        Ok(service
            .GetFolder(&BSTR::from(r"\"))?
            .GetTask(&BSTR::from(name))?)
    }
}

pub(crate) fn is_running(name: &str) -> Result<bool> {
    Ok(unsafe { task(name)?.State()? } == TASK_STATE_RUNNING)
}

/// The program and arguments that setup gave the task.
pub(crate) fn command(name: &str) -> Result<(String, String)> {
    let (mut program, mut arguments) = (BSTR::new(), BSTR::new());
    unsafe {
        let actions = task(name)?.Definition()?.Actions()?;
        let action: IExecAction = actions.get_Item(1)?.cast()?;
        action.Path(&mut program)?;
        action.Arguments(&mut arguments)?;
    }
    Ok((
        String::from_utf16_lossy(&program),
        String::from_utf16_lossy(&arguments),
    ))
}

/// The program the task started. Works even if that program is frozen.
pub(crate) fn process_id(name: &str) -> Result<Option<u32>> {
    unsafe {
        let runs = task(name)?.GetInstances(0)?;
        if runs.Count()? == 0 {
            return Ok(None);
        }
        let pid = runs.get_Item(&VARIANT::from(1))?.EnginePID()?;
        Ok((pid != 0).then_some(pid))
    }
}

/// Windows accepts but ignores this while the last run is still ending.
pub(crate) fn run(name: &str) -> Result<()> {
    task(name)
        .and_then(|task| Ok(unsafe { task.Run(&VARIANT::default()) }.map(drop)?))
        .map_err(|error| format!("Couldn't start the \"{name}\" task: {error}").into())
}

/// Lets the last run end first.
pub(crate) fn start(name: &str) -> Result<()> {
    let deadline = Instant::now() + READY_WAIT;
    while is_running(name).unwrap_or(false) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
    run(name)
}

/// Ends only the program the task started. Task Scheduler doesn't restart it.
pub(crate) fn stop(name: &str) -> Result<()> {
    unsafe { task(name)?.Stop(0)? };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_task_is_an_error() {
        let error = start("Aeos test task that doesn't exist").unwrap_err();
        assert!(error.to_string().starts_with("Couldn't start"));
    }
}
