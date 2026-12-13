//! Super+drag. The mouse hook only queues pointer positions. This thread finds the window, asks
//! the shell to focus it, and moves or resizes it, so a hung window can't stall the hook.

use crate::{
    floats, identity,
    keys::{send_key, wakuc},
};
use aeos_agent_core::drag::{Corner, Drag, Point, Rect, nearest_corner};
use std::sync::mpsc::Receiver;
use windows::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT, WPARAM},
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

pub enum Message {
    Begin { point: Point, resize: bool },
    Move(Point),
    End,
}

enum Active {
    Moving(HWND, Drag),
    /// Windows' own sizing loop runs in the window's thread until the agent ends it.
    Sizing(HWND),
}

/// Windows that belong to the desktop, the taskbar or the shell itself are never dragged.
const SKIPPED_CLASSES: [&str; 4] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
];

const VK_RETURN: u16 = 0x0D;

fn class_name(window: HWND) -> String {
    let mut buffer = [0u16; 64];
    let length = unsafe { GetClassNameW(window, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

fn is_waku(window: HWND) -> bool {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    identity::image_path(pid).is_ok_and(|path| path.to_ascii_lowercase().ends_with(r"\waku.exe"))
}

/// The top-level window under the pointer, if it is an ordinary app window.
fn window_at(point: Point) -> Option<HWND> {
    let window = unsafe {
        GetAncestor(
            WindowFromPoint(POINT {
                x: point.x,
                y: point.y,
            }),
            GA_ROOT,
        )
    };
    let skipped = window.is_invalid()
        || window == unsafe { GetShellWindow() }
        || window == unsafe { GetDesktopWindow() }
        || unsafe { IsZoomed(window).as_bool() || IsIconic(window).as_bool() }
        || SKIPPED_CLASSES.contains(&class_name(window).as_str())
        || is_waku(window);
    (!skipped).then_some(window)
}

fn window_rect(window: HWND) -> Option<Rect> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(window, &mut rect) }.ok()?;
    Some(Rect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    })
}

/// Starts the sizing loop a border drag starts, so waku resizes a tiled window inside its
/// layout instead of floating it. The `SC_SIZE` codes for corners are the `WMSZ_` values.
fn start_sizing(window: HWND, point: Point) -> Option<Active> {
    let code = match nearest_corner(window_rect(window)?, point) {
        Corner::TopLeft => 4,
        Corner::TopRight => 5,
        Corner::BottomLeft => 7,
        Corner::BottomRight => 8,
    };
    let position = (point.x as u16 as isize) | ((point.y as u16 as isize) << 16);
    unsafe {
        PostMessageW(
            Some(window),
            WM_SYSCOMMAND,
            WPARAM(SC_SIZE as usize + code),
            LPARAM(position),
        )
    }
    .ok()?;
    Some(Active::Sizing(window))
}

/// Whether the window's thread is in a move or size loop, so Enter goes to the loop and not
/// to the app.
fn is_sizing(window: HWND) -> bool {
    let thread = unsafe { GetWindowThreadProcessId(window, None) };
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetGUIThreadInfo(thread, &mut info) }.is_ok() && info.flags.contains(GUI_INMOVESIZE)
}

fn begin(point: Point, resize: bool) -> Option<Active> {
    let window = window_at(point)?;
    // waku floats only the focused window, and the agent can't take focus itself.
    let _ = wakuc(&[
        "call".into(),
        "aeos".into(),
        "focusWindow".into(),
        (window.0 as isize).to_string(),
    ]);
    if resize {
        return start_sizing(window, point);
    }
    if let Ok(answer) = wakuc(&["tile".into(), "float".into()]) {
        floats::record_answer(window, &answer);
    }
    // Floating can move the window, so read its place afterward.
    Some(Active::Moving(
        window,
        Drag::begin(window_rect(window)?, point),
    ))
}

fn move_to(window: HWND, drag: &Drag, point: Point) {
    let rect = drag.rect_at(point);
    unsafe {
        let _ = SetWindowPos(
            window,
            None,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSIZE,
        );
    }
}

pub fn run(receiver: Receiver<Message>) {
    // The hook reports per-monitor physical coordinates; window positions must use the same.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let mut current: Option<Active> = None;
    for first in receiver.iter() {
        let mut batch = vec![first];
        batch.extend(receiver.try_iter());
        for (index, message) in batch.iter().enumerate() {
            match message {
                // Only the latest of several queued moves matters.
                Message::Move(_) if matches!(batch.get(index + 1), Some(Message::Move(_))) => {}
                Message::Move(point) => {
                    if let Some(Active::Moving(window, drag)) = &current {
                        move_to(*window, drag, *point);
                    }
                }
                Message::Begin { point, resize } => current = begin(*point, *resize),
                Message::End => {
                    // Enter ends the sizing loop and keeps the new size.
                    if let Some(Active::Sizing(window)) = current.take()
                        && is_sizing(window)
                    {
                        send_key(VK_RETURN, false);
                        send_key(VK_RETURN, true);
                    }
                }
            }
        }
    }
}
