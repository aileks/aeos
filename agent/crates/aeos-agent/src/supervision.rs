//! Restarts a part of Aeos that stops, and returns to Windows if that doesn't help. Waits on processes, so it
//! does nothing while they run.

use crate::{
    Result, desktop, identity, journal, keys, log, pipe,
    supervisor::{self, Owner},
    tasks, waku,
};
use aeos_agent_core::Request;
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{
        Condvar, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use windows::Win32::{
    Foundation::{HANDLE, WAIT_OBJECT_0},
    System::{
        Threading::{CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects},
        WindowsProgramming::QueryUnbiasedInterruptTime,
    },
    UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN},
};

/// Replacements before Windows comes back, counted across both parts.
const ATTEMPTS: u32 = 2;
/// How long both parts have to run before the count starts over.
const HEALTHY_WAIT: Duration = Duration::from_secs(60);
/// How long a part gets to start or answer.
const STALL_WAIT: Duration = Duration::from_secs(15);
/// Windows can refuse to start a packaged app right after sign-in.
const START_AGAIN: Duration = Duration::from_secs(5);
/// How long a shell that can't load its files gets before it counts as failed.
const LOAD_ERROR_WAIT: Duration = Duration::from_secs(3);
/// How long Windows gets to restart Explorer itself.
const EXPLORER_GRACE: Duration = Duration::from_secs(3);
/// Explorer exits within `HEALTHY_WAIT` before Aeos leaves it to Windows.
const EXPLORER_EXITS: usize = 3;
/// How long Explorer gets to reserve the bar's space again.
const WORK_AREA_WAIT: Duration = Duration::from_secs(2);
/// The first sign-in can take a while, and Aeos works without a supervisor until then.
const FIRST_ARRIVAL_WAIT: Duration = Duration::from_secs(60);
/// Only while setup runs or Explorer hasn't appeared yet after sign-in.
const RECHECK: Duration = Duration::from_secs(2);
const EXPLORER_ARRIVAL_WAIT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Part {
    Shell,
    Agent,
}

impl Part {
    fn name(self) -> &'static str {
        match self {
            Self::Shell => "The Aeos shell",
            Self::Agent => "The Aeos agent",
        }
    }

    fn task(self) -> &'static str {
        match self {
            Self::Shell => tasks::WAKU,
            Self::Agent => tasks::AGENT,
        }
    }
}

/// Time since Windows started, without sleep. A part can't answer while the PC sleeps.
fn awake() -> Duration {
    let mut time = 0;
    let _ = unsafe { QueryUnbiasedInterruptTime(&mut time) };
    Duration::from_nanos(time * 100)
}

fn is_signing_out() -> bool {
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}

#[derive(Debug, Default)]
struct Budget {
    used: u32,
    healthy_since: Option<Duration>,
}

impl Budget {
    /// Counts a replacement. Returns false if none are left.
    fn take(&mut self) -> bool {
        self.healthy_since = None;
        let is_left = self.used < ATTEMPTS;
        self.used += u32::from(is_left);
        is_left
    }

    fn healthy(&mut self, now: Duration) {
        self.healthy_since.get_or_insert(now);
    }

    fn reset_at(&self) -> Option<Duration> {
        self.healthy_since
            .filter(|_| self.used > 0)
            .map(|since| since + HEALTHY_WAIT)
    }

    fn expire(&mut self, now: Duration) -> bool {
        let is_over = self.reset_at().is_some_and(|at| now >= at);
        if is_over {
            self.used = 0;
        }
        is_over
    }
}

/// A restarted supervisor continues with the same count.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct SavedCount {
    session: i64,
    used: u32,
}

fn count_path() -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var("LOCALAPPDATA")?).join(r"aeos\supervisor.json"))
}

fn load_count() -> u32 {
    let load = || -> Result<u32> {
        let saved: SavedCount = journal::read(&count_path()?)?;
        Ok(if saved.session == identity::logon_time()? {
            saved.used.min(ATTEMPTS)
        } else {
            0
        })
    };
    load().unwrap_or(0)
}

fn save_count(used: u32) {
    let save = || -> Result<()> {
        let session = identity::logon_time()?;
        journal::write(&count_path()?, &SavedCount { session, used })
    };
    if let Err(error) = save() {
        log::basic(format!("Couldn't save the restart count: {error}"));
    }
}

/// What `replace` needs from Windows.
trait Parts {
    /// Returns once the part is ready.
    fn start(&mut self, part: Part) -> Result<()>;
    fn save(&mut self, used: u32);
    /// The user returned to Windows meanwhile.
    fn is_canceled(&self) -> bool;
}

#[derive(Debug, PartialEq, Eq)]
enum Replaced {
    Running,
    Canceled,
    GaveUp,
}

fn replace(budget: &mut Budget, parts: &mut impl Parts, part: Part) -> Replaced {
    while !parts.is_canceled() {
        if !budget.take() {
            return Replaced::GaveUp;
        }
        parts.save(budget.used);
        log::basic(format!(
            "Restarting {part:?}, attempt {} of {ATTEMPTS}",
            budget.used
        ));
        match parts.start(part) {
            Ok(()) => return Replaced::Running,
            Err(error) => log::basic(format!("{part:?} didn't start: {error}")),
        }
    }
    Replaced::Canceled
}

static WAKE: OnceLock<usize> = OnceLock::new();
/// Aeos is off for this session, so nothing gets restarted.
static OFF: AtomicBool = AtomicBool::new(false);
/// Held while anything starts or stops a part.
static WORK: Mutex<()> = Mutex::new(());
static REPORTS: Mutex<Vec<Part>> = Mutex::new(Vec::new());
/// The user started Aeos again, so an earlier quit and count no longer matter.
static STARTED: AtomicBool = AtomicBool::new(false);
/// Whether the taskbar was on auto-hide before the first waku of this run. A waku that crashed can leave the next
/// one with the wrong answer.
static WAS_AUTO_HIDDEN: Mutex<Option<bool>> = Mutex::new(None);
/// The last failure, for the recovery window.
static PROBLEM: Mutex<Option<String>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

fn wake() {
    if let Some(&event) = WAKE.get() {
        let _ = unsafe { SetEvent(HANDLE(event as *mut _)) };
    }
}

/// Call before anything can ask for a change.
pub(crate) fn set_off(is_off: bool) {
    OFF.store(is_off, Ordering::SeqCst);
}

/// Waits for a restart that is running to notice, then keeps any other from starting.
pub(crate) fn turn_off() -> MutexGuard<'static, ()> {
    OFF.store(true, Ordering::SeqCst);
    let work = lock(&WORK);
    wake();
    work
}

pub(crate) fn problem() -> Option<String> {
    lock(&PROBLEM).take()
}

fn failed(problem: String) {
    log::basic(&problem);
    *lock(&PROBLEM) = Some(problem);
}

/// Whether this process started Aeos again.
pub(crate) fn has_started() -> bool {
    STARTED.load(Ordering::SeqCst)
}

pub(crate) fn work() -> MutexGuard<'static, ()> {
    lock(&WORK)
}

/// Call once the taskbar is back. Until Aeos starts again, any change to auto-hide is the user's.
pub(crate) fn forget_auto_hidden() {
    *lock(&WAS_AUTO_HIDDEN) = None;
}

pub(crate) fn turn_on() {
    forget_auto_hidden();
    save_count(0);
    STARTED.store(true, Ordering::SeqCst);
    OFF.store(false, Ordering::SeqCst);
    wake();
}

/// The supervisor checks parts itself, so it doesn't report them.
pub(crate) fn is_supervisor() -> bool {
    WAKE.get().is_some()
}

/// Someone waited too long for this part.
pub(crate) fn report(part: Part) {
    lock(&REPORTS).push(part);
    wake();
}

pub(crate) fn was_auto_hidden() -> Option<bool> {
    lock(&WAS_AUTO_HIDDEN).or_else(desktop::saved_auto_hide)
}

/// Whether the part answers. Only its own interface and window threads can.
fn answers(part: Part) -> bool {
    match part {
        Part::Shell => waku::status().is_ok(),
        Part::Agent => pipe::ask_ok(Request::Windows, pipe::CLIENT_WAIT).is_ok(),
    }
}

/// Whether the part answers and loaded without an error.
fn is_healthy(part: Part) -> bool {
    match part {
        Part::Shell => matches!(waku::status(), Ok((_, None))),
        Part::Agent => answers(part),
    }
}

/// Starts the part if it isn't running and waits until it's ready.
pub(crate) fn start_ready(part: Part, is_canceled: impl Fn() -> bool) -> Result<()> {
    let began = awake();
    let mut last_start: Option<Duration> = None;
    let mut load_error: Option<Duration> = None;
    loop {
        let now = awake();
        let is_ready = match part {
            Part::Agent => answers(part),
            Part::Shell => match waku::status() {
                Ok((_, Some(error))) => {
                    if now - *load_error.get_or_insert(now) >= LOAD_ERROR_WAIT {
                        return Err(format!("The shell reported an error: {error}").into());
                    }
                    false
                }
                status => status.is_ok(),
            },
        };
        if is_ready {
            return Ok(());
        }
        if is_canceled() {
            return Err("Canceled".into());
        }
        if now - began >= STALL_WAIT {
            return Err(format!("The \"{}\" task wasn't ready in time", part.task()).into());
        }
        let is_due = last_start.is_none_or(|last| now - last >= START_AGAIN);
        if is_due && !tasks::is_running(part.task())? {
            tasks::run(part.task())?;
            last_start = Some(now);
        }
        thread::sleep(POLL);
    }
}

/// Ends a part that doesn't get ready, because a frozen one keeps its place until it's gone.
pub(crate) fn start_or_replace(part: Part) -> Result<()> {
    let Err(error) = start_ready(part, || false) else {
        return Ok(());
    };
    log::basic(format!("Replacing {part:?}: {error}"));
    end(part)?;
    start_ready(part, || false)
}

fn end(part: Part) -> Result<()> {
    match part {
        Part::Shell => waku::close(),
        Part::Agent => supervisor::end_agent(),
    }
}

fn stop(part: Part) {
    if let Err(error) = end(part) {
        log::basic(format!("Couldn't stop {part:?}: {error}"));
    }
}

struct Installed;

impl Parts for Installed {
    fn start(&mut self, part: Part) -> Result<()> {
        if part == Part::Shell {
            let saved = desktop::saved_auto_hide();
            let mut original = lock(&WAS_AUTO_HIDDEN);
            *original = original.or(saved);
        }
        let started = start_ready(part, || self.is_canceled());
        if started.is_err() && !self.is_canceled() {
            stop(part);
        }
        started
    }

    fn save(&mut self, used: u32) {
        save_count(used);
    }

    fn is_canceled(&self) -> bool {
        OFF.load(Ordering::SeqCst)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Signal {
    Wake,
    Exited(Part),
    ExplorerExited,
    Timeout,
}

struct Supervision<'a> {
    owner: &'a Owner,
    wake: identity::Owned,
    budget: Budget,
    shell: Option<identity::Process>,
    agent: Option<identity::Process>,
    explorer: Option<identity::Process>,
    /// waku was told to quit, so it stays closed.
    has_quit: bool,
    explorer_exits: Vec<Duration>,
    /// When Aeos last started to look for Explorer.
    explorer_since: Duration,
}

/// Runs until Windows ends the process.
pub(crate) fn run(owner: &Owner) -> Result<()> {
    let wake = identity::Owned(unsafe { CreateEventW(None, false, false, None)? });
    let _ = WAKE.set(wake.0.0 as usize);
    let mut supervision = Supervision {
        owner,
        wake,
        budget: Budget {
            used: load_count(),
            healthy_since: None,
        },
        shell: None,
        agent: None,
        explorer: None,
        has_quit: false,
        explorer_exits: Vec::new(),
        explorer_since: awake(),
    };
    loop {
        supervision.step();
        // The user can still cancel this.
        while is_signing_out() {
            thread::sleep(RECHECK);
        }
    }
}

impl Supervision<'_> {
    fn step(&mut self) {
        let mut has_given_up = false;
        if OFF.load(Ordering::SeqCst) {
            self.forget();
        } else {
            let _work = lock(&WORK);
            has_given_up = !self.attach();
        }
        if !has_given_up {
            let signal = self.wait();
            let _work = lock(&WORK);
            // Starting Aeos again replaces the agent, and that exit isn't a crash.
            if STARTED.swap(false, Ordering::SeqCst) {
                self.forget();
                return;
            }
            has_given_up = !OFF.load(Ordering::SeqCst) && !self.handle(signal);
        }
        if has_given_up {
            log::basic("Restarting didn't help");
            self.owner.give_up();
        }
    }

    /// A new start brings new processes and a new count.
    fn forget(&mut self) {
        self.shell = None;
        self.agent = None;
        self.explorer = None;
        self.explorer_since = awake();
        self.has_quit = false;
        self.explorer_exits.clear();
        self.budget = Budget::default();
    }

    fn process(&mut self, part: Part) -> &mut Option<identity::Process> {
        match part {
            Part::Shell => &mut self.shell,
            Part::Agent => &mut self.agent,
        }
    }

    /// Starts and follows what isn't followed yet. Returns false if that failed too often.
    fn attach(&mut self) -> bool {
        for part in [Part::Agent, Part::Shell] {
            if self.process(part).is_some()
                || (part == Part::Shell && self.has_quit)
                || (identity::maintenance_is_running() && !is_healthy(part))
            {
                continue;
            }
            // The first start isn't a replacement.
            if let Err(error) = Installed.start(part) {
                if Installed.is_canceled() {
                    return true;
                }
                log::basic(error);
                failed(format!("{} didn't start.", part.name()));
                if !self.replace(part) {
                    return false;
                }
                continue;
            }
            self.follow(part);
        }
        if self.explorer.is_none() {
            self.explorer = desktop::process();
        }
        if self.agent.is_some() && (self.shell.is_some() || self.has_quit) {
            self.budget.healthy(awake());
        }
        true
    }

    fn replace(&mut self, part: Part) -> bool {
        *self.process(part) = None;
        if identity::maintenance_is_running() {
            // Setup starts and stops parts itself, and a rollback replaces a version that doesn't work.
            return true;
        }
        let replaced = replace(&mut self.budget, &mut Installed, part);
        if replaced == Replaced::Running {
            log::basic(format!("{part:?} is running again"));
            self.follow(part);
        }
        replaced != Replaced::GaveUp
    }

    fn follow(&mut self, part: Part) {
        let found = match part {
            Part::Shell => waku::process(),
            Part::Agent => supervisor::agent_process().and_then(|agent| {
                pipe::ask_ok(Request::Supervise, pipe::CLIENT_WAIT)?;
                Ok(agent)
            }),
        };
        match found {
            Ok(process) => *self.process(part) = Some(process),
            // It stopped again already, or the agent refused. The next pass tries again.
            Err(error) => log::basic(format!("Couldn't follow {part:?}: {error}")),
        }
    }

    fn wait(&mut self) -> Signal {
        let mut handles = vec![self.wake.0];
        let mut signals = vec![Signal::Wake];
        for (process, signal) in [
            (&self.shell, Signal::Exited(Part::Shell)),
            (&self.agent, Signal::Exited(Part::Agent)),
            (&self.explorer, Signal::ExplorerExited),
        ] {
            if let Some(process) = process {
                handles.push(process.handle());
                signals.push(signal);
            }
        }
        let result = unsafe { WaitForMultipleObjects(&handles, false, self.timeout()) };
        signals
            .get((result.0 - WAIT_OBJECT_0.0) as usize)
            .copied()
            .unwrap_or(Signal::Timeout)
    }

    fn timeout(&self) -> u32 {
        if OFF.load(Ordering::SeqCst) {
            return INFINITE;
        }
        let now = awake();
        let reset = self.budget.reset_at().map(|at| at.saturating_sub(now));
        let is_missing = self.agent.is_none() || (self.shell.is_none() && !self.has_quit);
        let awaits_explorer =
            self.explorer.is_none() && now - self.explorer_since < EXPLORER_ARRIVAL_WAIT;
        let recheck = (is_missing || awaits_explorer).then_some(RECHECK);
        match [reset, recheck].into_iter().flatten().min() {
            // Rounded up, so it doesn't wake just before the reset.
            Some(wait) => wait.as_millis() as u32 + 1,
            None => INFINITE,
        }
    }

    /// Returns false if restarting failed too often.
    fn handle(&mut self, signal: Signal) -> bool {
        match signal {
            Signal::Timeout => {
                if self.budget.expire(awake()) {
                    save_count(0);
                }
                true
            }
            Signal::Wake => {
                let reports = std::mem::take(&mut *lock(&REPORTS));
                for part in [Part::Agent, Part::Shell] {
                    if reports.contains(&part) && !self.check(part) {
                        return false;
                    }
                }
                true
            }
            Signal::Exited(part) => self.exited(part),
            Signal::ExplorerExited => self.explorer_exited(),
        }
    }

    fn exited(&mut self, part: Part) -> bool {
        let code = self
            .process(part)
            .take()
            .and_then(|process| process.exit_code());
        if is_signing_out() {
            return true;
        }
        if part == Part::Shell && code == Some(0) {
            log::basic("The shell was closed");
            self.has_quit = true;
            return true;
        }
        if identity::maintenance_is_running() {
            log::basic(format!("{part:?} stopped during setup"));
            return true;
        }
        log::basic(format!("Exit code {code:?}"));
        failed(format!("{} stopped unexpectedly.", part.name()));
        self.replace(part)
    }

    /// Replaces a part that gives no answer for `STALL_WAIT`.
    fn check(&mut self, part: Part) -> bool {
        let began = awake();
        while awake() - began < STALL_WAIT {
            let is_gone = self
                .process(part)
                .as_ref()
                .is_none_or(|process| process.exit_code().is_some());
            // Its exit is handled separately.
            if is_gone || Installed.is_canceled() || answers(part) {
                return true;
            }
            thread::sleep(POLL);
        }
        failed(format!("{} stopped responding.", part.name()));
        match self.process(part).take() {
            // A stuck agent can stop taking connections, so end the process itself.
            Some(agent) if part == Part::Agent => {
                if let Err(error) = agent.end() {
                    log::basic(format!("Couldn't end the agent: {error}"));
                }
            }
            _ => stop(part),
        }
        self.replace(part)
    }

    /// Keeps Aeos running. Hidden windows stay hidden until workspaces resume.
    fn explorer_exited(&mut self) -> bool {
        self.explorer = None;
        self.explorer_since = awake();
        if is_signing_out() || identity::maintenance_is_running() {
            return true;
        }
        // Windows keeps the old work areas until the next Explorer sets its own.
        let areas = desktop::work_areas();
        let now = awake();
        self.explorer_exits.retain(|&at| now - at < HEALTHY_WAIT);
        self.explorer_exits.push(now);
        log::basic("Explorer stopped");
        if self.explorer_exits.len() >= EXPLORER_EXITS {
            failed("Explorer kept stopping.".into());
            return false;
        }
        if !wait_until(EXPLORER_GRACE, desktop::is_ready) {
            log::basic("Starting Explorer");
            let started = desktop::start_explorer()
                .map(drop)
                .and_then(|()| desktop::wait_until_ready());
            if let Err(error) = started {
                log::basic(error);
                failed("Explorer stopped and didn't start again.".into());
                return false;
            }
        }
        self.explorer = desktop::process();
        if let Err(error) = pipe::ask_ok(Request::ExplorerReturned, pipe::CLIENT_WAIT) {
            log::basic(format!("Couldn't resume workspaces: {error}"));
        }
        if self.shell.is_none() {
            return true;
        }
        // waku 0.13.4 reserves the bar's space only when it creates its windows.
        let is_reserved = || desktop::work_areas() == areas;
        match waku::reload() {
            Ok(()) if wait_until(WORK_AREA_WAIT, is_reserved) => return true,
            Ok(()) => log::basic("Reloading the shell didn't reserve the bar's space"),
            Err(error) => log::basic(format!("Couldn't reload the shell: {error}")),
        }
        log::basic("Restarting the shell");
        self.shell = None;
        stop(Part::Shell);
        // Not a failure, unless the shell doesn't start.
        if Installed.start(Part::Shell).is_err() {
            return Installed.is_canceled() || self.replace(Part::Shell);
        }
        self.follow(Part::Shell);
        true
    }
}

fn wait_until(limit: Duration, ready: impl Fn() -> bool) -> bool {
    let began = awake();
    while !ready() {
        if awake() - began >= limit || Installed.is_canceled() {
            return false;
        }
        thread::sleep(POLL);
    }
    true
}

// The agent's side.

/// Process ID of the supervisor that arrived last.
static ATTENDED: Mutex<Option<u32>> = Mutex::new(None);
static ARRIVED: Condvar = Condvar::new();
static LAST_RESTART: Mutex<Option<Duration>> = Mutex::new(None);

/// The supervisor asks for this when it finds a new agent.
pub(crate) fn attend(pid: u32) -> Result<()> {
    let supervisor = identity::Process::open(pid, &supervisor::program()?)?;
    *lock(&ATTENDED) = Some(pid);
    ARRIVED.notify_all();
    thread::spawn(move || {
        supervisor.wait();
        let mut attended = lock(&ATTENDED);
        if *attended != Some(pid) {
            return;
        }
        *attended = None;
        drop(attended);
        bring_back();
    });
    Ok(())
}

pub(crate) fn expect_supervisor() {
    thread::spawn(|| {
        if !has_arrived_within(FIRST_ARRIVAL_WAIT) {
            bring_back();
        }
    });
}

fn has_arrived_within(limit: Duration) -> bool {
    let (attended, _) = ARRIVED
        .wait_timeout_while(lock(&ATTENDED), limit, |pid| pid.is_none())
        .unwrap_or_else(|e| e.into_inner());
    attended.is_some()
}

/// Doesn't wait for a program that is missing or ends right away.
fn supervisor_returns() -> bool {
    let began = awake();
    while awake() - began < STALL_WAIT {
        if has_arrived_within(Duration::from_secs(1)) {
            return true;
        }
        if !tasks::is_running(tasks::SUPERVISOR).unwrap_or(true) {
            return false;
        }
    }
    false
}

/// Restarts the supervisor once. If it stops again soon, or doesn't start, Windows comes back without it.
fn bring_back() {
    while identity::maintenance_is_running() || is_signing_out() {
        if has_arrived_within(RECHECK) {
            return;
        }
    }
    if keys::disabled().is_some() {
        return;
    }
    log::basic("The supervisor isn't running");
    let now = awake();
    let is_first = lock(&LAST_RESTART)
        .replace(now)
        .is_none_or(|last| now - last >= HEALTHY_WAIT);
    if is_first {
        match tasks::start(tasks::SUPERVISOR) {
            Ok(()) if supervisor_returns() => return,
            Ok(()) => log::basic("The supervisor didn't start in time"),
            Err(error) => log::basic(error),
        }
        // A recovery can replace the supervisor.
        if keys::disabled().is_some() {
            return;
        }
    }
    keys::suspend();
    if let Some(problem) = supervisor::return_without_supervisor().problem() {
        log::basic(format!("Couldn't return to Windows: {problem}"));
    }
    // Only to say what happened. If it stops again, nothing restarts it.
    let _ = tasks::run(tasks::SUPERVISOR);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seconds(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    /// Answers each start in turn, and succeeds once the answers run out.
    #[derive(Default)]
    struct Fake {
        failures: Vec<bool>,
        started: Vec<Part>,
        saved: Vec<u32>,
        cancel_after: Option<usize>,
    }

    impl Parts for Fake {
        fn start(&mut self, part: Part) -> Result<()> {
            self.started.push(part);
            let fails = !self.failures.is_empty() && self.failures.remove(0);
            if fails { Err("test".into()) } else { Ok(()) }
        }

        fn save(&mut self, used: u32) {
            self.saved.push(used);
        }

        fn is_canceled(&self) -> bool {
            self.cancel_after
                .is_some_and(|starts| self.started.len() >= starts)
        }
    }

    #[test]
    fn both_parts_share_two_attempts() {
        let (mut budget, mut parts) = (Budget::default(), Fake::default());
        assert_eq!(
            replace(&mut budget, &mut parts, Part::Shell),
            Replaced::Running
        );
        assert_eq!(
            replace(&mut budget, &mut parts, Part::Agent),
            Replaced::Running
        );
        // The second attempt keeps running. Only another failure returns to Windows.
        assert_eq!(
            replace(&mut budget, &mut parts, Part::Shell),
            Replaced::GaveUp
        );
        assert_eq!(parts.started, [Part::Shell, Part::Agent]);
        assert_eq!(parts.saved, [1, 2]);
    }

    #[test]
    fn a_failed_start_uses_the_next_attempt() {
        let mut parts = Fake {
            failures: vec![true, false],
            ..Fake::default()
        };
        let mut budget = Budget::default();
        assert_eq!(
            replace(&mut budget, &mut parts, Part::Agent),
            Replaced::Running
        );
        assert_eq!(budget.used, 2);

        let mut parts = Fake {
            failures: vec![true, true],
            ..Fake::default()
        };
        // A restarted supervisor continues with the attempt an earlier one used.
        let mut budget = Budget {
            used: 1,
            healthy_since: None,
        };
        assert_eq!(
            replace(&mut budget, &mut parts, Part::Shell),
            Replaced::GaveUp
        );
        assert_eq!(parts.started, [Part::Shell]);
    }

    #[test]
    fn the_count_resets_after_sixty_healthy_seconds() {
        let mut budget = Budget::default();
        assert!(budget.take());
        assert_eq!(budget.reset_at(), None);
        budget.healthy(seconds(100));
        // Staying healthy doesn't move the deadline.
        budget.healthy(seconds(130));
        assert_eq!(budget.reset_at(), Some(seconds(160)));
        assert!(!budget.expire(seconds(159)));
        // A failure at 59 seconds starts the wait over and keeps the count.
        assert!(budget.take());
        assert_eq!(budget.used, 2);
        assert!(!budget.expire(seconds(200)));
        budget.healthy(seconds(200));
        assert!(budget.expire(seconds(260)));
        assert_eq!(budget.used, 0);
        assert_eq!(budget.reset_at(), None);
        assert!(budget.take());
    }

    #[test]
    fn returning_to_windows_cancels_a_restart_without_using_more_attempts() {
        let mut parts = Fake {
            failures: vec![true, true],
            cancel_after: Some(1),
            ..Fake::default()
        };
        let mut budget = Budget::default();
        assert_eq!(
            replace(&mut budget, &mut parts, Part::Shell),
            Replaced::Canceled
        );
        assert_eq!(parts.started, [Part::Shell]);
        assert_eq!(budget.used, 1);
    }

    #[test]
    fn the_awake_clock_moves() {
        let began = awake();
        thread::sleep(Duration::from_millis(30));
        let passed = awake() - began;
        assert!(passed >= Duration::from_millis(10) && passed < seconds(5));
    }
}
