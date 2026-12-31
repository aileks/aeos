//! Shell COM calls pump messages and can reenter the window manager.
//! Callbacks must queue events and leave state changes to the main loop.

use super::{
    Ask, Command, LIFECYCLE, MANAGER, WAKE, cloak, hidden, pins::Pins, platform, set_off, take,
};
use crate::{Result, active_tracking, desktop, identity, journal, log, settings};
use aeos_agent_core::{
    geometry::Rect,
    keys::{Action, Order},
    layout::Layout,
    tiling::{self, Tiling, Verdict},
    workspaces::{COUNT, Display, Focus, Neighbor, Placement, WindowId, Workspaces},
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    fs,
    panic::{self, AssertUnwindSafe},
    path::PathBuf,
    sync::mpsc::{Receiver, Sender, channel},
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::HMONITOR,
        System::{
            Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
            LibraryLoader::GetModuleHandleW,
            RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification},
            Threading::GetCurrentThreadId,
        },
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::w,
};

/// Ignore transient focus on hidden windows after another window disappears.
const QUIET: Duration = Duration::from_millis(300);
/// Limit how long a shortcut launch can claim focus for a new window.
const LAUNCH_WAIT: Duration = Duration::from_secs(5);
/// Windows reports a display change before the work areas settle.
const DISPLAY_WAIT_MS: u32 = 400;
/// Apps resize themselves after a DPI change or on opening, so windows are placed again.
const SETTLE_MS: u32 = 250;
const FOLLOW_TRIES: u8 = 5;
const RETRY_MS: u32 = 250;
/// Checks for a window without a title before it's left alone.
const RETRIES: u8 = 20;
const SAVE_MS: u32 = 1000;
/// Failed tries before a visible window counts as one Windows won't hide.
const REFUSALS: u8 = 3;
/// First wait before going back to workspaces after a failure. Doubles up to the longest wait.
const RESUME_MS: u32 = 1000;
const RESUME_LONGEST_MS: u32 = 60_000;
const NOTIFY_WAIT: Duration = Duration::from_millis(100);
/// An app can take the focus back while its window is being hidden, so check a few times.
const FOCUS_MS: u32 = 100;
const FOCUS_CHECKS: u8 = 5;

const SETTLE_TIMER: usize = 1;
const DISPLAY_TIMER: usize = 2;
const RETRY_TIMER: usize = 3;
const SAVE_TIMER: usize = 4;
const RELEASE_TIMER: usize = 5;
const PANEL_TIMER: usize = 6;
const RESUME_TIMER: usize = 7;
const FOCUS_TIMER: usize = 8;

// Values from WinUser.h and WtsApi32.h.
const SPI_SETWORKAREA: usize = 0x2F;
const PBT_APMRESUMESUSPEND: usize = 0x7;
const PBT_APMRESUMEAUTOMATIC: usize = 0x12;
const WTS_CONSOLE_CONNECT: usize = 0x1;
const WTS_REMOTE_CONNECT: usize = 0x3;
const WTS_SESSION_UNLOCK: usize = 0x8;

const EVENTS: [(u32, u32); 6] = [
    (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
    (EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND),
    (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
    (EVENT_OBJECT_CREATE, EVENT_OBJECT_HIDE),
    (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE),
    (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
];

enum Input {
    Event(u32, HWND),
    Displays,
    ExplorerRestarted,
    EndSession,
}

thread_local! {
    static INBOX: RefCell<Vec<Input>> = const { RefCell::new(Vec::new()) };
    static THREAD: Cell<u32> = const { Cell::new(0) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

fn push(input: Input) {
    let first = INBOX.with(|inbox| {
        let mut inbox = inbox.borrow_mut();
        inbox.push(input);
        inbox.len() == 1
    });
    if first {
        unsafe {
            let _ = PostThreadMessageW(THREAD.get(), WAKE, WPARAM(0), LPARAM(0));
        }
    }
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    if object == OBJID_WINDOW.0 && child == CHILDID_SELF as i32 && !window.is_invalid() {
        push(Input::Event(event, window));
    }
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_DISPLAYCHANGE => push(Input::Displays),
        WM_SETTINGCHANGE if wparam.0 == SPI_SETWORKAREA => push(Input::Displays),
        WM_POWERBROADCAST if matches!(wparam.0, PBT_APMRESUMESUSPEND | PBT_APMRESUMEAUTOMATIC) => {
            push(Input::Displays);
        }
        WM_WTSSESSION_CHANGE
            if matches!(
                wparam.0,
                WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT | WTS_SESSION_UNLOCK
            ) =>
        {
            push(Input::Displays);
        }
        WM_QUERYENDSESSION => {
            push(Input::EndSession);
            return LRESULT(1);
        }
        _ if message != 0 && message == TASKBAR_CREATED.get() => push(Input::ExplorerRestarted),
        _ => {}
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// Display, power, and session broadcasts require a top-level window.
struct MessageWindow(HWND);

/// Keeps maximized windows below the bar. Without Explorer, a bar can't reserve its space itself, and Windows frees
/// it whenever the displays change.
fn reserve_bars(displays: &mut [Display], panels: &[Rect]) {
    let free: Vec<Rect> = displays
        .iter()
        .map(|display| display.beside_bars(panels))
        .collect();
    // A shell that is restarting has no bar for a moment.
    let has_bar = displays.iter().zip(&free).any(|(d, &f)| d.bounds != f);
    if !has_bar || displays.iter().zip(&free).all(|(d, &f)| d.work == f) {
        return;
    }
    let areas: Vec<_> = free
        .iter()
        .map(|area| [area.left, area.top, area.right, area.bottom])
        .collect();
    // Windows tells every program, and one that hangs would hold up this thread.
    thread::spawn(move || {
        // Otherwise Windows takes the numbers for scaled ones and refuses them above 100%.
        platform::per_monitor_aware();
        if let Err(error) = desktop::set_work_areas(&areas) {
            log::basic(error);
        }
    });
    for (display, area) in displays.iter_mut().zip(free) {
        display.work = area;
    }
}

impl MessageWindow {
    fn new() -> Result<Self> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let class = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance.into(),
                lpszClassName: w!("AeosWindowManager"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let window = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("AeosWindowManager"),
                w!("Aeos window manager"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            )?;
            TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
            WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION)?;
            Ok(Self(window))
        }
    }

    fn start_timer(&self, id: usize, ms: u32) {
        unsafe { SetTimer(Some(self.0), id, ms, None) };
    }

    fn stop_timer(&self, id: usize) {
        unsafe {
            let _ = KillTimer(Some(self.0), id);
        }
    }
}

impl Drop for MessageWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

struct Hooks(Vec<HWINEVENTHOOK>);

impl Hooks {
    fn new() -> Result<Self> {
        let mut hooks = Self(vec![]);
        for (first, last) in EVENTS {
            let hook = unsafe {
                SetWinEventHook(
                    first,
                    last,
                    None,
                    Some(on_event),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                )
            };
            if hook.is_invalid() {
                return Err("Couldn't follow window events".into());
            }
            hooks.0.push(hook);
        }
        Ok(hooks)
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        for &hook in &self.0 {
            unsafe {
                let _ = UnhookWinEvent(hook);
            }
        }
    }
}

/// What to tell the shell after a change.
#[derive(Debug, PartialEq)]
struct Notice {
    /// The shown workspace of each monitor, such as `65537:4,65539:1`.
    shown: String,
    /// Whether the shell should also read the windows again.
    is_settled: bool,
}

impl Notice {
    /// Adds the notices that arrived since, so the shell gets one message.
    fn merge(self, later: impl Iterator<Item = Self>) -> Self {
        later.fold(self, |merged, next| Self {
            is_settled: merged.is_settled || next.is_settled,
            ..next
        })
    }
}

/// Notify on a separate thread because the shell can take seconds to reply. The first change goes out
/// at once, and later ones wait for each other.
fn notifier() -> Sender<Notice> {
    let (sender, changes) = channel::<Notice>();
    thread::spawn(move || {
        while let Ok(first) = changes.recv() {
            let notice = first.merge(changes.try_iter());
            let function = if notice.is_settled {
                "workspacesChanged"
            } else {
                "workspacesShown"
            };
            let _ =
                crate::waku::send(&["call".into(), "aeos".into(), function.into(), notice.shown]);
            thread::sleep(NOTIFY_WAIT);
        }
    });
    sender
}

/// Right after Explorer restarts, it refuses every window. One refused window is its own problem.
fn refuses_all(refused: usize, tried: usize) -> bool {
    refused > 1 && refused == tried
}

pub(super) fn run(sender: Sender<Command>, commands: Receiver<Command>, started: Sender<()>) {
    let mut startup = Some(LIFECYCLE.lock().unwrap_or_else(|e| e.into_inner()));
    let _ = started.send(());
    if let Some(reason) = crate::keys::disabled() {
        set_off(reason);
        if let Err(error) = hidden::recover().and_then(hidden::check_released) {
            set_off(&format!("{reason} Window recovery failed: {error}"));
        }
        return;
    }
    platform::per_monitor_aware();
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    THREAD.set(unsafe { GetCurrentThreadId() });
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        let window = MessageWindow::new()?;
        let _hooks = Hooks::new()?;
        let mut manager = Manager::start(window)?;
        *MANAGER.lock().unwrap_or_else(|e| e.into_inner()) = Some((THREAD.get(), sender));
        drop(startup.take());
        manager.run(&commands);
        Ok(())
    }));
    let _lifecycle = startup.unwrap_or_else(|| LIFECYCLE.lock().unwrap_or_else(|e| e.into_inner()));
    *MANAGER.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let failure = match outcome {
        Ok(Ok(())) => None,
        Ok(Err(e)) => Some(format!("Workspaces couldn't start: {e}")),
        Err(_) => Some("Workspaces stopped after an error.".into()),
    };
    if let Some(reason) = failure {
        log::basic(&reason);
        set_off(&reason);
        if let Err(error) = hidden::recover() {
            log::basic(format!("Window recovery failed: {error}"));
        }
    }
    if com {
        unsafe { CoUninitialize() };
    }
}

/// Every window stays shown while workspaces are paused.
struct Pause {
    reason: String,
    /// Workspaces to go back to after a failure. A requested recovery lasts until the agent
    /// restarts.
    before: Option<Workspaces>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusChange {
    WorkspaceSwitch,
    WindowMove,
}

/// Makes sure a window doesn't keep focus once it's hidden.
#[derive(Clone, Copy)]
struct FocusCheck {
    change: FocusChange,
    before: WindowId,
    /// Where the focus belongs now.
    monitor: usize,
    left: u8,
}

struct Manager {
    window: MessageWindow,
    state: Workspaces,
    /// None when saving would replace a file that couldn't be read or moved.
    path: Option<PathBuf>,
    load_error: Option<String>,
    save_error: Option<String>,
    tiling: Tiling,
    tiling_error: Option<String>,
    hidden: hidden::Hidden,
    cloaker: Option<cloak::Cloaker>,
    /// Monitor handles, in `state.monitors` order.
    handles: Vec<HMONITOR>,
    /// waku tool windows can appear before or after the agent starts.
    panels: BTreeSet<WindowId>,
    paused: Option<Pause>,
    resume_wait: u32,
    /// Failed tries to hide a visible window.
    refusals: BTreeMap<WindowId, u8>,
    quiet_until: Instant,
    /// Windows without a title yet, with their check count.
    pending: BTreeMap<WindowId, u8>,
    maximized: BTreeSet<WindowId>,
    pins: Pins,
    /// A borderless game can stay visible while another monitor has focus.
    fullscreen_apps: BTreeMap<usize, WindowId>,
    /// Windows placed despite covering their monitor, after leaving fullscreen.
    force: BTreeSet<WindowId>,
    moving: Option<(WindowId, Rect)>,
    /// Windows moving to another display, with the repeats left.
    following: BTreeMap<WindowId, u8>,
    /// A shortcut started an app, so its new window takes the focus.
    launch: Option<Launch>,
    focus_check: Option<FocusCheck>,
    notify: Sender<Notice>,
    /// The shown workspaces the shell last heard about.
    told: String,
}

struct Launch {
    until: Instant,
    /// The only program whose window takes the focus. Without one, the next new window does.
    program: Option<String>,
}

impl Launch {
    fn opened(&self, window: HWND) -> bool {
        Instant::now() < self.until
            && (self.program.is_none() || self.program == platform::program(window))
    }
}

impl Manager {
    fn load(
        window: MessageWindow,
        path: PathBuf,
        hidden: hidden::Hidden,
        pins: Pins,
        notify: Sender<Notice>,
    ) -> Self {
        let (state, load_error, path) = match journal::read(&path) {
            Ok(state) => (state, None, Some(path)),
            Err(error) => {
                let moved = fs::rename(&path, path.with_extension("bad.json")).is_ok();
                (
                    Workspaces::default(),
                    Some(format!("Couldn't read saved workspaces: {error}")),
                    moved.then_some(path),
                )
            }
        };
        Self {
            window,
            state,
            path,
            load_error,
            save_error: None,
            tiling: Tiling::default(),
            tiling_error: None,
            hidden,
            cloaker: None,
            handles: vec![],
            panels: BTreeSet::new(),
            paused: None,
            resume_wait: RESUME_MS,
            refusals: BTreeMap::new(),
            quiet_until: Instant::now(),
            pending: BTreeMap::new(),
            maximized: BTreeSet::new(),
            pins,
            fullscreen_apps: BTreeMap::new(),
            force: BTreeSet::new(),
            moving: None,
            following: BTreeMap::new(),
            launch: None,
            focus_check: None,
            notify,
            told: String::new(),
        }
    }

    fn start(window: MessageWindow) -> Result<Self> {
        let mut manager = Self::load(
            window,
            journal::user_path("workspaces", "json")?,
            hidden::Hidden::load()?,
            Pins::load()?,
            notifier(),
        );
        manager.use_tiling(settings::tiling());
        // A pin that a hung app keeps stays in the journal, and the next window event retries it.
        if let Err(error) = manager.pins.restore() {
            log::basic(error);
        }
        let (previously_hidden, recovered) = manager.hidden.restore_at_start(&mut manager.cloaker);
        let (_, moved) = manager.read_displays();
        manager.log_displays();
        manager.state.retain(|id, saved| {
            let window = platform::hwnd(id);
            if let Some(hidden) = previously_hidden.get(&id) {
                hidden.identity == saved.identity
                    && hidden::Saved::read(id).ok().flatten().as_ref() == Some(hidden)
                    && platform::is_visible(window)
            } else {
                (saved.class.is_empty() || platform::class(window) == saved.class)
                    && platform::identity(window) == Some(saved.identity)
                    && platform::is_visible(window)
                    && !platform::is_cloaked(window)
            }
        });
        // Windows can reuse a saved handle. Only move windows that passed the identity check.
        for id in moved {
            manager.follow_display(id, FOLLOW_TRIES);
        }
        for (id, window) in &mut manager.state.windows {
            if let Some(saved) = previously_hidden.get(id) {
                window.class.clone_from(&saved.class);
            } else if window.class.is_empty() {
                window.class = platform::class(platform::hwnd(*id));
            }
        }
        manager.state.resume(identity::logon_time().ok());
        manager.refresh_all();
        manager.forget_fullscreen();
        let shown: Vec<usize> = manager.state.monitors.iter().map(|m| m.active).collect();
        for window in platform::top_level_windows() {
            // An already-open assigned app must not redirect the next unassigned window.
            if let Some(monitor) = manager.track(window) {
                manager.state.monitors[monitor].active = shown[monitor];
            }
        }
        let foreground = platform::id(platform::foreground());
        if manager.state.is_shown(foreground) {
            manager.state.focused(foreground);
        }
        match recovered {
            Ok(()) => manager.apply(),
            Err(error) => manager.suspend(&error.to_string()),
        }
        log::basic(format!(
            "Workspaces started with {} windows",
            manager.state.windows.len()
        ));
        manager.window.start_timer(SETTLE_TIMER, SETTLE_MS);
        Ok(manager)
    }

    /// Fullscreen doesn't survive a restart, since the window may have moved.
    fn forget_fullscreen(&mut self) {
        let fullscreen: Vec<_> = self
            .state
            .windows
            .iter()
            .filter_map(|(&id, w)| w.fullscreen.then_some(id))
            .collect();
        for id in fullscreen {
            self.exit_fullscreen(id);
        }
    }

    fn exit_fullscreen(&mut self, id: WindowId) {
        if let Some((false, restore)) =
            self.state
                .toggle_fullscreen(id, Rect::default(), &self.tiling)
        {
            if let Some(rect) = restore {
                if rect.width() > 0 && rect.height() > 0 {
                    platform::place(platform::hwnd(id), rect);
                }
            } else {
                self.force.insert(id);
            }
        }
    }

    fn run(&mut self, commands: &Receiver<Command>) {
        let mut message = MSG::default();
        while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
            if message.message == WM_TIMER && message.hwnd == self.window.0 {
                self.timer(message.wParam.0);
            } else {
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            let inputs = INBOX.with(|inbox| std::mem::take(&mut *inbox.borrow_mut()));
            for input in inputs {
                self.input(input);
            }
            for command in commands.try_iter() {
                if let Command::Stop(reply) = command {
                    let _ = reply.send(self.stop().map_err(|error| error.to_string()));
                    return;
                }
                self.command(command);
            }
        }
        if let Err(error) = self.stop() {
            set_off(&format!("Window recovery failed: {error}"));
        }
    }

    fn stop(&mut self) -> Result<()> {
        let fullscreen = self.state.windows.values().any(|window| window.fullscreen);
        self.forget_fullscreen();
        self.save();
        let recovered = self.release_windows().and_then(hidden::check_released);
        if fullscreen {
            self.pause("Window management stopped.".into(), None);
            self.apply();
        }
        recovered
    }

    /// Call before `apply` gathers the windows. Only recovery puts them behind the visible ones.
    fn recover_windows(&mut self) -> Result<()> {
        let pins = self.pins.restore();
        self.hidden.show_all(&mut self.cloaker).and(pins)
    }

    /// Like `recover_windows`, for when the agent stops managing windows.
    fn release_windows(&mut self) -> Result<usize> {
        let pins = self.pins.restore();
        let cloaked = self.hidden.release_all(&mut self.cloaker)?;
        pins.map(|()| cloaked)
    }

    fn timer(&mut self, id: usize) {
        match id {
            SETTLE_TIMER => {
                self.window.stop_timer(id);
                for (id, tries) in std::mem::take(&mut self.following) {
                    self.follow_display(id, tries);
                }
                self.apply();
            }
            DISPLAY_TIMER | PANEL_TIMER => {
                self.window.stop_timer(id);
                let (changed, moved) = self.read_displays();
                if id == PANEL_TIMER && !changed {
                    return;
                }
                if changed {
                    self.log_displays();
                }
                for id in moved {
                    self.follow_display(id, FOLLOW_TRIES);
                }
                self.apply();
                self.window.start_timer(SETTLE_TIMER, SETTLE_MS);
            }
            RETRY_TIMER => self.retry(),
            SAVE_TIMER => {
                self.window.stop_timer(id);
                self.save();
            }
            RESUME_TIMER => self.resume(),
            FOCUS_TIMER => self.check_focus(platform::foreground()),
            RELEASE_TIMER => {
                self.window.stop_timer(id);
                let _ = self.pins.confirm_releases();
            }
            _ => {}
        }
    }

    fn save(&mut self) {
        // Recovery gathers every window, which must not replace the real assignments.
        if self.paused.is_some() {
            return;
        }
        let Some(path) = &self.path else {
            return;
        };
        let error = journal::write(path, &self.state)
            .err()
            .map(|e| format!("Couldn't save workspaces: {e}"));
        if let Some(error) = error.as_ref().filter(|_| error != self.save_error) {
            log::basic(error);
        }
        self.save_error = error;
    }

    fn tell(&mut self, is_settled: bool) {
        let shown: Vec<_> = self
            .handles
            .iter()
            .zip(&self.state.monitors)
            .map(|(&handle, monitor)| {
                format!(
                    "{}:{}",
                    platform::monitor_number(handle),
                    monitor.active + 1
                )
            })
            .collect();
        let shown = shown.join(",");
        // Showing and moving windows can take a while, so the bar hears about a switch first.
        if is_settled || shown != self.told {
            self.told.clone_from(&shown);
            let _ = self.notify.send(Notice { shown, is_settled });
        }
    }

    fn changed(&mut self) {
        self.tell(true);
        self.window.start_timer(SAVE_TIMER, SAVE_MS);
    }

    fn quiet(&mut self) {
        self.quiet_until = Instant::now() + QUIET;
    }

    /// Reports display or work area changes and the windows that switched displays.
    /// Opening a waku popup shouldn't retile apps.
    fn read_displays(&mut self) -> (bool, Vec<WindowId>) {
        let list = platform::displays();
        if list.is_empty() {
            return (false, vec![]);
        }
        self.handles = list.iter().map(|&(handle, _)| handle).collect();
        let mut displays: Vec<Display> = list.into_iter().map(|(_, display)| display).collect();
        let panels: Vec<Rect> = self
            .panels
            .iter()
            .filter_map(|&id| platform::panel_rect(platform::hwnd(id)))
            .collect();
        if desktop::is_replaced() {
            reserve_bars(&mut displays, &panels);
        }
        for display in &mut displays {
            for &panel in &panels {
                display.include_top_bar(panel);
            }
        }
        let changed = displays.iter().map(|d| (&d.device, d.work)).ne(self
            .state
            .monitors
            .iter()
            .map(|m| (&m.device, m.work)));
        (changed, self.state.set_displays(&displays))
    }

    fn log_displays(&self) {
        let displays = self.state.monitors.iter().map(|monitor| {
            let (bounds, work) = (monitor.bounds, monitor.work);
            format!(
                "{}x{} at {},{}, work area {}x{} at {},{}, {} DPI",
                bounds.width(),
                bounds.height(),
                bounds.left,
                bounds.top,
                work.width(),
                work.height(),
                work.left,
                work.top,
                monitor.dpi
            )
        });
        log::basic(format!(
            "Displays: {}",
            displays.collect::<Vec<_>>().join("; ")
        ));
    }

    /// Windows can put a floating window on a different display. The layout places the others. A move can have no
    /// effect while the displays change, so this repeats it.
    fn follow_display(&mut self, id: WindowId, tries: u8) {
        let window = platform::hwnd(id);
        let Some((target, _)) = self.state.locate(id) else {
            return;
        };
        let current = self.index_of(platform::monitor_of(window));
        if current == target
            || self.state.is_tiled(id, &self.tiling)
            || self.state.windows[&id].fullscreen
            || platform::is_minimized(window)
        {
            return;
        }
        if let Some(frame) = platform::frame(window) {
            let from = self.state.monitors[current].work;
            let to = self.state.monitors[target].work;
            platform::place(window, frame.moved_between(from, to));
            if tries > 0 {
                self.following.insert(id, tries - 1);
                self.window.start_timer(SETTLE_TIMER, SETTLE_MS);
            }
        }
    }

    fn index_of(&self, handle: HMONITOR) -> usize {
        self.handles.iter().position(|&h| h == handle).unwrap_or(0)
    }

    fn monitor_by_number(&self, number: i64) -> Option<usize> {
        if self.state.monitors.is_empty() {
            return None;
        }
        if number < 0 {
            return Some(self.current_monitor());
        }
        self.handles
            .iter()
            .position(|&h| platform::monitor_number(h) == number)
    }

    fn is_managed(&self, id: WindowId) -> bool {
        self.state.windows.contains_key(&id)
    }

    /// Focused window's monitor, else the pointer's.
    fn current_monitor(&self) -> usize {
        let foreground = platform::id(platform::foreground());
        match self.state.locate(foreground) {
            Some((monitor, _)) => monitor,
            None => self.index_of(platform::monitor_at(platform::cursor())),
        }
    }

    fn input(&mut self, input: Input) {
        match input {
            Input::Event(event, window) => self.event(event, window),
            Input::Displays => self.window.start_timer(DISPLAY_TIMER, DISPLAY_WAIT_MS),
            Input::ExplorerRestarted => {
                log::basic("Explorer restarted");
                desktop::look_for_replacement();
                self.window.start_timer(DISPLAY_TIMER, DISPLAY_WAIT_MS);
                // Cloaks belong to the shell, so a new Explorer shows hidden windows again.
                self.cloaker = None;
                if self.paused.is_some() {
                    self.resume_wait = RESUME_MS;
                    self.window.start_timer(RESUME_TIMER, RESUME_MS);
                    return;
                }
                for id in self.hidden.ids() {
                    match self.hidden.recloak(id, &mut self.cloaker) {
                        Ok(true) => {}
                        Ok(false) => {
                            self.untrack(id);
                        }
                        Err(_) if !platform::is_visible(platform::hwnd(id)) => {
                            self.untrack(id);
                        }
                        Err(error) => {
                            self.suspend(&error.to_string());
                            return;
                        }
                    }
                }
            }
            Input::EndSession => {
                log::basic("Windows is signing out or shutting down");
                // Reveal hidden windows so users can answer save prompts during sign-out.
                self.save();
                if let Err(error) = self.recover_windows() {
                    self.suspend(&error.to_string());
                }
            }
        }
    }

    fn event(&mut self, event: u32, window: HWND) {
        let id = platform::id(window);
        let managed = self.is_managed(id);
        if !managed
            && matches!(
                event,
                EVENT_OBJECT_DESTROY
                    | EVENT_OBJECT_HIDE
                    | EVENT_OBJECT_CLOAKED
                    | EVENT_SYSTEM_MINIMIZESTART
            )
            && self.fullscreen_apps.values().any(|&app| app == id)
        {
            self.fullscreen_apps.retain(|_, app| *app != id);
            self.sync_pins();
        }
        match event {
            EVENT_OBJECT_DESTROY | EVENT_OBJECT_HIDE | EVENT_OBJECT_CLOAKED
                if self.panels.remove(&id) =>
            {
                self.window.start_timer(PANEL_TIMER, DISPLAY_WAIT_MS);
            }
            EVENT_OBJECT_LOCATIONCHANGE if self.panels.contains(&id) => {
                self.window.start_timer(PANEL_TIMER, DISPLAY_WAIT_MS);
            }
            EVENT_OBJECT_DESTROY => {
                self.pending.remove(&id);
                if managed {
                    self.forget(id);
                } else if self.hidden.contains(id) {
                    let _ = self.hidden.show(id, &mut self.cloaker);
                }
            }
            EVENT_OBJECT_HIDE if managed && !platform::is_visible(window) => self.forget(id),
            EVENT_OBJECT_SHOW | EVENT_OBJECT_UNCLOAKED | EVENT_SYSTEM_MINIMIZEEND if !managed => {
                self.add(window);
            }
            EVENT_OBJECT_NAMECHANGE if self.pending.contains_key(&id) => {
                self.add(window);
            }
            EVENT_SYSTEM_FOREGROUND => {
                self.foreground(window);
                self.sync_pins();
            }
            EVENT_SYSTEM_MINIMIZESTART
            | EVENT_SYSTEM_MINIMIZEEND
            | EVENT_OBJECT_CLOAKED
            | EVENT_OBJECT_UNCLOAKED
                if managed =>
            {
                self.refresh(id);
            }
            EVENT_OBJECT_LOCATIONCHANGE => {
                let maximized = managed && platform::is_maximized(window);
                if managed && maximized != self.maximized.contains(&id) {
                    if maximized {
                        self.maximized.insert(id);
                    } else {
                        self.maximized.remove(&id);
                    }
                    self.apply();
                } else if self.fullscreen_apps.values().any(|&app| app == id)
                    || (window == platform::foreground()
                        && self.fullscreen_monitor(window).is_some())
                {
                    // F11 can enter or leave fullscreen without changing focus or maximizing.
                    self.sync_pins();
                }
            }
            EVENT_SYSTEM_MOVESIZESTART if managed => {
                self.following.remove(&id);
                self.moving = platform::frame(window).map(|frame| (id, frame));
            }
            EVENT_SYSTEM_MOVESIZEEND if managed => self.moved(id),
            _ => {}
        }
    }

    /// Apply rules immediately to new windows, but place startup windows together.
    fn add(&mut self, window: HWND) {
        let id = platform::id(window);
        // Its app hid this window while it was cloaked and is showing it again.
        if !self.is_managed(id)
            && self.hidden.contains(id)
            && self.hidden.show(id, &mut self.cloaker).is_err()
        {
            self.retry_later(id);
            return;
        }
        if self.track(window).is_none() {
            return;
        }
        let launched = self
            .launch
            .take_if(|launch| launch.opened(window))
            .is_some();
        if launched || platform::foreground() == window {
            self.state.focused(id);
        }
        self.apply();
        if launched {
            self.focus(Focus::Window(id));
        }
        self.window.start_timer(SETTLE_TIMER, SETTLE_MS);
    }

    /// Returns a newly managed window's monitor.
    fn track(&mut self, window: HWND) -> Option<usize> {
        let id = platform::id(window);
        if self.is_managed(id) {
            return None;
        }
        let facts = platform::facts(window)?;
        if facts.tool && facts.visible && facts.process.eq_ignore_ascii_case("waku.exe") {
            if self.panels.insert(id) {
                self.window.start_timer(PANEL_TIMER, DISPLAY_WAIT_MS);
            }
            return None;
        }
        let verdict = self.tiling.classify(&tiling::Facts {
            process: &facts.process,
            class: &facts.class,
            title: &facts.title,
            visible: facts.visible,
            cloaked: facts.cloaked,
            minimized: facts.minimized,
            owned: facts.owned,
            tool: facts.tool,
            caption: facts.caption,
            resizable: facts.resizable,
        });
        let (floating, workspace) = match verdict {
            Verdict::Manage {
                floating,
                workspace,
            } => (floating, workspace),
            Verdict::Retry if !facts.minimized => {
                self.retry_later(id);
                return None;
            }
            Verdict::Retry | Verdict::Ignore => {
                self.pending.remove(&id);
                return None;
            }
        };
        self.pending.remove(&id);
        let monitor = self.index_of(platform::monitor_of(window));
        self.state.monitors.get(monitor)?;
        let workspace = workspace.filter(|_| self.paused.is_none());
        self.state
            .add(id, facts.identity, monitor, workspace, floating);
        log::detailed(|| {
            let place = self.state.locate(id).unwrap_or_default();
            format!(
                "Window {id} opened: {}, class {}, monitor {}, workspace {}, floating {floating}",
                facts.process,
                facts.class,
                place.0 + 1,
                place.1 + 1
            )
        });
        if let Some(record) = self.state.windows.get_mut(&id) {
            record.class = facts.class;
        }
        if facts.maximized && self.state.is_tiled(id, &self.tiling) {
            platform::restore(window);
        }
        Some(monitor)
    }

    fn retry_later(&mut self, id: WindowId) {
        self.pending.entry(id).or_insert(0);
        self.window.start_timer(RETRY_TIMER, RETRY_MS);
    }

    fn retry(&mut self) {
        let ids: Vec<WindowId> = self.pending.keys().copied().collect();
        for id in ids {
            let tries = self.pending.entry(id).or_insert(0);
            *tries += 1;
            if *tries > RETRIES {
                self.pending.remove(&id);
                continue;
            }
            self.add(platform::hwnd(id));
        }
        if self.pending.is_empty() {
            self.window.stop_timer(RETRY_TIMER);
        }
    }

    /// Uncloak before forgetting a window so the app can show it again.
    fn forget(&mut self, id: WindowId) {
        let was_shown = self.state.is_shown(id);
        let monitor = self.state.locate(id).map(|(m, _)| m);
        let next = self.untrack(id);
        if self.hidden.contains(id)
            && let Err(error) = self.hidden.show(id, &mut self.cloaker)
        {
            self.suspend(&error.to_string());
            return;
        }
        if was_shown {
            self.quiet();
        }
        self.apply();
        if let Some(monitor) = monitor {
            self.refocus(next.unwrap_or(Focus::Desktop(monitor)));
        }
    }

    fn untrack(&mut self, id: WindowId) -> Option<Focus> {
        log::detailed(|| format!("Window {id} closed or hidden by its app"));
        self.maximized.remove(&id);
        self.force.remove(&id);
        self.state.remove(id)
    }

    /// Minimized windows and those cloaked by another desktop keep their workspace but lose their slot.
    fn is_away(&self, id: WindowId) -> bool {
        let window = platform::hwnd(id);
        platform::is_minimized(window)
            || (platform::is_cloaked(window) && !self.hidden.contains(id))
    }

    /// No event says which windows were minimized or restored while the agent was stopped.
    fn refresh_all(&mut self) {
        let ids: Vec<_> = self.state.windows.keys().copied().collect();
        for id in ids {
            self.state.set_minimized(id, self.is_away(id));
        }
    }

    fn refresh(&mut self, id: WindowId) {
        let away = self.is_away(id);
        let Some(record) = self.state.windows.get(&id) else {
            return;
        };
        if record.minimized == away {
            return;
        }
        self.state.set_minimized(id, away);
        if !away {
            self.follow_display(id, FOLLOW_TRIES);
        }
        if away && self.state.is_shown(id) {
            self.quiet();
        }
        self.apply();
        if away && let Some((monitor, _)) = self.state.locate(id) {
            self.refocus(self.state.focus_on(monitor));
        }
    }

    /// Whether Windows left the focus on a hidden or missing window.
    fn is_focus_lost(&self, foreground: HWND) -> bool {
        let id = platform::id(foreground);
        foreground.is_invalid()
            || !platform::is_visible(foreground)
            || platform::is_cloaked(foreground)
            || platform::is_minimized(foreground)
            || (self.is_managed(id) && !self.state.is_shown(id))
    }

    fn refocus(&self, target: Focus) {
        if self.is_focus_lost(platform::foreground()) {
            self.focus_shown(target);
        }
    }

    fn watch_focus(&mut self, change: FocusChange, before: WindowId, monitor: usize) {
        self.focus_check = Some(FocusCheck {
            change,
            before,
            monitor,
            left: FOCUS_CHECKS,
        });
        self.window.start_timer(FOCUS_TIMER, FOCUS_MS);
    }

    fn focus_shown(&self, target: Focus) {
        if self
            .focus_check
            .is_some_and(|check| check.change == FocusChange::WorkspaceSwitch)
        {
            // waku's fallback also attaches to the foreground thread.
            platform::request_workspace_focus(Self::focus_handle(target));
        } else {
            self.focus(target);
        }
    }

    fn check_focus(&mut self, foreground: HWND) {
        let check = self.focus_check.take().filter(|check| {
            check.left > 0 && self.paused.is_none() && check.monitor < self.state.monitors.len()
        });
        let Some(check) = check else {
            self.window.stop_timer(FOCUS_TIMER);
            return;
        };
        self.focus_check = Some(FocusCheck {
            left: check.left - 1,
            ..check
        });
        let lost = self.is_focus_lost(foreground);
        if check.change == FocusChange::WorkspaceSwitch && (check.left == FOCUS_CHECKS || lost) {
            log::detailed(|| {
                format!(
                    "Workspace focus check: foreground {}, lost {lost}, {} checks left",
                    platform::id(foreground),
                    check.left - 1
                )
            });
        }
        if lost {
            self.focus_shown(self.state.focus_on(check.monitor));
        }
    }

    fn foreground(&mut self, window: HWND) {
        let id = platform::id(window);
        if !self.is_managed(id) {
            self.add(window);
            return;
        }
        if platform::foreground() == window {
            self.came_to_front(id);
        }
    }

    fn came_to_front(&mut self, id: WindowId) {
        let shown = self.state.is_shown(id);
        let is_leftover = self.focus_check.is_some_and(|check| check.before == id);
        if !shown && (is_leftover || Instant::now() < self.quiet_until) {
            return;
        }
        // The launched app may have reused this window, so the next new one isn't its.
        self.launch = None;
        if self.state.focused(id) {
            self.apply();
        }
        self.window.start_timer(SAVE_TIMER, SAVE_MS);
    }

    fn fullscreen_monitor(&self, window: HWND) -> Option<usize> {
        let frame = platform::frame(window)?;
        let monitor = self.state.monitors.iter().position(|m| m.bounds == frame)?;
        if !platform::is_visible(window)
            || platform::is_minimized(window)
            || platform::is_cloaked(window)
            || platform::is_shell_window(window)
        {
            return None;
        }
        Some(monitor)
    }

    fn sync_pins(&mut self) {
        if self.paused.is_some() {
            return;
        }
        let foreground = platform::foreground();
        let active = self.index_of(platform::monitor_of(foreground));
        let before = self.fullscreen_apps.clone();
        for (monitor, id) in std::mem::take(&mut self.fullscreen_apps) {
            if monitor != active && self.fullscreen_monitor(platform::hwnd(id)) == Some(monitor) {
                self.fullscreen_apps.insert(monitor, id);
            }
        }
        let fullscreen = self.fullscreen_monitor(foreground);
        if let Some(monitor) = fullscreen {
            self.fullscreen_apps
                .insert(monitor, platform::id(foreground));
        }
        if before != self.fullscreen_apps {
            self.tell(true);
        }
        let wanted = self
            .state
            .topmost_windows(&self.tiling, &self.fullscreen_apps);
        let confirming = self.pins.has_pending_releases();
        self.pins
            .release_except(&wanted, fullscreen.map(|_| foreground));
        if !confirming && self.pins.has_pending_releases() {
            self.window.start_timer(RELEASE_TIMER, SETTLE_MS);
        }
        for id in wanted {
            let window = platform::hwnd(id);
            if !self.hidden.contains(id)
                && platform::is_visible(window)
                && !platform::is_cloaked(window)
            {
                let _ = self.pins.pin(id, self.state.windows[&id].identity);
            }
        }
    }

    /// Resizing a tile moves shared edges. Dragging it makes it float outside the Float layout.
    /// A drop on another monitor uses that monitor's active workspace.
    fn moved(&mut self, id: WindowId) {
        let started = self.moving.take().filter(|&(moving, _)| moving == id);
        let window = platform::hwnd(id);
        let Some(frame) = platform::frame(window) else {
            return;
        };
        let resized = started.is_some_and(|(_, from)| {
            from.width() != frame.width() || from.height() != frame.height()
        });
        let tiled = self.state.is_tiled(id, &self.tiling);
        if let Some((_, from)) = started.filter(|_| resized && tiled) {
            self.state.resized(id, from, frame, &self.tiling);
        } else if !resized && started.is_some_and(|(_, from)| from != frame) && tiled {
            self.state.set_floating(id, true);
        }
        self.dropped(id);
        self.apply();
    }

    fn dropped(&mut self, id: WindowId) {
        let Some((from, _)) = self.state.locate(id) else {
            return;
        };
        let to = self.index_of(platform::monitor_of(platform::hwnd(id)));
        if to != from {
            let active = self.state.monitors[to].active;
            self.state.send(id, Some(to), active);
        }
    }

    fn focus_handle(target: Focus) -> HWND {
        match target {
            Focus::Window(id) => platform::hwnd(id),
            Focus::Desktop(_) => platform::desktop(),
        }
    }

    fn focus(&self, target: Focus) {
        if cfg!(test) || platform::activate(Self::focus_handle(target)) {
            return;
        }
        if let Focus::Window(id) = target {
            // The shell can take the focus when Windows refuses the agent.
            thread::spawn(move || crate::waku::focus_window(id));
        }
    }

    fn check_switching(&self) -> std::result::Result<(), String> {
        match &self.paused {
            Some(pause) => Err(pause.reason.clone()),
            None => Ok(()),
        }
    }

    fn switch(&mut self, monitor: usize, workspace: usize) -> std::result::Result<(), String> {
        self.resume();
        self.check_switching()?;
        if self.state.monitors.get(monitor).map(|m| m.active) == Some(workspace) {
            return Ok(());
        }
        let before = platform::id(platform::foreground());
        let focus = self
            .state
            .switch(monitor, workspace)
            .ok_or("No such workspace")?;
        log::detailed(|| format!("Monitor {} shows workspace {}", monitor + 1, workspace + 1));
        let (_, apply_ms) = log::timed(|| self.apply());
        self.check_switching()?;
        self.watch_focus(FocusChange::WorkspaceSwitch, before, monitor);
        let (_, focus_ms) = log::timed(|| self.focus_shown(focus));
        log::detailed(|| {
            format!(
                "Monitor {} workspace {}: apply {apply_ms} ms, focus {focus_ms} ms",
                monitor + 1,
                workspace + 1
            )
        });
        Ok(())
    }

    fn send(
        &mut self,
        id: WindowId,
        monitor: Option<usize>,
        workspace: usize,
    ) -> std::result::Result<(), String> {
        self.resume();
        self.check_switching()?;
        if workspace >= COUNT {
            return Err("No such workspace".into());
        }
        let (source, _) = self.state.locate(id).ok_or("Unknown window")?;
        let target = monitor.unwrap_or(source);
        let frame = if target != source {
            Some(platform::frame(platform::hwnd(id)).ok_or("Cannot read window bounds")?)
        } else {
            None
        };
        let next = self.state.send(id, monitor, workspace);
        log::detailed(|| {
            format!(
                "Window {id} moved to monitor {}, workspace {}",
                target + 1,
                workspace + 1
            )
        });
        if let Some(frame) = frame
            && !self.state.is_tiled(id, &self.tiling)
            && !self.state.windows[&id].fullscreen
        {
            let from = self.state.monitors[source].work;
            let to = self.state.monitors[target].work;
            platform::place(platform::hwnd(id), frame.moved_between(from, to));
        }
        self.apply();
        self.check_switching()?;
        if let Some(next) = next {
            self.watch_focus(FocusChange::WindowMove, id, source);
            self.focus_shown(next);
        }
        Ok(())
    }

    fn apply(&mut self) {
        // A disconnected display can move windows onto an inactive workspace.
        if self.paused.is_some() {
            self.state.gather();
        }
        self.tell(false);
        let (hidden, hide_ms) = log::timed(|| self.hide_others());
        if hide_ms > 0 {
            log::detailed(|| format!("Hiding windows took {hide_ms} ms"));
        }
        if let Err(e) = hidden {
            self.suspend(&e.to_string());
            return;
        }
        for placement in self
            .state
            .plan(&self.tiling)
            .iter()
            .filter(|placement| placement.shown)
        {
            if self.hidden.contains(placement.window) {
                active_tracking::pause();
                match self
                    .hidden
                    .show_unsaved(placement.window, &mut self.cloaker)
                {
                    Ok(hidden::Outcome::Shown) => {}
                    Ok(hidden::Outcome::Closed | hidden::Outcome::HiddenByApp) => {
                        self.untrack(placement.window);
                        continue;
                    }
                    Err(_) if self.paused.is_some() => continue,
                    Err(error) => {
                        self.suspend(&error.to_string());
                        return;
                    }
                }
            }
            self.place(placement);
        }
        if let Err(error) = self.hidden.save_shown()
            && self.paused.is_none()
        {
            self.suspend(&error.to_string());
            return;
        }
        self.sync_pins();
        self.changed();
    }

    /// Windows on workspaces that aren't shown.
    fn others(state: &Workspaces, tiling: &Tiling) -> Vec<WindowId> {
        let plan = state.plan(tiling);
        plan.iter().filter(|p| !p.shown).map(|p| p.window).collect()
    }

    /// Records every window in one write before hiding the first.
    fn hide_others(&mut self) -> Result<()> {
        let mut hiding = BTreeMap::new();
        for id in Self::others(&self.state, &self.tiling) {
            if self.hidden.contains(id) {
                continue;
            }
            if let Some(record) = self.state.windows.get(&id)
                && let Some(saved) = hidden::Saved::read(id)?
                && saved.identity == record.identity
            {
                hiding.insert(id, saved);
            }
        }
        if hiding.is_empty() {
            return Ok(());
        }
        let ids: Vec<_> = hiding.keys().copied().collect();
        self.hidden.add(hiding)?;
        self.quiet();
        active_tracking::pause();
        let mut refused = vec![];
        for &id in &ids {
            let window = platform::hwnd(id);
            match cloak::set(&mut self.cloaker, window, true) {
                Ok(()) => {}
                Err(_) if !platform::is_visible(window) => {
                    // Windows drops its record of a window as soon as the app closes or hides it.
                    self.hidden.show(id, &mut self.cloaker)?;
                    self.untrack(id);
                }
                Err(cloak::Failure::Window(_)) => refused.push(id),
                Err(error) => return Err(error.into()),
            }
        }
        self.refusals.retain(|id, _| refused.contains(id));
        if refused.is_empty() {
            return Ok(());
        }
        let mut stuck = vec![];
        for id in refused {
            self.hidden.remove(id)?;
            let tries = self.refusals.entry(id).or_insert(0);
            *tries += 1;
            if *tries >= REFUSALS {
                stuck.push(id);
            }
        }
        // Windows takes a moment to record a new window, so try again.
        self.window.start_timer(SETTLE_TIMER, SETTLE_MS);
        if refuses_all(stuck.len(), ids.len()) {
            self.refusals.clear();
            return Err("Windows refused to hide any window".into());
        }
        for id in stuck {
            // It stays visible, so it belongs on the shown workspace.
            log::basic(format!(
                "Windows won't hide window {id}, so it stays on the shown workspace"
            ));
            self.refusals.remove(&id);
            if let Some((monitor, _)) = self.state.locate(id) {
                let shown = self.state.monitors[monitor].active;
                self.state.send(id, None, shown);
            }
        }
        Ok(())
    }

    fn pause(&mut self, reason: String, before: Option<Workspaces>) {
        self.paused = Some(Pause { reason, before });
    }

    /// After a failure, shows every window until Windows can hide them again.
    fn suspend(&mut self, reason: &str) {
        self.save();
        let before = match self.paused.take() {
            Some(pause) => pause.before,
            None => Some(self.state.clone()),
        };
        log::basic(format!("Workspaces paused, retrying: {reason}"));
        self.pause(format!("Workspaces paused, retrying: {reason}"), before);
        // The timer retries any window this can't show yet.
        let _ = self.recover_windows();
        self.apply();
        self.schedule_resume();
    }

    fn schedule_resume(&mut self) {
        self.window.start_timer(RESUME_TIMER, self.resume_wait);
        self.resume_wait = (self.resume_wait * 2).min(RESUME_LONGEST_MS);
    }

    /// Goes back to the workspaces from before a failure if Windows can hide windows again.
    fn resume(&mut self) {
        self.window.stop_timer(RESUME_TIMER);
        let Some(mut before) = self.paused.as_ref().and_then(|pause| pause.before.clone()) else {
            return;
        };
        before.catch_up(&self.state);
        if self.hidden.show_all(&mut self.cloaker).is_err()
            || !self.can_hide(&Self::others(&before, &self.tiling))
        {
            self.schedule_resume();
            return;
        }
        self.paused = None;
        self.state = before;
        self.apply();
        if self.paused.is_none() {
            log::basic("Workspaces resumed");
            self.resume_wait = RESUME_MS;
        }
        if self.paused.is_none() && !self.state.monitors.is_empty() {
            self.refocus(self.state.focus_on(self.current_monitor()));
        }
    }

    /// Showing a visible window changes nothing, and fails when hiding it would fail too.
    fn can_hide(&mut self, ids: &[WindowId]) -> bool {
        let mut refused = 0;
        for &id in ids {
            let window = platform::hwnd(id);
            match cloak::set(&mut self.cloaker, window, false) {
                Err(cloak::Failure::Shell(_)) => return false,
                Err(cloak::Failure::Window(_)) if platform::is_visible(window) => refused += 1,
                _ => {}
            }
        }
        !refuses_all(refused, ids.len())
    }

    fn place(&mut self, placement: &Placement) {
        let id = placement.window;
        let window = platform::hwnd(id);
        let Some(rect) = placement.rect else {
            return;
        };
        if platform::is_minimized(window) || platform::is_maximized(window) {
            return;
        }
        let frame = platform::frame(window);
        if frame == Some(rect) {
            self.force.remove(&id);
            return;
        }
        // A tile an app made fullscreen itself, such as a video or game, stays that way.
        let bounds = self
            .state
            .locate(id)
            .map(|(m, _)| self.state.monitors[m].bounds);
        if !self.force.remove(&id) && !placement.fullscreen && frame == bounds {
            return;
        }
        active_tracking::pause();
        platform::place(window, rect);
    }

    /// Keeps the current tiling when the settings file can't be read, as the shell does.
    fn use_tiling(&mut self, read: std::result::Result<(Tiling, Option<String>), String>) {
        match read {
            Ok((tiling, error)) => (self.tiling, self.tiling_error) = (tiling, error),
            Err(error) => {
                self.tiling_error = Some(format!("Tiling changes weren't loaded: {error}"));
            }
        }
        if let Some(error) = &self.tiling_error {
            log::basic("Some tiling settings can't be used");
            // The error can hold the user's window rules.
            log::detailed(|| error.clone());
        }
    }

    fn command(&mut self, command: Command) {
        match command {
            Command::Ask(pending, reply) => {
                if let Some(ask) = take(&pending) {
                    let _ = reply.send(self.ask(ask));
                }
            }
            Command::Key(action) => self.key(action),
            Command::Float(id, reply) => {
                self.following.remove(&id);
                if self.state.set_floating(id, true) {
                    self.apply();
                }
                let _ = reply.send(());
            }
            Command::ExplorerReturned => self.input(Input::ExplorerRestarted),
            Command::Dropped(id) => {
                self.dropped(id);
                self.apply();
            }
            Command::Reload => {
                self.use_tiling(settings::tiling());
                self.apply();
            }
            Command::Launching(started) => {
                self.launch = started.then(|| Launch {
                    until: Instant::now() + LAUNCH_WAIT,
                    program: None,
                });
            }
            Command::LaunchReusesFocus => {
                if let Some(launch) = &mut self.launch {
                    launch.program = platform::program(platform::foreground());
                }
            }
            Command::Stop(_) => {}
        }
    }

    fn key(&mut self, action: Action) {
        // Windows can report no displays at startup.
        if self.state.monitors.is_empty() {
            return;
        }
        let foreground = platform::foreground();
        let id = platform::id(foreground);
        let managed = self.is_managed(id).then_some(id);
        let monitor = self.current_monitor();
        match action {
            Action::Goto(n) => {
                let _ = self.switch(monitor, usize::from(n) - 1);
            }
            Action::MoveTo(n) => {
                if let Some(id) = managed {
                    let _ = self.send(id, None, usize::from(n) - 1);
                }
            }
            Action::Focus(direction) => {
                let from = managed
                    .and_then(|_| platform::frame(foreground))
                    .unwrap_or_else(|| {
                        let point = platform::cursor();
                        Rect {
                            left: point.x,
                            top: point.y,
                            right: point.x + 1,
                            bottom: point.y + 1,
                        }
                    });
                match self
                    .state
                    .neighbor(monitor, from, managed, direction, &self.tiling)
                {
                    Some(Neighbor::Window(other)) => self.focus(Focus::Window(other)),
                    Some(Neighbor::Monitor(other)) => self.focus(self.state.focus_on(other)),
                    None => {}
                }
            }
            Action::Move(direction) => {
                if let (Some(id), Some(frame)) = (managed, platform::frame(foreground))
                    && self
                        .state
                        .move_direction(id, frame, direction, &self.tiling)
                {
                    self.apply();
                }
            }
            Action::Float => {
                if let Some(id) = managed {
                    self.state.set_floating(id, !self.state.is_floating(id));
                    self.apply();
                }
            }
            Action::Fullscreen => {
                if platform::is_maximized(foreground)
                    && !managed.is_some_and(|id| self.state.windows[&id].fullscreen)
                {
                    return;
                }
                let Some(id) = managed else {
                    return;
                };
                if self.state.windows[&id].fullscreen {
                    self.exit_fullscreen(id);
                } else if let Some(frame) = platform::frame(foreground) {
                    self.state.toggle_fullscreen(id, frame, &self.tiling);
                }
                self.apply();
            }
            Action::Close => {
                if !platform::is_shell_window(foreground) {
                    platform::close(foreground);
                }
            }
            Action::CycleLayout(order) => {
                self.state.cycle_layout(monitor, order, &self.tiling);
                self.apply();
            }
            Action::Resize(size) => {
                self.state.resize(monitor, managed, size, &self.tiling);
                self.apply();
            }
            Action::FocusCycle(order) => {
                if let Some(next) = self.state.cycle(monitor, managed, order, &self.tiling) {
                    self.focus(Focus::Window(next));
                }
            }
            Action::Swap(order) => {
                if let Some(id) = managed
                    && self.state.swap(id, order, &self.tiling)
                {
                    self.apply();
                }
            }
            _ => {}
        }
    }

    fn ask(&mut self, ask: Ask) -> std::result::Result<Value, String> {
        let monitor = |manager: &Self, number| {
            manager
                .monitor_by_number(number)
                .ok_or_else(|| "No such monitor".to_owned())
        };
        let workspace = |number: u8| {
            (1..=COUNT as u8)
                .contains(&number)
                .then(|| usize::from(number) - 1)
                .ok_or_else(|| "Workspaces are numbered 1 to 9".to_owned())
        };
        match ask {
            Ask::Snapshot => return Ok(self.snapshot()),
            Ask::Workspace { monitor: m, number } => {
                let m = monitor(self, m)?;
                self.switch(m, workspace(number)?)?;
            }
            Ask::Send {
                window,
                number,
                monitor: m,
            } => {
                if !self.is_managed(window) {
                    return Err("Aeos doesn't manage this window".into());
                }
                let m = m.map(|m| monitor(self, m)).transpose()?;
                self.send(window, m, workspace(number)?)?;
            }
            Ask::Show(window) => {
                self.resume();
                let switch = self.state.locate(window).filter(|&(monitor, workspace)| {
                    self.state.monitors[monitor].active != workspace
                });
                if let Some((monitor, _)) = switch {
                    self.check_switching()?;
                    let before = platform::id(platform::foreground());
                    self.state.focused(window);
                    self.apply();
                    self.check_switching()?;
                    self.watch_focus(FocusChange::WorkspaceSwitch, before, monitor);
                }
                let handle = platform::hwnd(window);
                if platform::is_minimized(handle) {
                    platform::restore(handle);
                }
                if switch.is_some() {
                    self.focus_shown(Focus::Window(window));
                } else {
                    self.focus(Focus::Window(window));
                }
            }
            Ask::CycleLayout(m) => {
                let m = monitor(self, m)?;
                self.state.cycle_layout(m, Order::Next, &self.tiling);
                self.apply();
            }
            Ask::Restore => {
                log::basic("Window recovery requested");
                // A forced stop would leave fullscreen windows above other apps.
                self.forget_fullscreen();
                self.save();
                // Uninstall and revert-all stop the agent or expect every window to stay shown.
                self.pause(
                    "Workspace switching is disabled until the agent restarts.".into(),
                    None,
                );
                let recovered = self.release_windows();
                self.apply();
                return recovered
                    .map(hidden::released_reply)
                    .map_err(|e| e.to_string());
            }
        }
        Ok(json!({"ok":true}))
    }

    fn snapshot(&self) -> Value {
        let layout_name = |layout: Layout| serde_json::to_value(layout).unwrap_or(Value::Null);
        let monitors: Vec<Value> = self
            .state
            .monitors
            .iter()
            .zip(&self.handles)
            .enumerate()
            .map(|(index, (monitor, &handle))| {
                let fullscreen = self.fullscreen_apps.get(&index).is_some_and(|&app| {
                    self.fullscreen_monitor(platform::hwnd(app)) == Some(index)
                });
                let workspaces: Vec<Value> = monitor
                    .workspaces
                    .iter()
                    .enumerate()
                    .map(|(index, space)| {
                        let windows: Vec<Value> = Workspaces::tiles_in_order(space, &self.tiling)
                            .into_iter()
                            .map(|id| (id, false))
                            .chain(space.floats.iter().map(|&id| (id, true)))
                            .map(|(id, floating)| {
                                json!({"hwnd":id, "title":platform::title(platform::hwnd(id)),
                                    "floating":floating,
                                    "minimized":self.state.windows.get(&id).is_some_and(|w| w.minimized)})
                            })
                            .collect();
                        json!({"number":index + 1,
                            "layout":layout_name(space.layout.unwrap_or(self.tiling.layout)),
                            "windows":windows})
                    })
                    .collect();
                json!({"handle":platform::monitor_number(handle), "device":monitor.device,
                    "active":monitor.active + 1, "fullscreen":fullscreen,
                    "layout":layout_name(monitor.workspaces[monitor.active].layout.unwrap_or(self.tiling.layout)),
                    "workspaces":workspaces})
            })
            .collect();
        let current = self
            .handles
            .get(self.current_monitor())
            .map(|&handle| platform::monitor_number(handle));
        json!({"ok":true, "active":true, "current":current, "suspended":self.paused.as_ref().map(|pause| &pause.reason),
            "settingsError":self.tiling_error,
            "stateError":self.save_error.as_ref().or(self.load_error.as_ref()),
            "recent":self.state.recent, "monitors":monitors})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aeos_agent_core::keys::{Direction, Size};
    use cloak::fake::Explorer;

    #[test]
    fn windows_keeps_multiple_floats_above_a_raised_tile_without_agent_events() -> Result<()> {
        let path = std::env::temp_dir().join(format!("aeos-order-{}.json", std::process::id()));
        let mut pins = Pins::load_from(path.clone())?;
        let tile = MessageWindow::new()?;
        let floats = [MessageWindow::new()?, MessageWindow::new()?];
        for float in &floats {
            pins.pin(platform::id(float.0), platform::identity(float.0).unwrap())?;
        }
        unsafe {
            SetWindowPos(
                tile.0,
                Some(HWND_TOP),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )?;
        }
        let order = platform::top_level_windows();
        let position = |window| order.iter().position(|&w| w == window).unwrap();
        for float in &floats {
            assert!(position(float.0) < position(tile.0));
        }
        pins.restore()?;
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn restart_releases_only_aeos_pins_and_preserves_existing_topmost_windows() -> Result<()> {
        let path = std::env::temp_dir().join(format!("aeos-pins-{}.json", std::process::id()));
        let float = MessageWindow::new()?;
        let external = MessageWindow::new()?;
        let id = platform::id(float.0);
        let identity = platform::identity(float.0).unwrap();
        let mut pins = Pins::load_from(path.clone())?;
        platform::pin(external.0)?;
        pins.pin(platform::id(external.0), identity)?;
        assert!(!path.exists());
        pins.pin(id, identity)?;
        assert!(platform::is_topmost(float.0));
        platform::unpin(float.0, None)?;
        assert!(!platform::is_topmost(float.0));
        pins.pin(id, identity)?;
        assert!(platform::is_topmost(float.0));
        drop(pins);

        Pins::load_from(path.clone())?.restore()?;
        assert!(!platform::is_topmost(float.0));
        platform::send_to_back(external.0);
        assert!(platform::is_topmost(external.0));
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn a_quick_workspace_round_trip_cancels_a_pending_release() -> Result<()> {
        let path = std::env::temp_dir().join(format!("aeos-repin-{}.json", std::process::id()));
        let float = MessageWindow::new()?;
        let app = MessageWindow::new()?;
        let id = platform::id(float.0);
        let identity = platform::identity(float.0).unwrap();
        let mut pins = Pins::load_from(path.clone())?;
        pins.pin(id, identity)?;
        pins.release_except(&BTreeSet::new(), Some(app.0));
        assert!(!platform::is_topmost(float.0));
        pins.pin(id, identity)?;
        pins.confirm_releases()?;
        assert!(platform::is_topmost(float.0));
        Pins::load_from(path.clone())?.restore()?;
        assert!(!platform::is_topmost(float.0));
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn a_stalled_window_stays_in_the_pin_journal_until_recovery_succeeds() -> Result<()> {
        let path = std::env::temp_dir().join(format!("aeos-stalled-{}.json", std::process::id()));
        let window = MessageWindow::new()?;
        let id = platform::id(window.0);
        let identity = platform::identity(window.0).unwrap();
        Pins::load_from(path.clone())?.pin(id, identity)?;
        // The owning thread doesn't pump messages while the recovery thread is running.
        let journal = path.clone();
        let (failed, pending) = thread::spawn(move || {
            let mut pins = Pins::load_from(journal).unwrap();
            (pins.restore().is_err(), pins.has_pending_releases())
        })
        .join()
        .unwrap();
        assert!(failed);
        // Nothing would confirm a pending release later, so it would block the next try.
        assert!(!pending);
        assert!(platform::is_topmost(window.0));
        Pins::load_from(path.clone())?.restore()?;
        assert!(!platform::is_topmost(window.0));
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn recovery_keeps_windows_visible_after_disconnect_and_explorer_restart() -> Result<()> {
        let (hidden, path) = hidden::test_journal("suspended");
        let state_path = path.with_extension("workspaces");
        let pins_path =
            path.with_file_name(format!("aeos-suspended-pins-{}.json", std::process::id()));
        let mut manager = Manager::load(
            MessageWindow::new()?,
            state_path.clone(),
            hidden,
            Pins::load_from(pins_path.clone())?,
            channel().0,
        );
        let displays = ["primary", "secondary"].map(|name| Display {
            device: name.into(),
            work: Rect::default(),
            bounds: Rect::default(),
            dpi: 96,
        });
        let id = platform::id(manager.window.0);
        let saved = hidden::Saved::read(id)?.unwrap();
        manager.state.set_displays(&displays);
        manager.state.add(id, saved.identity, 1, Some(2), true);
        let mut normal = manager.state.clone();
        normal.set_displays(&displays[..1]);
        assert_eq!(normal.locate(id), Some((0, 2)));
        assert!(!normal.is_shown(id));

        let tiling = manager.tiling.clone();
        manager
            .state
            .toggle_fullscreen(id, Rect::default(), &tiling);
        manager.pins.pin(id, saved.identity)?;
        assert!(platform::is_topmost(manager.window.0));
        manager.ask(Ask::Restore)?;
        assert!(!manager.state.windows[&id].fullscreen);
        assert!(!platform::is_topmost(manager.window.0));
        manager.state.set_displays(&displays[..1]);
        manager.apply();
        assert_eq!(manager.state.locate(id), Some((0, 0)));
        assert!(manager.state.is_shown(id));
        assert!(!manager.hidden.contains(id));
        assert!(manager.switch(0, 2).is_err());

        manager.hidden.add([(0, saved)])?;
        manager.input(Input::ExplorerRestarted);
        assert!(manager.hidden.contains(0));
        manager.ask(Ask::Restore)?;
        assert!(!manager.hidden.contains(0));

        manager
            .state
            .toggle_fullscreen(id, Rect::default(), &tiling);
        assert!(manager.state.windows[&id].fullscreen);
        manager.stop()?;
        assert!(!manager.state.windows[&id].fullscreen);
        drop(manager);
        let restarted = Manager::load(
            MessageWindow::new()?,
            state_path.clone(),
            hidden::test_journal("suspended").0,
            Pins::load_from(pins_path.clone())?,
            channel().0,
        );
        assert!(restarted.check_switching().is_ok());
        fs::remove_file(path)?;
        fs::remove_file(state_path)?;
        fs::remove_file(pins_path)?;
        Ok(())
    }

    #[test]
    fn a_dropped_move_to_a_returning_display_is_repeated_until_the_user_drags() -> Result<()> {
        let mut scene = Scene::new("following")?;
        let window = MessageWindow::new()?;
        let id = scene.assign(&window, 0);
        let area = |left| Rect {
            left,
            top: 0,
            right: left + 1000,
            bottom: 1000,
        };
        let displays = [("primary", 0), ("secondary", 1000)].map(|(name, left)| Display {
            device: name.into(),
            work: area(left),
            bounds: area(left),
            dpi: 96,
        });
        let manager = &mut scene.manager;
        manager.state.set_displays(&displays);
        manager.state.set_floating(id, true);
        manager.state.send(id, Some(1), 0);
        // Neither handle is a real display, so `index_of` always returns the first one.
        manager.handles = vec![HMONITOR(1 as _), HMONITOR(2 as _)];
        let put_back = || {
            let first = Rect {
                left: 100,
                top: 100,
                right: 300,
                bottom: 300,
            };
            platform::place(window.0, first);
            assert_eq!(platform::frame(window.0), Some(first));
        };
        let is_moved = || {
            platform::frame(window.0).is_some_and(|frame| frame.left == 1100 && frame.top == 100)
        };

        put_back();
        manager.follow_display(id, FOLLOW_TRIES);
        for _ in 0..FOLLOW_TRIES {
            assert!(is_moved());
            put_back();
            manager.timer(SETTLE_TIMER);
        }
        assert!(is_moved());
        assert!(manager.following.is_empty());

        put_back();
        manager.follow_display(id, FOLLOW_TRIES);
        put_back();
        manager.event(EVENT_SYSTEM_MOVESIZESTART, window.0);
        manager.timer(SETTLE_TIMER);
        assert!(!is_moved());

        manager.follow_display(id, FOLLOW_TRIES);
        manager.handles[1] = platform::monitor_of(window.0);
        manager.timer(SETTLE_TIMER);
        assert!(manager.following.is_empty());
        Ok(())
    }

    struct Scene {
        manager: Manager,
        journal: PathBuf,
        saved: PathBuf,
        pins: PathBuf,
    }

    impl Scene {
        fn new(name: &str) -> Result<Self> {
            let (hidden, journal) = hidden::test_journal(name);
            let saved = journal.with_extension("workspaces");
            let pins = journal.with_extension("pins");
            let mut manager = Manager::load(
                MessageWindow::new()?,
                saved.clone(),
                hidden,
                Pins::load_from(pins.clone())?,
                channel().0,
            );
            manager.state.set_displays(&[Display {
                device: "primary".into(),
                work: Rect::default(),
                bounds: Rect::default(),
                dpi: 96,
            }]);
            Ok(Self {
                manager,
                journal,
                saved,
                pins,
            })
        }

        fn assign(&mut self, window: &MessageWindow, workspace: usize) -> WindowId {
            let id = platform::id(window.0);
            let identity = platform::identity(window.0).unwrap();
            self.manager
                .state
                .add(id, identity, 0, Some(workspace), false);
            id
        }

        fn show_workspace(&mut self, workspace: usize) {
            self.manager.state.switch(0, workspace);
            self.manager.apply();
        }

        fn journaled(&self) -> BTreeMap<WindowId, hidden::Saved> {
            journal::read(&self.journal).unwrap()
        }

        fn saved(&self) -> Workspaces {
            journal::read(&self.saved).unwrap()
        }
    }

    impl Drop for Scene {
        fn drop(&mut self) {
            for path in [&self.journal, &self.saved, &self.pins] {
                let _ = fs::remove_file(path);
            }
        }
    }

    #[test]
    fn the_shell_hears_about_a_switch_before_the_windows_move() -> Result<()> {
        let mut scene = Scene::new("notices")?;
        let (sender, notices) = channel();
        scene.manager.notify = sender;
        scene.manager.handles = vec![HMONITOR(7 as _)];
        let notice = |shown: &str, is_settled| Notice {
            shown: shown.into(),
            is_settled,
        };
        scene.show_workspace(2);
        assert!(
            notices
                .try_iter()
                .eq([notice("7:3", false), notice("7:3", true)])
        );
        scene.manager.apply();
        assert!(notices.try_iter().eq([notice("7:3", true)]));
        let later = [notice("7:4", true), notice("7:5", false)];
        assert_eq!(
            notice("7:3", false).merge(later.into_iter()),
            notice("7:5", true)
        );
        Ok(())
    }

    #[test]
    fn workspace_focus_retries_only_while_focus_is_lost() -> Result<()> {
        let mut scene = Scene::new("workspace-focus")?;
        let [game, editor, other] = [visible_window()?, visible_window()?, visible_window()?];
        let game_id = scene.assign(&game, 0);
        scene.assign(&editor, 1);
        scene.manager.state.switch(0, 0);
        explorer(Explorer::Refuses(vec![]));

        scene.manager.switch(0, 1)?;
        assert_eq!(platform::WORKSPACE_FOCUS.take(), Some(editor.0));
        scene.manager.check_focus(game.0);
        assert_eq!(platform::WORKSPACE_FOCUS.take(), Some(editor.0));
        scene.manager.check_focus(other.0);
        assert_eq!(platform::WORKSPACE_FOCUS.take(), None);

        scene.manager.ask(Ask::Show(game_id))?;
        assert_eq!(platform::WORKSPACE_FOCUS.take(), Some(game.0));
        for _ in 0..FOCUS_CHECKS {
            scene.manager.check_focus(editor.0);
            assert_eq!(platform::WORKSPACE_FOCUS.take(), Some(game.0));
        }
        scene.manager.check_focus(editor.0);
        assert_eq!(platform::WORKSPACE_FOCUS.take(), None);

        scene.manager.switch(0, 2)?;
        assert_eq!(platform::WORKSPACE_FOCUS.take(), Some(platform::desktop()));
        Ok(())
    }

    #[test]
    fn the_window_a_switch_hid_cannot_bring_its_workspace_back_at_once() -> Result<()> {
        let mut scene = Scene::new("leftover-focus")?;
        let window = MessageWindow::new()?;
        let id = scene.assign(&window, 1);
        scene.manager.state.switch(0, 0);
        scene.manager.quiet_until = Instant::now();
        scene.manager.focus_check = Some(FocusCheck {
            change: FocusChange::WorkspaceSwitch,
            before: id,
            monitor: 0,
            left: 1,
        });
        scene.manager.came_to_front(id);
        assert_eq!(scene.manager.state.monitors[0].active, 0);
        scene.manager.focus_check = None;
        scene.manager.came_to_front(id);
        assert_eq!(scene.manager.state.monitors[0].active, 1);
        Ok(())
    }

    #[test]
    fn commands_do_nothing_while_windows_reports_no_displays() -> Result<()> {
        let mut scene = Scene::new("no-displays")?;
        scene.manager.state = Workspaces::default();
        for action in [
            Action::Goto(1),
            Action::MoveTo(1),
            Action::Focus(Direction::Left),
            Action::Move(Direction::Left),
            Action::Float,
            Action::CycleLayout(Order::Next),
            Action::Resize(Size::Grow),
            Action::FocusCycle(Order::Next),
            Action::Swap(Order::Next),
        ] {
            scene.manager.key(action);
        }
        assert!(scene.manager.ask(Ask::CycleLayout(-1)).is_err());
        scene.manager.suspend("test");
        scene.manager.resume();
        assert!(scene.manager.paused.is_none());
        Ok(())
    }

    /// An empty tool window that Windows counts as visible but can't cloak.
    fn visible_window() -> Result<MessageWindow> {
        let window = MessageWindow::new()?;
        unsafe {
            let _ = ShowWindow(window.0, SW_SHOWNOACTIVATE);
        }
        assert!(platform::is_visible(window.0));
        Ok(window)
    }

    #[test]
    fn windows_minimized_or_restored_while_the_agent_was_stopped_are_noticed() -> Result<()> {
        let mut scene = Scene::new("stopped-minimize")?;
        let (restored, minimized) = (visible_window()?, visible_window()?);
        unsafe {
            let _ = ShowWindow(minimized.0, SW_SHOWMINNOACTIVE);
        }
        let ids = [&restored, &minimized].map(|window| scene.assign(window, 0));
        scene.manager.state.set_minimized(ids[0], true);
        scene.manager.refresh_all();
        let away = ids.map(|id| scene.manager.state.windows[&id].minimized);
        assert_eq!(away, [false, true]);
        Ok(())
    }

    fn is_above(window: &MessageWindow, other: &MessageWindow) -> bool {
        let order = platform::top_level_windows();
        let position = |w: &MessageWindow| order.iter().position(|&o| o == w.0).unwrap();
        position(window) < position(other)
    }

    fn raise(window: &MessageWindow) -> Result<()> {
        unsafe {
            SetWindowPos(
                window.0,
                Some(HWND_TOP),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )?;
        }
        Ok(())
    }

    #[test]
    fn switching_away_from_a_window_its_app_just_hid_keeps_workspaces_on() -> Result<()> {
        let mut scene = Scene::new("closing")?;
        let closing = MessageWindow::new()?;
        scene
            .manager
            .state
            .add(1, Default::default(), 0, Some(4), false);
        let id = scene.assign(&closing, 8);
        scene.show_workspace(1);
        assert_eq!(scene.manager.check_switching(), Ok(()));
        assert!(!scene.manager.is_managed(id));
        assert!(scene.journaled().is_empty());
        assert_eq!(scene.manager.state.locate(1), Some((0, 4)));
        Ok(())
    }

    #[test]
    fn an_app_hiding_its_window_on_another_workspace_keeps_workspaces_on() -> Result<()> {
        let mut scene = Scene::new("closed-to-tray")?;
        let closing = MessageWindow::new()?;
        let id = scene.assign(&closing, 8);
        let saved = hidden::Saved::read(id)?.unwrap();
        scene.manager.hidden.add([(id, saved)])?;
        scene.manager.state.switch(0, 1);
        scene.manager.event(EVENT_OBJECT_HIDE, closing.0);
        assert_eq!(scene.manager.check_switching(), Ok(()));
        assert!(!scene.manager.is_managed(id));
        Ok(())
    }

    #[test]
    fn closing_a_window_its_app_hid_clears_its_record() -> Result<()> {
        let mut scene = Scene::new("closed-later")?;
        let window = MessageWindow::new()?;
        let id = platform::id(window.0);
        let saved = hidden::Saved::read(id)?.unwrap();
        scene.manager.hidden.add([(id, saved)])?;
        let handle = window.0;
        drop(window);
        scene.manager.event(EVENT_OBJECT_DESTROY, handle);
        assert!(scene.journaled().is_empty());
        Ok(())
    }

    #[test]
    fn every_window_is_recorded_before_the_first_one_is_hidden() -> Result<()> {
        let mut scene = Scene::new("refused")?;
        let windows = (0..20)
            .map(|_| visible_window())
            .collect::<Result<Vec<_>>>()?;
        let mut ids: Vec<_> = windows.iter().map(|w| scene.assign(w, 0)).collect();
        ids.sort_unstable();
        explorer(Explorer::Down);
        scene.show_workspace(1);
        assert!(scene.manager.check_switching().is_err());
        assert_eq!(scene.journaled().into_keys().collect::<Vec<_>>(), ids);
        Ok(())
    }

    #[test]
    fn recovered_windows_stay_behind_the_ones_already_shown() -> Result<()> {
        type Recovery = fn(&mut Manager);
        let recoveries: [Recovery; 3] = [
            |manager| {
                let _ = manager.ask(Ask::Restore);
            },
            |manager| manager.suspend("test"),
            |manager| {
                for window in manager.state.windows.values_mut() {
                    window.fullscreen = true;
                }
                let _ = manager.stop();
            },
        ];
        for recover in recoveries {
            let mut scene = Scene::new("behind")?;
            let shown = MessageWindow::new()?;
            let game = MessageWindow::new()?;
            let id = scene.assign(&game, 2);
            let saved = hidden::Saved::read(id)?.unwrap();
            scene.manager.hidden.add([(id, saved)])?;
            scene.manager.state.switch(0, 0);
            raise(&game)?;
            assert!(is_above(&game, &shown));
            recover(&mut scene.manager);
            assert!(is_above(&shown, &game));
        }
        Ok(())
    }

    #[test]
    fn recovery_saves_the_latest_workspaces_and_not_the_gathered_ones() -> Result<()> {
        let mut scene = Scene::new("late-save")?;
        scene
            .manager
            .state
            .add(1, Default::default(), 0, Some(2), false);
        scene.manager.state.switch(0, 0);
        scene.manager.save();
        scene.manager.state.send(1, None, 5);
        scene.manager.ask(Ask::Restore)?;
        assert_eq!(scene.manager.state.locate(1), Some((0, 0)));
        assert_eq!(scene.saved().locate(1), Some((0, 5)));
        scene.manager.save();
        assert_eq!(scene.saved().locate(1), Some((0, 5)));
        Ok(())
    }

    #[test]
    fn unreadable_saved_workspaces_are_kept() -> Result<()> {
        let mut scene = Scene::new("unreadable")?;
        let aside = scene.saved.with_extension("bad.json");
        let reload = |scene: &Scene| -> Result<Manager> {
            Ok(Manager::load(
                MessageWindow::new()?,
                scene.saved.clone(),
                hidden::test_journal("unreadable").0,
                Pins::load_from(scene.pins.clone())?,
                channel().0,
            ))
        };
        fs::write(&scene.saved, "{ not json")?;
        scene.manager = reload(&scene)?;
        scene.manager.save();
        assert_eq!(fs::read_to_string(&aside)?, "{ not json");
        assert!(scene.manager.snapshot()["stateError"].is_string());
        assert_eq!(scene.saved().windows.len(), 0);

        // A folder in the way blocks the rename.
        fs::remove_file(&aside)?;
        fs::create_dir(&aside)?;
        fs::write(&scene.saved, "{ still not json")?;
        scene.manager = reload(&scene)?;
        scene.manager.save();
        let kept = fs::read_to_string(&scene.saved)?;
        fs::remove_dir(&aside)?;
        assert_eq!(kept, "{ still not json");
        Ok(())
    }

    fn explorer(answers: cloak::fake::Explorer) {
        cloak::fake::EXPLORER.set(Some(answers));
    }

    #[test]
    fn workspaces_come_back_once_explorer_answers_again() -> Result<()> {
        let mut scene = Scene::new("resume")?;
        let [kept, closed, opened] = [visible_window()?, visible_window()?, visible_window()?];
        let kept = scene.assign(&kept, 6);
        let closed = scene.assign(&closed, 4);
        explorer(Explorer::Down);
        scene.show_workspace(1);
        assert!(scene.manager.check_switching().is_err());
        assert_eq!(scene.manager.state.locate(kept), Some((0, 1)));

        scene.manager.untrack(closed);
        let opened = scene.assign(&opened, 1);
        scene.manager.timer(RESUME_TIMER);
        assert!(scene.manager.check_switching().is_err());
        assert_eq!(scene.manager.state.locate(kept), Some((0, 1)));

        explorer(Explorer::Refuses(vec![]));
        scene.manager.timer(RESUME_TIMER);
        assert_eq!(scene.manager.check_switching(), Ok(()));
        assert_eq!(scene.manager.state.monitors[0].active, 1);
        assert_eq!(scene.manager.state.locate(kept), Some((0, 6)));
        assert_eq!(scene.manager.state.locate(opened), Some((0, 1)));
        assert!(!scene.manager.is_managed(closed));
        assert_eq!(scene.journaled().into_keys().collect::<Vec<_>>(), [kept]);
        Ok(())
    }

    #[test]
    fn moving_a_window_after_a_failure_resumes_workspaces_first() -> Result<()> {
        let mut scene = Scene::new("resume-on-use")?;
        let [first, second] = [visible_window()?, visible_window()?];
        let first = scene.assign(&first, 6);
        let second = scene.assign(&second, 4);
        explorer(Explorer::Down);
        scene.show_workspace(1);
        assert!(scene.manager.send(first, None, 2).is_err());
        explorer(Explorer::Refuses(vec![]));
        scene.manager.send(first, None, 2)?;
        assert_eq!(scene.manager.state.locate(first), Some((0, 2)));
        assert_eq!(scene.manager.state.locate(second), Some((0, 4)));
        Ok(())
    }

    #[test]
    fn a_requested_recovery_keeps_windows_shown_until_the_agent_restarts() -> Result<()> {
        let mut scene = Scene::new("requested")?;
        let window = visible_window()?;
        let id = scene.assign(&window, 6);
        explorer(Explorer::Down);
        scene.show_workspace(1);
        explorer(Explorer::Refuses(vec![]));
        scene.manager.ask(Ask::Restore)?;
        scene.manager.timer(RESUME_TIMER);
        assert!(scene.manager.send(id, None, 2).is_err());
        assert_eq!(scene.manager.state.locate(id), Some((0, 1)));
        assert!(scene.journaled().is_empty());
        Ok(())
    }

    #[test]
    fn one_window_that_cannot_be_hidden_joins_the_shown_workspace() -> Result<()> {
        let mut scene = Scene::new("one-refused")?;
        let [refused, other] = [visible_window()?, visible_window()?];
        explorer(Explorer::Refuses(vec![refused.0]));
        let refused = scene.assign(&refused, 6);
        let other = scene.assign(&other, 4);
        scene.show_workspace(1);
        scene.manager.timer(SETTLE_TIMER);
        assert_eq!(scene.manager.state.locate(refused), Some((0, 6)));
        scene.manager.timer(SETTLE_TIMER);
        assert_eq!(scene.manager.check_switching(), Ok(()));
        assert_eq!(scene.manager.state.locate(refused), Some((0, 1)));
        assert_eq!(scene.manager.state.locate(other), Some((0, 4)));
        assert_eq!(scene.journaled().into_keys().collect::<Vec<_>>(), [other]);
        Ok(())
    }

    /// Windows takes a moment to record a new window, about 11 ms on build 26300.
    #[test]
    fn a_launch_that_reuses_a_window_leaves_the_next_one_alone() -> Result<()> {
        let mut scene = Scene::new("reused-window")?;
        let reused = visible_window()?;
        let id = scene.assign(&reused, 0);
        scene.manager.command(Command::Launching(true));
        assert!(scene.manager.launch.is_some());
        scene.manager.came_to_front(id);
        assert!(scene.manager.launch.is_none());
        Ok(())
    }

    #[test]
    fn a_launch_that_reuses_the_focus_only_focuses_its_own_windows() -> Result<()> {
        let window = visible_window()?;
        let until = Instant::now() + LAUNCH_WAIT;
        let own = platform::program(window.0);
        assert!(own.is_some());
        let other = Some(r"C:\Windows\notepad.exe".to_owned());
        for (until, program, expected) in [
            (until, None, true),
            (until, own, true),
            (until, other, false),
            (Instant::now(), None, false),
        ] {
            assert_eq!(Launch { until, program }.opened(window.0), expected);
        }
        Ok(())
    }

    #[test]
    fn an_unreadable_settings_file_keeps_the_current_tiling() -> Result<()> {
        let mut scene = Scene::new("unreadable-settings")?;
        let wide = Tiling {
            gap: 40,
            ..Tiling::default()
        };
        scene.manager.use_tiling(Ok((wide, None)));
        scene.manager.use_tiling(Err("unreadable".into()));
        assert_eq!(scene.manager.tiling.gap, 40);
        assert!(scene.manager.tiling_error.is_some());
        scene.manager.use_tiling(Ok((Tiling::default(), None)));
        assert_eq!(scene.manager.tiling.gap, Tiling::default().gap);
        assert!(scene.manager.tiling_error.is_none());
        Ok(())
    }

    #[test]
    fn a_window_too_new_to_hide_is_hidden_on_the_next_try() -> Result<()> {
        let mut scene = Scene::new("new-window")?;
        let window = visible_window()?;
        explorer(Explorer::Refuses(vec![window.0]));
        let id = scene.assign(&window, 6);
        scene.show_workspace(1);
        assert_eq!(scene.manager.check_switching(), Ok(()));
        assert!(scene.journaled().is_empty());
        explorer(Explorer::Refuses(vec![]));
        scene.manager.timer(SETTLE_TIMER);
        assert_eq!(scene.manager.state.locate(id), Some((0, 6)));
        assert_eq!(scene.journaled().into_keys().collect::<Vec<_>>(), [id]);
        Ok(())
    }

    /// Right after Explorer restarts, it answers but doesn't know any window yet.
    #[test]
    fn refusing_every_window_pauses_instead_of_moving_them_all() -> Result<()> {
        let mut scene = Scene::new("all-refused")?;
        let windows = [visible_window()?, visible_window()?];
        let first = scene.assign(&windows[0], 6);
        let second = scene.assign(&windows[1], 4);
        explorer(Explorer::Refuses(windows.iter().map(|w| w.0).collect()));
        scene.show_workspace(1);
        scene.manager.timer(SETTLE_TIMER);
        scene.manager.timer(SETTLE_TIMER);
        scene.manager.timer(RESUME_TIMER);
        assert!(scene.manager.check_switching().is_err());
        explorer(Explorer::Refuses(vec![]));
        scene.manager.timer(RESUME_TIMER);
        assert_eq!(scene.manager.state.locate(first), Some((0, 6)));
        assert_eq!(scene.manager.state.locate(second), Some((0, 4)));
        Ok(())
    }

    /// Follows the reported steps: close an app and switch workspaces while it closes.
    #[test]
    #[ignore = "shows windows on the desktop"]
    fn switching_while_a_window_closes_keeps_workspaces_on() -> Result<()> {
        for (destroy, wait) in [false, true]
            .into_iter()
            .flat_map(|destroy| [0, 2, 5, 8, 10, 12, 15, 20, 40].map(|wait| (destroy, wait)))
        {
            let (sender, receiver) = channel();
            let (close, closing) = channel::<()>();
            let app = thread::spawn(move || unsafe {
                let window = cloak::tests::test_window();
                sender.send(platform::id(window)).unwrap();
                while closing.try_recv().is_err() {
                    cloak::tests::pump(Duration::from_millis(1));
                }
                if destroy {
                    let _ = DestroyWindow(window);
                } else {
                    let _ = ShowWindow(window, SW_HIDE);
                }
                cloak::tests::pump(Duration::from_millis(100));
                let _ = DestroyWindow(window);
            });
            let id = receiver.recv()?;
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            let mut scene = Scene::new("closing-live")?;
            let identity = platform::identity(platform::hwnd(id)).unwrap();
            scene.manager.state.add(id, identity, 0, Some(8), false);
            close.send(())?;
            thread::sleep(Duration::from_millis(wait));
            scene.show_workspace(1);
            assert_eq!(scene.manager.check_switching(), Ok(()), "after {wait} ms");
            app.join().unwrap();
        }
        Ok(())
    }
}
