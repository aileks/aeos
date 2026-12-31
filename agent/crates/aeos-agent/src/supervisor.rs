//! The normal-user side of Aeos. One process in each session owns recovery, so its steps never run twice at
//! once. Others join the attempt that is running.

use crate::{
    Result, desktop,
    dialog::{self, Button, Notice},
    identity,
    incident::{self, Incident},
    log, pipe,
    recovery::{Reason, Recovery, STEPS, Step},
    replacement, run_dialog, settings,
    supervision::{self, Part},
    tasks, waku,
};
use aeos_agent_core::Request;
use interprocess::local_socket::{Listener, Stream, prelude::*};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{BufRead, BufReader},
    mem::discriminant,
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    process::Child,
    sync::{
        Arc, Condvar, Mutex, MutexGuard, OnceLock,
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};

/// How long a running owner can stay silent before it counts as stuck.
const SILENCE_WAIT: Duration = Duration::from_secs(15);
const REPORT_EVERY: Duration = Duration::from_secs(5);
/// An owner that works longer than this counts as stuck too.
const WORK_WAIT: Duration = Duration::from_secs(120);
/// Outlasts another client that waits for a stuck owner and then replaces it.
const CLAIM_WAIT: Duration = Duration::from_secs(20);
const CONNECT_WAIT: Duration = Duration::from_secs(1);
/// How long a process that returned to Windows by itself gets to make room for the supervisor.
const HANDOVER_WAIT: Duration = Duration::from_secs(10);
/// How long to retry steps that failed.
const RESTORE_WAIT: Duration = Duration::from_secs(30);
const RETRY_PAUSE: Duration = Duration::from_secs(1);
/// How long the agent or the supervisor gets to start or answer.
const PART_WAIT: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Message {
    Recover(Reason),
    /// Start Aeos again in the same session.
    Start,
    /// Close Explorer's desktop and use Aeos alone.
    TakeDesktop,
    /// Bring Explorer's desktop back and keep Aeos.
    ReturnDesktop,
    /// This part didn't answer someone. The supervisor checks it.
    Check(Part),
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Answer {
    /// Sent once the owner accepts a request, and again until the work ends.
    Working,
    Finished(Outcome),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Outcome {
    /// Steps left, and why.
    remaining: BTreeMap<Step, String>,
    error: Option<String>,
}

impl Outcome {
    pub fn is_complete(&self) -> bool {
        self.remaining.is_empty() && self.error.is_none()
    }

    pub fn problem(&self) -> Option<String> {
        let steps = self
            .remaining
            .iter()
            .map(|(step, error)| format!("{step:?}: {error}"));
        let problems: Vec<_> = self.error.iter().cloned().chain(steps).collect();
        (!problems.is_empty()).then(|| problems.join("\n"))
    }

    fn failed(error: impl ToString) -> Self {
        Self {
            error: Some(error.to_string()),
            ..Self::default()
        }
    }
}

type Work = fn(Message) -> Outcome;

/// For what the user picks in the recovery window.
static OWNER: OnceLock<Arc<Owner>> = OnceLock::new();
/// Open recovery windows, and work they started.
static WINDOWS: Mutex<u32> = Mutex::new(0);
static ANSWERED: Condvar = Condvar::new();

#[derive(Default)]
struct Attempts {
    running: Option<Message>,
    /// Requests from other processes that still need an answer.
    clients: usize,
    count: u64,
    last: Outcome,
}

#[derive(Default)]
pub(crate) struct Owner {
    attempts: Mutex<Attempts>,
    finished: Condvar,
}

impl Owner {
    fn lock(&self) -> MutexGuard<'_, Attempts> {
        self.attempts.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Joins an attempt of the same kind and returns its outcome. Waits for one of the other kind to finish.
    fn run(&self, message: Message, work: impl FnOnce() -> Outcome) -> Outcome {
        let mut attempts = self.lock();
        while let Some(running) = attempts.running {
            // Only a switch can take as long as the files Explorer still copies.
            if discriminant(&running) != discriminant(&message) {
                replacement::cancel();
            }
            let joined = attempts.count;
            attempts = self
                .finished
                .wait_while(attempts, |now| now.running.is_some() && now.count == joined)
                .unwrap_or_else(|e| e.into_inner());
            if discriminant(&running) == discriminant(&message) {
                return attempts.last.clone();
            }
        }
        replacement::allow();
        attempts.running = Some(message);
        attempts.count += 1;
        drop(attempts);
        // A panic must not leave the others waiting.
        let outcome = panic::catch_unwind(AssertUnwindSafe(work))
            .unwrap_or_else(|_| Outcome::failed("The supervisor stopped unexpectedly"));
        let mut attempts = self.lock();
        attempts.running = None;
        attempts.last = outcome.clone();
        self.finished.notify_all();
        outcome
    }

    /// For the supervisor itself, after restarting parts didn't help.
    pub fn give_up(&self) {
        let message = Message::Recover(Reason::RepeatedFailures);
        let outcome = self.run(message, || act(message));
        log::basic(format!("{message:?} ended: {outcome:?}"));
    }

    fn serve(&self, stream: &Stream, work: Work) {
        self.lock().clients += 1;
        if let Err(error) = handle(stream, self, work) {
            log::basic(format!("Supervisor request failed: {error}"));
        }
        self.lock().clients -= 1;
        self.finished.notify_all();
    }

    /// Call before exiting. A client without an answer would repeat the work.
    fn wait_for_clients(&self) {
        drop(
            self.finished
                .wait_timeout_while(self.lock(), pipe::CLIENT_WAIT, |attempts| {
                    attempts.clients > 0
                }),
        );
    }
}

/// Runs `aeos-shell.exe`. Returns false if something couldn't be restored or started.
pub fn supervise(args: &[String]) -> Result<bool> {
    if matches!(args, [command] if command == "run") {
        return run_dialog::show().map(|()| true);
    }
    let message = match args {
        [] => None,
        [command] if command == "recover" => Some(Message::Recover(Reason::Requested)),
        [command] if command == "start" => Some(Message::Start),
        [command] if replacement::is_available() && command == "take-desktop" => {
            Some(Message::TakeDesktop)
        }
        [command] if replacement::is_available() && command == "return-desktop" => {
            Some(Message::ReturnDesktop)
        }
        _ => return Err("Usage: aeos-shell.exe [recover | start]".into()),
    };
    let program = program()?;
    if !identity::is_same_file(&std::env::current_exe()?, &program) {
        // A trial or a copy elsewhere must not act on the installed Aeos.
        return Err("Run the installed aeos-shell.exe".into());
    }
    if identity::elevated() {
        // Explorer and the shell must not get administrator rights, so the task's process does the work.
        let message = message.ok_or("Run this without administrator rights")?;
        return Ok(ask_supervisor(message)?.is_complete());
    }
    log::start(
        settings::log_level().unwrap_or(log::Level::Disabled),
        "shell.log",
    );
    let name = pipe_name()?;
    let Some(message) = message else {
        return supervise_session(&name, &program).map(|()| true);
    };
    if matches!(message, Message::TakeDesktop | Message::ReturnDesktop) {
        // Only the supervisor knows afterward why Explorer is missing.
        return ask_supervisor(message).map(|outcome| outcome.is_complete());
    }
    if matches!(message, Message::Start) {
        // The supervisor has to run afterward, so it does the work.
        match ask_supervisor(message) {
            Ok(outcome) => return Ok(outcome.is_complete()),
            Err(error) => log::basic(format!("Starting without the supervisor: {error}")),
        }
    }
    let outcome = request(&name, &program, message, act);
    log::basic(format!("{message:?} ended: {outcome:?}"));
    wait_for_answer();
    if supervision::has_started() {
        // It takes over as soon as this process exits.
        tasks::run(tasks::SUPERVISOR)?;
        supervision::conclude_before_exit();
    } else {
        incident::wait_until_closed(Duration::MAX);
    }
    Ok(outcome.is_complete())
}

/// Runs until sign-out, unless another supervisor is already running.
fn supervise_session(name: &str, program: &Path) -> Result<()> {
    let listener = loop {
        match claim(name, program)? {
            Role::Owner(listener) => break listener,
            Role::Client(owner, _) if owner.exits_within(HANDOVER_WAIT) => {}
            Role::Client(..) => return Ok(()),
        }
    };
    log::basic("Supervisor started");
    let is_off = load_recovery().is_ok_and(|(_, is_off)| is_off);
    // Setup starts Aeos itself, even if it was off before an upgrade.
    let unfinished = if is_off || identity::maintenance_is_running() {
        None
    } else {
        agent_suspension().unwrap_or(None)
    };
    supervision::set_off(is_off || unfinished.is_some());
    if is_off || unfinished.is_some() {
        replacement::forget();
    } else {
        replacement::resume();
    }
    let owner = Arc::new(Owner::default());
    let _ = OWNER.set(Arc::clone(&owner));
    let shared = Arc::clone(&owner);
    thread::spawn(move || serve(&listener, &shared, act));
    if let Some(reason) = unfinished {
        let message = Message::Recover(reason);
        owner.run(message, || act(message));
    } else if let Err(error) = continue_recovery() {
        log::basic(format!(
            "Couldn't finish the earlier return to Windows: {error}"
        ));
    }
    supervision::run(&owner)
}

pub(crate) fn program() -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var("ProgramFiles")?).join(r"aeos\aeos-shell.exe"))
}

fn pipe_name() -> Result<String> {
    Ok(format!(
        "aeos-shell-{}-{}",
        identity::sid()?,
        identity::session(std::process::id())?
    ))
}

/// The recovery an earlier process left, and whether it keeps Aeos off for this session.
fn load_recovery() -> Result<(Recovery, bool)> {
    let session = identity::logon_time()?;
    let recovery = Recovery::load().or_else(|error| {
        log::basic(format!("Couldn't read the recovery record: {error}"));
        // Nobody knows what was left, so replace it with one that lists every step. Only the agent still knows
        // whether Aeos is off. If it isn't, the record counts as one from an earlier session.
        let is_off = is_agent_suspended().unwrap_or(false);
        Recovery::begin(
            if is_off { session } else { 0 },
            Reason::Requested,
            supervision::was_auto_hidden(),
        )
    })?;
    let is_off = recovery.is_active(session);
    Ok((recovery, is_off))
}

/// Finishes what an earlier process left.
fn continue_recovery() -> Result<()> {
    // A request can arrive first and finish or replace the record, so read it only once nothing else is running.
    let _work = supervision::work();
    let (mut recovery, is_off) = load_recovery()?;
    let remaining = recovery.remaining();
    if remaining.is_empty() {
        return Ok(());
    }
    log::basic(format!("Windows recovery left to do: {remaining:?}"));
    if is_off {
        let incident = incident::begin(
            "Returning to Windows",
            "Completing remaining recovery steps.",
        );
        let outcome = finish(&mut recovery, incident);
        let reason = recovery.reason().unwrap_or(Reason::Requested);
        explain(reason, &outcome, None, incident);
        return Ok(());
    }
    // Signing out closed the windows, and the agent gives banners back when it starts.
    if remaining.contains(&Step::Taskbar) {
        if waku::process().is_ok() {
            // The bar is up, so the taskbar has to stay hidden. The next sign-in tries again.
            return Ok(());
        }
        desktop::wait_until_ready()?;
        desktop::restore_taskbar(recovery.was_auto_hidden())?;
    }
    recovery.end();
    Ok(())
}

fn act(message: Message) -> Outcome {
    match message {
        Message::Recover(reason) => {
            let problem = supervision::problem();
            let (title, detail) = returning(reason, problem.as_deref());
            incident::begin(&title, detail);
            let work = supervision::turn_off();
            // A restart that was still running can have reported something meanwhile.
            let incident = incident::begin(&title, detail);
            let outcome = restore(reason, incident);
            drop(work);
            explain(reason, &outcome, problem, incident);
            outcome
        }
        Message::Start => {
            let begin = || {
                let detail = "Restoring the bar, shortcuts, and workspaces.";
                incident::begin("Starting Aeos", detail)
            };
            begin();
            let _work = supervision::work();
            let incident = begin();
            let outcome = start_aeos(incident);
            if outcome.is_complete() {
                supervision::turn_on(incident);
            } else if !identity::maintenance_is_running() {
                supervision::set_off(true);
                explain(Reason::FailedStart, &outcome, None, incident);
            }
            outcome
        }
        Message::TakeDesktop => take_desktop(),
        Message::ReturnDesktop => {
            let detail = "Starting Windows Explorer. Your apps will stay open.";
            switch_desktop("Returning to the Windows desktop", detail, || {
                replacement::give_back().map(|()| true)
            })
            .unwrap_or_default()
        }
        Message::Check(part) => {
            supervision::report(part);
            Outcome::default()
        }
    }
}

/// Parts can still stop and restart while this waits for Explorer, so only the switch itself holds up the supervisor.
fn take_desktop() -> Outcome {
    loop {
        let mut waiting = None;
        let waited = if supervision::is_off() {
            Ok(())
        } else {
            replacement::wait_for_explorer(|reason| match waiting {
                None => waiting = Some(incident::begin("Waiting to switch the desktop", reason)),
                Some(incident) => incident.progress(reason),
            })
        };
        if let Err(error) = waited {
            log::basic(format!("The desktop switch failed: {error}"));
            // Whatever canceled the switch says what happens instead.
            if !replacement::is_canceled() {
                let (title, problem) = ("Desktop switch failed", error.to_string());
                incident::begin(title, &problem).keep(title, &problem);
            }
            return Outcome::failed(error);
        }
        let detail = "Replacing Windows Explorer's desktop. Your apps will stay open.";
        let title = "Switching to the Aeos desktop";
        if let Some(outcome) = switch_desktop(title, detail, replacement::take) {
            return outcome;
        }
    }
}

/// Nothing means that the switch has to wait first.
fn switch_desktop(title: &str, detail: &str, switch: fn() -> Result<bool>) -> Option<Outcome> {
    let _work = supervision::work();
    let incident = incident::begin(title, detail);
    if supervision::is_off() {
        // Nothing would follow the incident.
        let problem = "Aeos has to be running first.";
        incident.keep("Desktop switch failed", problem);
        return Some(Outcome::failed(problem));
    }
    let outcome = match switch() {
        Ok(true) => Outcome::default(),
        Ok(false) => return None,
        Err(error) => {
            log::basic(format!("The desktop switch failed: {error}"));
            if !replacement::is_canceled() {
                replacement::fail(error.to_string());
            }
            Outcome::failed(error)
        }
    };
    // The supervisor checks whichever desktop is there before the pop-up says how it went.
    supervision::follow_up(incident);
    Some(outcome)
}

/// The first message about a return to Windows. It names what stopped.
fn returning(reason: Reason, problem: Option<&str>) -> (String, &'static str) {
    let title = match reason {
        Reason::Requested => return ("Returning to Windows".into(), "Your apps will stay open."),
        Reason::RepeatedFailures => problem.unwrap_or("An Aeos component stopped."),
        Reason::SupervisorFailed => "Aeos supervisor stopped repeatedly.",
        Reason::FailedStart => "Aeos failed to start.",
    };
    let title = title.trim_end_matches('.').into();
    (title, supervision::RETURNING)
}

/// Says what happened and offers what to do next, without holding up whoever asked. Setup shows its own
/// result, and starting Aeos from here would get in its way.
fn explain(reason: Reason, outcome: &Outcome, problem: Option<String>, incident: Incident) {
    let notice = notice(reason, outcome, problem);
    offer(notice, Message::Recover(reason), incident);
}

/// Aeos is running, but part of the desktop didn't come back.
pub(crate) fn explain_unready(incident: Incident, problem: &str) {
    let notice = Notice {
        title: "Aeos recovery incomplete",
        text: format!("{problem}\n\nYour apps are still open."),
        is_warning: true,
        buttons: vec![Button::Retry, Button::ReturnToWindows, Button::ViewLogs],
        default: Button::Retry,
    };
    offer(notice, Message::Start, incident);
}

fn offer(notice: Notice, retry: Message, incident: Incident) {
    if identity::maintenance_is_running() {
        incident.close();
        return;
    }
    let Some(owner) = OWNER.get().cloned() else {
        incident.keep(notice.title, &notice.text);
        return;
    };
    *WINDOWS.lock().unwrap_or_else(|e| e.into_inner()) += 1;
    thread::spawn(move || {
        let message = match dialog::show(&notice, incident) {
            Ok(Some(Button::RestartAeos)) => Some(Message::Start),
            Ok(Some(Button::ReturnToWindows)) => Some(Message::Recover(Reason::Requested)),
            Ok(Some(Button::Retry)) => Some(retry),
            Ok(_) => None,
            Err(error) => {
                log::basic(format!("Couldn't show the recovery window: {error}"));
                incident.keep(notice.title, &notice.text);
                None
            }
        };
        if let Some(message) = message {
            owner.run(message, || act(message));
        }
        *WINDOWS.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
        ANSWERED.notify_all();
    });
}

fn wait_for_answer() {
    let windows = WINDOWS.lock().unwrap_or_else(|e| e.into_inner());
    drop(ANSWERED.wait_while(windows, |open| *open > 0));
}

fn notice(reason: Reason, outcome: &Outcome, problem: Option<String>) -> Notice {
    if !outcome.remaining.is_empty() {
        let left: Vec<_> = outcome
            .remaining
            .keys()
            .map(|step| describe(*step))
            .collect();
        return Notice {
            title: "Windows recovery incomplete",
            text: format!("{}\n\nYour apps are still open.", left.join("\n")),
            is_warning: true,
            buttons: vec![Button::Retry, Button::ViewLogs, Button::OpenTaskManager],
            default: Button::Retry,
        };
    }
    const LATER: &str =
        "Your apps are still open. Aeos will start again the next time you sign in.";
    let (title, text) = match reason {
        Reason::Requested => (
            "Returned to Windows",
            "Aeos is paused until you restart it or sign in again. Your apps are still open."
                .into(),
        ),
        Reason::RepeatedFailures => {
            let problem = problem.unwrap_or_else(|| "An Aeos component stopped.".into());
            (
                "Aeos returned to Windows",
                format!("{problem} Automatic recovery was unsuccessful.\n\n{LATER}"),
            )
        }
        Reason::SupervisorFailed => (
            "Aeos returned to Windows",
            format!("Aeos supervisor stopped repeatedly.\n\n{LATER}"),
        ),
        Reason::FailedStart => {
            let error = outcome.error.as_deref().unwrap_or("Aeos failed to start.");
            ("Aeos failed to start", format!("{error}\n\n{LATER}"))
        }
    };
    Notice {
        title,
        text,
        is_warning: reason != Reason::Requested,
        buttons: vec![Button::RestartAeos, Button::StayInWindows, Button::ViewLogs],
        default: Button::StayInWindows,
    }
}

fn describe(step: Step) -> &'static str {
    match step {
        Step::Desktop => "Windows Explorer didn't restore the desktop and taskbar.",
        Step::Shell => "Aeos shell didn't close.",
        Step::Windows => "Some windows may still be hidden.",
        Step::Taskbar => "The taskbar may still be hidden or on auto-hide.",
        Step::Banners => "Windows notification banners may still be disabled.",
    }
}

/// What the pop-up says while a step runs.
fn working_on(step: Step) -> &'static str {
    match step {
        Step::Desktop => "Restoring the desktop and taskbar.",
        Step::Shell => "Closing Aeos shell.",
        Step::Windows => "Restoring hidden windows.",
        Step::Taskbar => "Restoring taskbar settings.",
        Step::Banners => "Restoring Windows notifications.",
    }
}

fn restore(reason: Reason, incident: Incident) -> Outcome {
    log::basic(format!("Returning to Windows: {reason:?}"));
    let was_auto_hidden = supervision::was_auto_hidden();
    let recovery = identity::logon_time()
        .and_then(|session| Recovery::begin(session, reason, was_auto_hidden));
    // The recovery record covers Explorer from here on.
    replacement::forget();
    match recovery {
        Ok(mut recovery) => finish(&mut recovery, incident),
        Err(error) => {
            // Only a later process needs the record, to finish what this one can't.
            log::basic(format!("Continuing without a recovery record: {error}"));
            let side = Side::User(incident);
            restore_steps(BTreeSet::from(STEPS), was_auto_hidden, side, |_| {})
        }
    }
}

fn finish(recovery: &mut Recovery, incident: Incident) -> Outcome {
    let (was_auto_hidden, side) = (recovery.was_auto_hidden(), Side::User(incident));
    restore_steps(recovery.remaining(), was_auto_hidden, side, |step| {
        recovery.finish(step);
    })
}

/// Which process does the work. Only the normal user's may start Explorer directly or show the pop-up.
#[derive(Clone, Copy)]
enum Side {
    User(Incident),
    Agent,
}

fn restore_steps(
    steps: BTreeSet<Step>,
    was_auto_hidden: Option<bool>,
    side: Side,
    mut finished: impl FnMut(Step),
) -> Outcome {
    let started = Instant::now();
    let mut explorer = None;
    let mut suspended = Suspended::default();
    let mut is_shell_running = steps.contains(&Step::Shell);
    let mut tried = BTreeSet::new();
    let remaining = complete(steps, RESTORE_WAIT, RETRY_PAUSE, |step| {
        if let Side::User(incident) = side {
            if tried.insert(step) {
                incident.progress(working_on(step));
            } else {
                incident.progress(&format!("{} Retrying.", describe(step)));
            }
        }
        match step {
            Step::Shell => {
                waku::close()?;
                is_shell_running = false;
            }
            Step::Desktop => restore_desktop(side, &mut explorer)?,
            Step::Windows => suspended.windows(|| suspend(side))?,
            Step::Taskbar if is_shell_running => return Err("The shell is still running".into()),
            Step::Taskbar => {
                desktop::restore_taskbar(was_auto_hidden)?;
                supervision::forget_auto_hidden();
                // The agent must not delete files in the user's folders, where a link could lead anywhere.
                if matches!(side, Side::User(_))
                    && let Err(error) = desktop::forget_saved()
                {
                    log::basic(format!("Couldn't delete waku's taskbar record: {error}"));
                }
            }
            Step::Banners => suspended.banners(|| suspend(side))?,
        }
        finished(step);
        log::basic(format!(
            "{step:?} finished after {} ms",
            started.elapsed().as_millis()
        ));
        Ok(())
    });
    for (step, error) in &remaining {
        log::basic(format!("Couldn't finish {step:?}: {error}"));
    }
    Outcome {
        remaining,
        error: None,
    }
}

/// Tries every step, so one failure doesn't hold up the others. Then retries only what failed.
fn complete(
    steps: BTreeSet<Step>,
    limit: Duration,
    pause: Duration,
    mut attempt: impl FnMut(Step) -> Result<()>,
) -> BTreeMap<Step, String> {
    let deadline = Instant::now() + limit;
    let mut steps = steps;
    loop {
        let remaining: BTreeMap<_, _> = steps
            .into_iter()
            .filter_map(|step| Some((step, attempt(step).err()?.to_string())))
            .collect();
        if remaining.is_empty() || Instant::now() >= deadline {
            return remaining;
        }
        steps = remaining.into_keys().collect();
        thread::sleep(pause);
    }
}

fn restore_desktop(side: Side, explorer: &mut Option<Child>) -> Result<()> {
    // Another Explorer would only open a folder window.
    let is_starting = explorer
        .as_mut()
        .is_some_and(|started| matches!(started.try_wait(), Ok(None)));
    if !desktop::is_ready() && !is_starting {
        match side {
            Side::User(_) => *explorer = Some(desktop::start_explorer()?),
            Side::Agent => {
                desktop::end_runtime()?;
                tasks::start(tasks::DESKTOP)?;
            }
        }
    }
    desktop::wait_until_ready()
}

fn suspend(side: Side) -> Result<Value> {
    match side {
        Side::User(_) => {
            supervision::start_or_replace(Part::Agent)?;
            ask_agent(&Request::Suspend)
        }
        Side::Agent => Ok(crate::suspend()),
    }
}

/// The agent restores windows and banners in one request, so one answer covers both steps.
#[derive(Default)]
struct Suspended(Option<std::result::Result<Value, String>>);

impl Suspended {
    fn windows(&mut self, ask: impl FnOnce() -> Result<Value>) -> Result<()> {
        let answer = ask().map_err(|error| error.to_string());
        let result = Self::check(&answer, "windows");
        self.0 = Some(answer);
        result
    }

    fn banners(&mut self, ask: impl FnOnce() -> Result<Value>) -> Result<()> {
        let answer = self
            .0
            .take()
            .unwrap_or_else(|| ask().map_err(|error| error.to_string()));
        Self::check(&answer, "banners")
    }

    fn check(answer: &std::result::Result<Value, String>, part: &str) -> Result<()> {
        let reply = answer.as_ref().map_err(String::clone)?;
        match reply[part].as_str() {
            Some(error) => Err(error.into()),
            None => Ok(()),
        }
    }
}

fn agent_program() -> Result<PathBuf> {
    Ok(program()?.with_file_name("aeos-agent.exe"))
}

pub(crate) fn agent_process() -> Result<identity::Process> {
    identity::Process::open(pipe::server()?, &agent_program()?)
}

pub(crate) fn end_agent() -> Result<()> {
    match agent_process() {
        Ok(agent) => agent.end(),
        Err(error) if pipe::is_missing(&*error) => Ok(()),
        // A frozen agent stops taking connections, but its task still knows the process.
        Err(error) => match tasks::process_id(tasks::AGENT)? {
            Some(pid) => identity::Process::open(pid, &agent_program()?)?.end(),
            None => Err(error),
        },
    }
}

fn ask_agent(request: &Request) -> Result<Value> {
    supervision::start_ready(Part::Agent, || false)?;
    pipe::ask_ok(request.clone(), PART_WAIT)
}

/// Starts what isn't running. After a return to Windows, that also turns shortcuts and workspaces back on.
fn start_aeos(incident: Incident) -> Outcome {
    let (mut recovery, is_off) = match load_recovery() {
        Ok((recovery, is_off)) => {
            let is_off = is_off || !recovery.remaining().is_empty();
            (recovery, is_off)
        }
        Err(error) => return Outcome::failed(error),
    };
    if !recovery.remaining().is_empty() {
        let outcome = finish(&mut recovery, incident);
        if !outcome.is_complete() {
            return outcome;
        }
    }
    match start_parts(is_off) {
        Ok(()) => {
            recovery.end();
            log::basic("Aeos started again");
            Outcome::default()
        }
        Err(error) => {
            let error = format!("Aeos failed to start: {error}");
            log::basic(&error);
            // Setup puts the earlier version back instead.
            if identity::maintenance_is_running() {
                return Outcome::failed(error);
            }
            incident.update("Aeos failed to start", supervision::RETURNING);
            Outcome {
                error: Some(error),
                ..restore(Reason::FailedStart, incident)
            }
        }
    }
}

/// Why the agent turned Aeos off. It can do that without a supervisor, and then only it knows.
fn agent_suspension() -> Result<Option<Reason>> {
    Ok(suspension(&ask_agent(&Request::Keys)?))
}

fn suspension(keys: &Value) -> Option<Reason> {
    keys["disabledReason"].as_str()?;
    // The shortcut also turns Aeos off before it replaces a stuck supervisor.
    Some(if keys["supervisorFailed"] == true {
        Reason::SupervisorFailed
    } else {
        Reason::Requested
    })
}

fn is_agent_suspended() -> Result<bool> {
    Ok(agent_suspension()?.is_some())
}

fn start_parts(is_off: bool) -> Result<()> {
    supervision::start_or_replace(Part::Agent)?;
    if is_off || is_agent_suspended()? {
        ask_agent(&Request::Resume)?;
        // Shortcuts and workspaces turn off once per agent process, so they need a new one.
        end_agent()?;
        supervision::start_ready(Part::Agent, || false)?;
    }
    supervision::start_or_replace(Part::Shell)
}

/// For the elevated agent.
pub(crate) fn return_to_windows() -> Outcome {
    ask_supervisor(Message::Recover(Reason::Requested)).unwrap_or_else(|error| {
        log::basic(format!("The supervisor can't return to Windows: {error}"));
        return_without_supervisor()
    })
}

/// The elevated agent's own way back. Nothing records the steps, and nothing can show them.
pub(crate) fn return_without_supervisor() -> Outcome {
    log::basic("Returning to Windows without the supervisor or its pop-up");
    let was_auto_hidden = desktop::saved_auto_hide();
    let steps = BTreeSet::from(STEPS);
    let outcome = restore_steps(steps, was_auto_hidden, Side::Agent, |_| {});
    // Only to say what happened. If it stops again, nothing restarts it.
    let _ = tasks::run(tasks::SUPERVISOR);
    outcome
}

/// Asks a running supervisor to check a part that didn't answer in time.
pub(crate) fn report(part: Part) {
    if cfg!(test) || supervision::is_supervisor() {
        return;
    }
    thread::spawn(move || is_checking(part, SILENCE_WAIT));
}

/// Whether a supervisor took the request to check this part.
fn is_checking(part: Part, silence: Duration) -> bool {
    pipe_name()
        .and_then(|name| pipe::open(&name, CONNECT_WAIT))
        .is_ok_and(|stream| ask(stream, Message::Check(part), silence).is_some())
}

/// Whether the supervisor deals with an agent that doesn't answer, and tells the user about it.
pub fn is_agent_supervised() -> bool {
    is_checking(Part::Agent, CONNECT_WAIT)
}

/// Starts the supervisor if it isn't running, and replaces a stuck one once.
fn ask_supervisor(message: Message) -> Result<Outcome> {
    let (name, program) = (pipe_name()?, program()?);
    for _ in 0..2 {
        let stream = match pipe::open(&name, CONNECT_WAIT) {
            Ok(stream) => stream,
            Err(_) => {
                tasks::start(tasks::SUPERVISOR)?;
                wait_for_supervisor(&name)?
            }
        };
        let pid = stream.peer_creds()?.pid().ok_or("Missing supervisor PID")?;
        let supervisor = identity::Process::open(pid, &program)?;
        if let Some(outcome) = ask(stream, message, SILENCE_WAIT) {
            return Ok(outcome);
        }
        log::basic("The supervisor didn't finish. Ending it");
        supervisor.end()?;
    }
    Err("The supervisor didn't answer".into())
}

fn wait_for_supervisor(name: &str) -> Result<Stream> {
    let deadline = Instant::now() + PART_WAIT;
    loop {
        if let Ok(stream) = pipe::open(name, CONNECT_WAIT) {
            return Ok(stream);
        }
        if Instant::now() > deadline {
            return Err("The supervisor didn't start in time".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

enum Role {
    Owner(Listener),
    /// The verified owner, and a connection to it.
    Client(identity::Process, Stream),
}

/// Creating the pipe makes this process the owner. Windows allows only one.
fn claim(name: &str, program: &Path) -> Result<Role> {
    let deadline = Instant::now() + CLAIM_WAIT;
    loop {
        if let Ok(listener) = pipe::listener(name.to_owned()) {
            return Ok(Role::Owner(listener));
        }
        // The owner can exit between the two calls.
        if let Ok(stream) = pipe::open(name, CONNECT_WAIT) {
            let pid = stream.peer_creds()?.pid().ok_or("Missing supervisor PID")?;
            return Ok(Role::Client(identity::Process::open(pid, program)?, stream));
        }
        if Instant::now() > deadline {
            return Err("Couldn't reach the Aeos supervisor".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

/// Joins the owner's attempt, or becomes the owner. An owner that goes silent is stuck, so this ends it and
/// takes over. Nothing about the pipe can keep Windows from coming back.
fn request(name: &str, program: &Path, message: Message, work: Work) -> Outcome {
    loop {
        match claim(name, program) {
            Ok(Role::Owner(listener)) => {
                let owner = Arc::new(Owner::default());
                let _ = OWNER.set(Arc::clone(&owner));
                let shared = Arc::clone(&owner);
                thread::spawn(move || serve(&listener, &shared, work));
                let outcome = owner.run(message, || work(message));
                owner.wait_for_clients();
                return outcome;
            }
            Ok(Role::Client(owner, stream)) => {
                if let Some(outcome) = ask(stream, message, SILENCE_WAIT) {
                    return outcome;
                }
                log::basic("The supervisor didn't finish. Taking over");
                if let Err(error) = owner.end() {
                    log::basic(format!("Couldn't end the supervisor: {error}"));
                    return work(message);
                }
            }
            Err(error) => {
                log::basic(format!("Continuing without the supervisor: {error}"));
                return work(message);
            }
        }
    }
}

/// Returns nothing if the owner was silent for `silence` or exited before it finished.
fn ask(stream: Stream, message: Message, silence: Duration) -> Option<Outcome> {
    let message = serde_json::to_value(message).ok()?;
    pipe::reply(&stream, &message, pipe::CLIENT_WAIT).ok()?;
    let (sender, answers) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(&stream).lines().map_while(|line| line.ok()) {
            let Ok(answer) = serde_json::from_str(&line) else {
                return;
            };
            if sender.send(answer).is_err() {
                return;
            }
        }
    });
    loop {
        if let Answer::Finished(outcome) = answers.recv_timeout(silence).ok()? {
            return Some(outcome);
        }
    }
}

fn serve(listener: &Listener, owner: &Arc<Owner>, work: Work) {
    for client in listener.incoming() {
        let Ok(stream) = client else {
            thread::sleep(Duration::from_millis(50));
            continue;
        };
        let owner = Arc::clone(owner);
        thread::spawn(move || owner.serve(&stream, work));
    }
}

fn handle(stream: &Stream, owner: &Owner, work: Work) -> Result<()> {
    let pid = stream.peer_creds()?.pid().ok_or("Missing client PID")?;
    identity::check_client(pid)?;
    let request = pipe::read(stream, pipe::CLIENT_WAIT, pipe::MAX_REQUEST_BYTES)?;
    let message: Message = serde_json::from_slice(&request)?;
    let send =
        |answer: Answer| pipe::reply(stream, &serde_json::to_value(answer)?, pipe::CLIENT_WAIT);
    let is_switch = matches!(message, Message::TakeDesktop | Message::ReturnDesktop);
    if is_switch && !replacement::is_available() {
        // The client can come from another build.
        let problem = "Only development builds can switch the desktop.";
        return send(Answer::Finished(Outcome::failed(problem)));
    }
    let limit = match message {
        // Its client must not take a long copy for a frozen supervisor.
        Message::TakeDesktop => Duration::MAX,
        _ => WORK_WAIT,
    };
    // The work goes on even if the client is gone by now.
    let accepted = send(Answer::Working);
    let report = || send(Answer::Working);
    let outcome = while_reporting(REPORT_EVERY, limit, report, || match message {
        // Never waits for other work, because a recovery can take a while.
        Message::Check(_) => work(message),
        _ => owner.run(message, || work(message)),
    });
    accepted?;
    send(Answer::Finished(outcome))
}

/// Reports until the work ends or `limit` passes, so the client can tell a slow owner from a frozen one.
fn while_reporting<T>(
    every: Duration,
    limit: Duration,
    report: impl Fn() -> Result<()> + Send,
    work: impl FnOnce() -> T,
) -> T {
    let started = Instant::now();
    let (finished, is_finished) = mpsc::channel::<()>();
    thread::scope(|scope| {
        scope.spawn(move || {
            while is_finished.recv_timeout(every) == Err(RecvTimeoutError::Timeout)
                && started.elapsed() < limit
                && report().is_ok()
            {}
        });
        let result = work();
        drop(finished);
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    const RECOVER: Message = Message::Recover(Reason::Requested);

    fn answer(stream: &Stream, answer: Answer) {
        let answer = serde_json::to_value(answer).unwrap();
        pipe::reply(stream, &answer, pipe::CLIENT_WAIT).unwrap();
    }

    fn left(step: Step) -> Outcome {
        Outcome {
            remaining: BTreeMap::from([(step, "test".into())]),
            error: None,
        }
    }

    #[test]
    fn a_second_recovery_joins_the_first_and_a_later_one_runs_again() {
        let owner = Owner::default();
        let runs = AtomicU32::new(0);
        let (started, is_started) = mpsc::channel();
        let (finish, may_finish) = mpsc::channel::<()>();
        thread::scope(|scope| {
            let (owner, runs) = (&owner, &runs);
            let first = scope.spawn(move || {
                owner.run(RECOVER, || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    started.send(()).unwrap();
                    may_finish.recv().unwrap();
                    left(Step::Taskbar)
                })
            });
            is_started.recv().unwrap();
            let second = scope.spawn(move || {
                owner.run(RECOVER, || {
                    runs.fetch_add(1, Ordering::SeqCst);
                    Outcome::default()
                })
            });
            thread::sleep(Duration::from_millis(50));
            assert!(!second.is_finished());
            finish.send(()).unwrap();
            assert_eq!(first.join().unwrap(), left(Step::Taskbar));
            assert_eq!(second.join().unwrap(), left(Step::Taskbar));
        });
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert!(owner.run(RECOVER, Outcome::default).is_complete());
        assert!(!owner.run(RECOVER, || panic!("test")).is_complete());
        assert!(owner.run(RECOVER, Outcome::default).is_complete());
    }

    #[test]
    fn a_start_waits_for_a_running_recovery_and_then_runs() {
        let owner = Owner::default();
        let order = Mutex::new(Vec::new());
        let (started, is_started) = mpsc::channel();
        thread::scope(|scope| {
            let (owner, order) = (&owner, &order);
            scope.spawn(move || {
                owner.run(RECOVER, || {
                    started.send(()).unwrap();
                    thread::sleep(Duration::from_millis(50));
                    order.lock().unwrap().push("recovered");
                    left(Step::Taskbar)
                })
            });
            is_started.recv().unwrap();
            let outcome = owner.run(Message::Start, || {
                order.lock().unwrap().push("started");
                Outcome::default()
            });
            assert!(outcome.is_complete());
        });
        assert_eq!(*order.lock().unwrap(), ["recovered", "started"]);
    }

    #[test]
    fn the_window_offers_a_restart_only_once_windows_is_back() {
        let done = Outcome::default();
        let buttons = [Button::RestartAeos, Button::StayInWindows, Button::ViewLogs];
        for reason in [
            Reason::Requested,
            Reason::RepeatedFailures,
            Reason::SupervisorFailed,
            Reason::FailedStart,
        ] {
            let window = notice(reason, &done, None);
            assert_eq!(window.buttons, buttons);
            assert_eq!(window.default, Button::StayInWindows);
            let window = notice(reason, &left(Step::Taskbar), None);
            assert!(!window.buttons.contains(&Button::RestartAeos));
            assert_eq!(window.default, Button::Retry);
            assert!(window.text.contains("auto-hide") && !window.text.contains("banners"));
        }
        let problem = Some("Aeos shell stopped responding.".to_owned());
        let window = notice(Reason::RepeatedFailures, &done, problem);
        assert!(
            window
                .text
                .starts_with("Aeos shell stopped responding. Automatic recovery")
        );
        let failed = Outcome::failed("Aeos failed to start: test");
        assert!(
            notice(Reason::FailedStart, &failed, None)
                .text
                .starts_with("Aeos failed to start: test")
        );
    }

    #[test]
    fn the_pop_up_names_what_stopped_before_a_return_to_windows() {
        let problem = Some("Aeos shell stopped responding.");
        let (title, detail) = returning(Reason::RepeatedFailures, problem);
        assert_eq!(title, "Aeos shell stopped responding");
        assert!(detail.starts_with("Returning to Windows."));
        // The user asked for this one, whatever failed before.
        assert_eq!(
            returning(Reason::Requested, problem).0,
            "Returning to Windows"
        );
    }

    #[test]
    fn a_new_supervisor_blames_the_last_one_only_if_the_agent_gave_up_on_it() {
        let reason = |disabled: Option<&str>, has_failed: bool| {
            suspension(
                &serde_json::json!({"disabledReason":disabled, "supervisorFailed":has_failed}),
            )
        };
        assert_eq!(reason(None, false), None);
        assert_eq!(
            reason(Some(crate::keys::RECOVERY), false),
            Some(Reason::Requested)
        );
        assert_eq!(
            reason(Some(crate::keys::RECOVERY), true),
            Some(Reason::SupervisorFailed)
        );
    }

    #[test]
    fn a_failed_step_holds_up_nothing_and_only_it_is_retried() {
        let mut tried = Vec::new();
        let pause = Duration::from_millis(1);
        let remaining = complete(
            BTreeSet::from(STEPS),
            Duration::from_secs(5),
            pause,
            |step| {
                tried.push(step);
                let attempts = tried.iter().filter(|&&other| other == step).count();
                if step == Step::Desktop && attempts < 3 {
                    return Err("not yet".into());
                }
                Ok(())
            },
        );
        assert!(remaining.is_empty());
        assert_eq!(tried[..5], STEPS);
        assert_eq!(tried[5..], [Step::Desktop, Step::Desktop]);

        let limit = Duration::from_millis(20);
        let remaining = complete(BTreeSet::from(STEPS), limit, pause, |step| match step {
            Step::Banners => Err("denied".into()),
            _ => Ok(()),
        });
        assert_eq!(
            remaining,
            BTreeMap::from([(Step::Banners, "denied".into())])
        );
    }

    #[test]
    fn one_answer_from_the_agent_covers_both_steps_until_one_fails() {
        let requests = AtomicU32::new(0);
        let ask = |windows: Option<&'static str>, banners: Option<&'static str>| {
            let requests = &requests;
            move || {
                requests.fetch_add(1, Ordering::SeqCst);
                Ok(serde_json::json!({"ok":true, "windows":windows, "banners":banners}))
            }
        };
        let requested = || requests.swap(0, Ordering::SeqCst);
        let mut suspended = Suspended::default();
        assert!(suspended.windows(ask(None, Some("denied"))).is_ok());
        assert!(suspended.banners(ask(None, None)).is_err());
        assert_eq!(requested(), 1);
        assert!(suspended.banners(ask(None, None)).is_ok());
        assert_eq!(requested(), 1);

        assert!(suspended.windows(ask(Some("hidden"), None)).is_err());
        assert!(suspended.banners(ask(None, None)).is_ok());
        assert_eq!(requested(), 1);

        let unanswered = || Err("The agent didn't answer".into());
        assert!(suspended.windows(unanswered).is_err());
        assert!(suspended.banners(ask(None, None)).is_err());
        assert_eq!(requested(), 0);
    }

    #[test]
    fn a_client_gets_the_owners_outcome_and_the_next_one_can_take_over() -> Result<()> {
        static RUNS: AtomicU32 = AtomicU32::new(0);
        fn work(_: Message) -> Outcome {
            RUNS.fetch_add(1, Ordering::SeqCst);
            left(Step::Windows)
        }
        let name = format!("aeos-test-shell-{}", std::process::id());
        let program = std::env::current_exe()?;
        let Role::Owner(listener) = claim(&name, &program)? else {
            panic!("expected to own a new pipe");
        };
        let server = thread::spawn(move || {
            let owner = Owner::default();
            let stream = listener.accept().unwrap();
            thread::scope(|scope| {
                let client = scope.spawn(|| owner.serve(&stream, work));
                while owner.lock().count == 0 {
                    thread::yield_now();
                }
                owner.wait_for_clients();
                assert_eq!(owner.lock().clients, 0);
                client.join().unwrap();
            });
        });
        let Role::Client(owner, stream) = claim(&name, &program)? else {
            panic!("expected one owner");
        };
        assert!(owner.is_running());
        assert_eq!(
            ask(stream, RECOVER, SILENCE_WAIT),
            Some(left(Step::Windows))
        );
        server.join().unwrap();
        assert_eq!(RUNS.load(Ordering::SeqCst), 1);
        assert_eq!(request(&name, &program, RECOVER, work), left(Step::Windows));
        assert_eq!(RUNS.load(Ordering::SeqCst), 2);
        Ok(())
    }

    #[test]
    fn published_builds_refuse_to_switch_the_desktop() -> Result<()> {
        let name = format!("aeos-test-shell-switch-{}", std::process::id());
        let listener = pipe::listener(name.clone())?;
        let server = thread::spawn(move || {
            let owner = Owner::default();
            for _ in 0..2 {
                let stream = listener.accept().unwrap();
                owner.serve(&stream, |_| panic!("expected no switch"));
            }
        });
        for message in [Message::TakeDesktop, Message::ReturnDesktop] {
            let outcome = ask(pipe::open(&name, CONNECT_WAIT)?, message, SILENCE_WAIT);
            let problem = outcome.and_then(|outcome| outcome.error);
            assert!(problem.is_some_and(|problem| problem.contains("development builds")));
        }
        server.join().unwrap();
        Ok(())
    }

    #[test]
    fn a_waiting_switch_gives_way_to_anything_else() {
        let owner = Owner::default();
        let wait = || {
            while !replacement::is_canceled() {
                thread::yield_now();
            }
            Outcome::failed("canceled")
        };
        for message in [RECOVER, Message::Start, Message::ReturnDesktop] {
            thread::scope(|scope| {
                let switch = scope.spawn(|| owner.run(Message::TakeDesktop, wait));
                while owner.lock().running.is_none() {
                    thread::yield_now();
                }
                let is_next_canceled = owner.run(message, || {
                    left(if replacement::is_canceled() {
                        Step::Shell
                    } else {
                        Step::Windows
                    })
                });
                assert_eq!(is_next_canceled, left(Step::Windows));
                assert_eq!(switch.join().unwrap(), Outcome::failed("canceled"));
            });
        }
    }

    #[test]
    fn an_owner_that_exits_early_gives_no_outcome() -> Result<()> {
        let name = format!("aeos-test-shell-gone-{}", std::process::id());
        let program = std::env::current_exe()?;
        let Role::Owner(listener) = claim(&name, &program)? else {
            panic!("expected to own a new pipe");
        };
        let server = thread::spawn(move || {
            let stream = listener.accept().unwrap();
            pipe::read(&stream, pipe::CLIENT_WAIT, pipe::MAX_REQUEST_BYTES).unwrap();
            answer(&stream, Answer::Working);
        });
        let stream = pipe::open(&name, CONNECT_WAIT)?;
        assert_eq!(ask(stream, RECOVER, SILENCE_WAIT), None);
        server.join().unwrap();
        Ok(())
    }

    #[test]
    fn a_client_waits_for_a_slow_owner_but_not_for_a_frozen_one() -> Result<()> {
        const SILENCE: Duration = Duration::from_millis(300);
        let name = format!("aeos-test-shell-frozen-{}", std::process::id());
        let listener = pipe::listener(name.clone())?;
        let (release, is_released) = mpsc::channel::<()>();
        let server = thread::spawn(move || {
            for is_frozen in [false, true] {
                let stream = listener.accept().unwrap();
                pipe::read(&stream, pipe::CLIENT_WAIT, pipe::MAX_REQUEST_BYTES).unwrap();
                answer(&stream, Answer::Working);
                if is_frozen {
                    let _ = is_released.recv();
                    return;
                }
                for _ in 0..5 {
                    thread::sleep(SILENCE / 3);
                    answer(&stream, Answer::Working);
                }
                answer(&stream, Answer::Finished(left(Step::Shell)));
            }
        });
        let slow = ask(pipe::open(&name, CONNECT_WAIT)?, RECOVER, SILENCE);
        assert_eq!(slow, Some(left(Step::Shell)));
        let started = Instant::now();
        let frozen = ask(pipe::open(&name, CONNECT_WAIT)?, RECOVER, SILENCE);
        assert_eq!(frozen, None);
        assert!(started.elapsed() < SILENCE_WAIT);
        drop(release);
        server.join().unwrap();
        Ok(())
    }

    #[test]
    fn an_owner_reports_until_its_work_ends_or_takes_too_long() {
        let ms = Duration::from_millis;
        let reports = AtomicU32::new(0);
        let report = || {
            reports.fetch_add(1, Ordering::SeqCst);
            Ok(())
        };
        let work = |time| {
            move || {
                thread::sleep(time);
                "done"
            }
        };
        assert_eq!(
            while_reporting(ms(20), ms(5000), report, work(ms(200))),
            "done"
        );
        assert!(reports.swap(0, Ordering::SeqCst) >= 2);
        assert_eq!(
            while_reporting(ms(5000), ms(5000), report, work(ms(0))),
            "done"
        );
        assert_eq!(reports.load(Ordering::SeqCst), 0);
        assert_eq!(
            while_reporting(ms(20), ms(0), report, work(ms(100))),
            "done"
        );
        assert_eq!(reports.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn recovery_runs_without_joining_another_program_that_holds_the_pipe() -> Result<()> {
        let name = format!("aeos-test-shell-other-{}", std::process::id());
        let _listener = pipe::listener(name.clone())?;
        let other = PathBuf::from(std::env::var("SystemRoot")?).join(r"System32\where.exe");
        assert!(claim(&name, &other).is_err());
        // That connection used up the pipe, like one to a stuck owner does.
        let started = Instant::now();
        assert!(pipe::open(&name, CONNECT_WAIT).is_err());
        assert!(started.elapsed() < 2 * CONNECT_WAIT);
        Ok(())
    }
}
