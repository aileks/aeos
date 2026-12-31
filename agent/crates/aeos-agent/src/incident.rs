//! What the recovery pop-up says. Several threads report progress, and some of it arrives late. Each update names
//! its incident, so only the one that is still open can change the pop-up.

use crate::{dialog, identity, log, popup};
use std::{
    sync::{Condvar, Mutex, MutexGuard},
    thread,
    time::Duration,
};
use windows::Win32::Foundation::HWND;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Closing {
    /// The incident is still open.
    Later,
    /// After Windows' own notification time, or a click.
    Soon,
    OnClick,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Message {
    /// New for each message, so an old timer can't close a later one.
    pub version: u64,
    pub title: String,
    pub detail: String,
    pub closing: Closing,
}

#[derive(Default)]
struct Board {
    newest: u64,
    /// The newest incident until it has an outcome.
    open: Option<u64>,
    message: Option<Message>,
    version: u64,
}

impl Board {
    fn begin(&mut self, is_shown: bool) -> Incident {
        self.newest += 1;
        self.open = is_shown.then_some(self.newest);
        self.message = None;
        Incident(self.newest)
    }

    /// Without a title, the last one stays.
    fn show(&mut self, incident: Incident, title: Option<&str>, detail: &str, closing: Closing) {
        if self.open != Some(incident.0) {
            return;
        }
        let last = self.message.take().map(|message| message.title);
        let title = title.map(str::to_owned).or(last).unwrap_or_default();
        self.version += 1;
        self.message = Some(Message {
            version: self.version,
            title,
            detail: detail.into(),
            closing,
        });
        if closing != Closing::Later {
            self.open = None;
        }
    }

    fn close(&mut self, incident: Incident) {
        if self.open == Some(incident.0) {
            self.open = None;
            self.message = None;
        }
    }

    /// The time for this message ran out, or the user clicked it.
    fn dismiss(&mut self, version: u64) {
        let is_over =
            |message: &Message| message.version == version && message.closing != Closing::Later;
        if self.message.as_ref().is_some_and(is_over) {
            self.message = None;
        }
    }
}

struct State {
    board: Board,
    /// Whether a thread draws the pop-up. It ends with the last message.
    is_drawn: bool,
    window: Option<usize>,
}

static STATE: Mutex<State> = Mutex::new(State {
    board: Board {
        newest: 0,
        open: None,
        message: None,
        version: 0,
    },
    is_drawn: false,
    window: None,
});
static CLOSED: Condvar = Condvar::new();

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Never waits for the pop-up, because recovery has to go on without it.
fn change(update: impl FnOnce(&mut Board)) {
    let mut state = lock();
    update(&mut state.board);
    if cfg!(test) {
        return;
    }
    if let Some(window) = state.window {
        popup::wake(HWND(window as *mut _));
    } else if !state.is_drawn && state.board.message.is_some() {
        state.is_drawn = true;
        thread::spawn(|| {
            if let Err(error) = popup::run() {
                log::basic(format!("Couldn't show the recovery pop-up: {error}"));
                stop_drawing(&mut lock());
            }
        });
    }
}

fn stop_drawing(state: &mut State) {
    state.window = None;
    state.is_drawn = false;
    CLOSED.notify_all();
}

/// The pop-up's window exists and takes messages.
pub(crate) fn opened(window: HWND) {
    lock().window = Some(window.0 as usize);
}

/// Nothing means the pop-up has to close. The next message gets a new one.
pub(crate) fn message() -> Option<Message> {
    let mut state = lock();
    if state.board.message.is_none() {
        stop_drawing(&mut state);
    }
    state.board.message.clone()
}

pub(crate) fn dismiss(version: u64) {
    change(|board| board.dismiss(version));
}

/// For a process that would otherwise exit while the pop-up still shows something.
pub(crate) fn wait_until_closed(limit: Duration) {
    drop(CLOSED.wait_timeout_while(lock(), limit, |state| state.is_drawn));
}

/// One recovery, from the first sign of trouble to its outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Incident(u64);

/// Replaces the last incident, and closes its recovery window. Setup shows its own progress, so nothing appears
/// while it runs.
pub(crate) fn begin(title: &str, detail: &str) -> Incident {
    let is_shown = !identity::maintenance_is_running();
    let mut incident = Incident(0);
    change(|board| {
        incident = board.begin(is_shown);
        board.show(incident, Some(title), detail, Closing::Later);
    });
    dialog::close();
    incident
}

impl Incident {
    pub fn update(self, title: &str, detail: &str) {
        change(|board| board.show(self, Some(title), detail, Closing::Later));
    }

    /// Keeps the title.
    pub fn progress(self, detail: &str) {
        change(|board| board.show(self, None, detail, Closing::Later));
    }

    /// Call only after checking the result.
    pub fn succeed(self) {
        change(|board| board.show(self, Some("Your desktop is ready"), "", Closing::Soon));
    }

    /// For an outcome that no window could show.
    pub fn keep(self, title: &str, detail: &str) {
        change(|board| board.show(self, Some(title), detail, Closing::OnClick));
    }

    /// The recovery window or setup takes over.
    pub fn close(self) {
        change(|board| board.close(self));
    }

    pub fn is_open(self) -> bool {
        lock().board.open == Some(self.0)
    }

    pub fn is_newest(self) -> bool {
        lock().board.newest == self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(board: &Board) -> Option<&str> {
        board.message.as_ref().map(|message| message.title.as_str())
    }

    #[test]
    fn one_message_follows_an_incident_to_its_outcome() {
        let mut board = Board::default();
        let incident = board.begin(true);
        board.show(incident, Some("Explorer stopped"), "", Closing::Later);
        board.show(incident, None, "Restoring the bar.", Closing::Later);
        let message = board.message.clone().unwrap();
        assert_eq!(message.title, "Explorer stopped");
        assert_eq!(message.detail, "Restoring the bar.");
        // A running recovery stays visible, whatever the user clicks.
        board.dismiss(message.version);
        assert!(board.message.is_some());

        board.show(incident, Some("Ready"), "", Closing::Soon);
        board.show(incident, Some("Late"), "", Closing::Later);
        assert_eq!(title(&board), Some("Ready"));
        board.dismiss(board.version);
        assert_eq!(board.message, None);
    }

    #[test]
    fn a_late_update_or_timer_cannot_change_a_new_incident() {
        let mut board = Board::default();
        let first = board.begin(true);
        board.show(first, Some("Ready"), "", Closing::Soon);
        let timer = board.version;

        let second = board.begin(true);
        board.show(second, Some("Agent stopped"), "", Closing::Later);
        board.dismiss(timer);
        board.show(first, Some("Shell stopped"), "", Closing::Later);
        board.show(first, Some("Ready"), "", Closing::Soon);
        board.close(first);
        assert_eq!(title(&board), Some("Agent stopped"));

        // The second one's own timer is new too.
        board.show(second, Some("Ready"), "", Closing::Soon);
        board.dismiss(timer);
        assert_eq!(title(&board), Some("Ready"));
    }

    #[test]
    fn nothing_returns_after_the_window_took_over_or_during_setup() {
        let mut board = Board::default();
        let incident = board.begin(true);
        board.show(incident, Some("Returning"), "", Closing::Later);
        board.close(incident);
        board.show(incident, None, "Closing the shell.", Closing::Later);
        assert_eq!(board.message, None);

        board.show(incident, Some("Returning"), "", Closing::Later);
        let during_setup = board.begin(false);
        board.show(during_setup, Some("Starting"), "", Closing::Later);
        assert_eq!(board.message, None);
        // It still outdates an earlier recovery window.
        assert_ne!(board.newest, incident.0);
    }

    #[test]
    fn an_outcome_no_window_could_show_waits_for_a_click() {
        let mut board = Board::default();
        let incident = board.begin(true);
        board.show(incident, Some("Not finished"), "", Closing::OnClick);
        assert_eq!(board.message.as_ref().unwrap().closing, Closing::OnClick);
        board.dismiss(board.version - 1);
        assert!(board.message.is_some());
        board.dismiss(board.version);
        assert!(board.message.is_none());
    }
}
