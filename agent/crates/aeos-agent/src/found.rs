use crate::{Result, wmi};
use aeos_agent_core::debloat::Found;
use std::{
    env,
    path::Path,
    sync::{Arc, Condvar, LazyLock, Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};
use windows::{Win32::System::Wmi::*, core::BSTR};
use windows_registry::LOCAL_MACHINE;

pub fn found() -> Found {
    Found {
        edge: installed(&[
            (
                "ProgramFiles(x86)",
                r"Microsoft\Edge\Application\msedge.exe",
            ),
            ("ProgramFiles", r"Microsoft\Edge\Application\msedge.exe"),
        ]),
        recall: has_recall(),
        onedrive: installed(&[
            ("LOCALAPPDATA", r"Microsoft\OneDrive\OneDrive.exe"),
            ("ProgramFiles", r"Microsoft OneDrive\OneDrive.exe"),
            ("ProgramFiles(x86)", r"Microsoft OneDrive\OneDrive.exe"),
        ]),
    }
}

fn installed(places: &[(&str, &str)]) -> bool {
    places.iter().any(|(variable, file)| {
        env::var_os(variable).is_some_and(|folder| Path::new(&folder).join(file).is_file())
    })
}

/// Windows usually answers in under a second.
const QUERY_WAIT: Duration = Duration::from_secs(10);

fn has_recall() -> Option<bool> {
    static RECALL: LazyLock<Arc<SlowQuery>> = LazyLock::new(Arc::default);
    RECALL.get(QUERY_WAIT, || query_recall().ok())
}

/// Runs one query at a time on its own thread, because Windows can take forever to answer.
/// Keeps the first answer for the agent's lifetime.
#[derive(Default)]
struct SlowQuery {
    state: Mutex<QueryState>,
    ended: Condvar,
}

#[derive(Default)]
struct QueryState {
    answer: Option<bool>,
    running_since: Option<Instant>,
}

impl SlowQuery {
    /// Every caller waits until the same time. A failed query runs again on the next call.
    fn get(
        self: &Arc<Self>,
        wait: Duration,
        query: impl FnOnce() -> Option<bool> + Send + 'static,
    ) -> Option<bool> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.answer.is_some() {
            return state.answer;
        }
        let started = *state.running_since.get_or_insert_with(|| {
            let shared = Arc::clone(self);
            thread::spawn(move || {
                let answer = query();
                let mut state = shared.state.lock().unwrap_or_else(PoisonError::into_inner);
                *state = QueryState {
                    answer,
                    running_since: None,
                };
                shared.ended.notify_all();
            });
            Instant::now()
        });
        let (state, _) = self
            .ended
            .wait_timeout_while(state, wait.saturating_sub(started.elapsed()), |state| {
                state.running_since.is_some()
            })
            .unwrap_or_else(PoisonError::into_inner);
        state.answer
    }
}

fn query_recall() -> Result<bool> {
    unsafe {
        let services = wmi::connect(r"ROOT\CIMV2")?;
        let rows = services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from("SELECT Name FROM Win32_OptionalFeature WHERE Name = 'Recall'"),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        )?;
        let mut row = [None];
        let mut count = 0;
        rows.Next(WBEM_INFINITE, &mut row, &mut count).ok()?;
        Ok(count > 0)
    }
}

/// Windows turns diagnostic data fully off only on Enterprise and Education. Other editions treat
/// the same policy as "Required".
pub fn diagnostic_data_can_be_off() -> bool {
    LOCAL_MACHINE
        .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| key.get_string("EditionID"))
        .is_ok_and(|edition| edition.starts_with("Enterprise") || edition.starts_with("Education"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn a_slow_query_holds_callers_only_for_so_long_and_a_failed_one_runs_again() {
        let recall = Arc::new(SlowQuery::default());
        assert_eq!(recall.get(QUERY_WAIT, || None), None);

        let (answer, answered) = mpsc::channel();
        let wait = Duration::from_millis(50);
        assert_eq!(recall.get(wait, move || answered.recv().ok()), None);
        // The query is still running, and its time is up.
        assert_eq!(recall.get(wait, || panic!("ran a second query")), None);

        answer.send(true).unwrap();
        assert_eq!(recall.get(QUERY_WAIT, || None), Some(true));
        assert_eq!(recall.get(QUERY_WAIT, || panic!("asked again")), Some(true));
    }
}
