//! waku can report a successful focus step while Windows leaves the previous
//! window active. In mainStack the visible tile bounds give us the exact target.
use crate::{
    Result,
    keys::{is_active, wakuc},
};
use aeos_agent_core::keys::{Action, Order};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        Graphics::{Dwm::*, Gdi::*},
        System::Threading::{AttachThreadInput, GetCurrentThreadId},
        UI::{Input::KeyboardAndMouse::IsWindowEnabled, WindowsAndMessaging::*},
    },
    core::BOOL,
};

pub fn frame(window: HWND) -> Option<RECT> {
    let mut frame = RECT::default();
    unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut frame).cast(),
            size_of::<RECT>() as u32,
        )
        .ok()?;
    }
    Some(frame)
}

pub fn work_area(monitor: HMONITOR) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        GetMonitorInfoW(monitor, &mut info).ok().ok()?;
    }
    Some(info.rcWork)
}

pub fn main_stack_gap(status: &str) -> Option<i32> {
    let field = |name: &str| status.split("; ").find_map(|part| part.strip_prefix(name));
    if field("layout=") != Some("mainStack") || field("paused=") != Some("no") {
        return None;
    }
    field("gap=")?.parse().ok()
}

unsafe extern "system" fn collect(window: HWND, context: LPARAM) -> BOOL {
    unsafe {
        if IsWindowVisible(window).as_bool()
            && IsWindowEnabled(window).as_bool()
            && !IsIconic(window).as_bool()
            && !IsZoomed(window).as_bool()
            && GetWindow(window, GW_OWNER).is_err()
        {
            let mut cloaked = 0u32;
            if DwmGetWindowAttribute(
                window,
                DWMWA_CLOAKED,
                (&raw mut cloaked).cast(),
                size_of::<u32>() as u32,
            )
            .is_ok()
                && cloaked == 0
                && let Some(bounds) = frame(window)
            {
                (*(context.0 as *mut Vec<(HWND, RECT)>)).push((window, bounds));
            }
        }
    }
    BOOL(1)
}

// Require a complete column. Overlaps, missing tiles, or an ambiguous layout
// fall back to waku rather than selecting a floating window by proximity.
fn ordered_tiles(windows: &[(HWND, RECT)], area: RECT, gap: i32) -> Option<Vec<HWND>> {
    let near = |a: i32, b: i32| a.abs_diff(b) <= 2;
    let top = area.top + gap;
    let bottom = area.bottom - gap;
    let right = area.right - gap;
    let mut main = windows.iter().filter(|(_, r)| {
        near(r.left, area.left + gap)
            && near(r.top, top)
            && near(r.bottom, bottom)
            && r.right < right
    });
    let &(first, rect) = main.next()?;
    if main.next().is_some() {
        return None;
    }
    let mut stack: Vec<_> = windows
        .iter()
        .filter(|(_, r)| near(r.left, rect.right + gap) && near(r.right, right))
        .collect();
    stack.sort_by_key(|(_, r)| r.top);
    let mut tiles = vec![first];
    let mut next = top;
    for &(window, bounds) in stack {
        if !near(bounds.top, next) {
            return None;
        }
        tiles.push(window);
        next = bounds.bottom + gap;
    }
    (tiles.len() > 1 && near(next - gap, bottom)).then_some(tiles)
}

fn target(source: HWND, order: Order, gap: i32) -> Option<HWND> {
    let monitor = unsafe { MonitorFromWindow(source, MONITOR_DEFAULTTONULL) };
    let area = work_area(monitor)?;
    let mut windows: Vec<(HWND, RECT)> = Vec::new();
    unsafe {
        EnumWindows(Some(collect), LPARAM((&raw mut windows) as isize)).ok()?;
    }
    adjacent(&ordered_tiles(&windows, area, gap)?, source, order)
}

fn adjacent(tiles: &[HWND], source: HWND, order: Order) -> Option<HWND> {
    let index = tiles.iter().position(|&window| window == source)?;
    let step = if order == Order::Next {
        1
    } else {
        tiles.len() - 1
    };
    Some(tiles[(index + step) % tiles.len()])
}

pub fn activate(source: HWND, target: HWND) -> Result<()> {
    unsafe {
        if IsHungAppWindow(source).as_bool() || IsHungAppWindow(target).as_bool() {
            return Err("Window is not responding".into());
        }
        let own = GetCurrentThreadId();
        let from = GetWindowThreadProcessId(source, None);
        let to = GetWindowThreadProcessId(target, None);
        // Terminal windows share a UI thread. Joining only the foreground
        // thread can leave focus trapped in that application.
        let joined_from = AttachThreadInput(own, from, true).as_bool();
        let joined_to = from != to && AttachThreadInput(own, to, true).as_bool();
        let unchanged = GetForegroundWindow() == source;
        if unchanged {
            let _ = SetForegroundWindow(target);
        }
        if joined_to {
            let _ = AttachThreadInput(own, to, false);
        }
        if joined_from {
            let _ = AttachThreadInput(own, from, false);
        }
        if unchanged && GetForegroundWindow() != target {
            return Err("Windows did not focus the selected window".into());
        }
    }
    Ok(())
}

pub fn cycle(source: HWND, order: Order, status: &str) -> Result<()> {
    let destination = main_stack_gap(status).and_then(|gap| target(source, order, gap));
    if !is_active() || unsafe { GetForegroundWindow() } != source {
        return Ok(());
    }
    match destination {
        Some(window) => activate(source, window),
        None => wakuc(&Action::FocusCycle(order).wakuc_args()).map(|_| ()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_tiles_in_visual_order_with_an_unrelated_float() {
        let main = HWND(1 as _);
        let top = HWND(2 as _);
        let middle = HWND(3 as _);
        let bottom = HWND(4 as _);
        let area = RECT {
            left: 0,
            top: 30,
            right: 2560,
            bottom: 1440,
        };
        let row = |top, bottom| RECT {
            left: 1497,
            top,
            right: 2552,
            bottom,
        };
        let windows = [
            (middle, row(505, 964)),
            (bottom, row(972, 1432)),
            (
                main,
                RECT {
                    left: 8,
                    top: 38,
                    right: 1489,
                    bottom: 1432,
                },
            ),
            (top, row(38, 497)),
            (
                HWND(5 as _),
                RECT {
                    left: 450,
                    top: 100,
                    right: 1600,
                    bottom: 800,
                },
            ),
        ];
        let tiles = ordered_tiles(&windows, area, 8).unwrap();
        for (from, to) in [(main, top), (top, middle), (middle, bottom), (bottom, main)] {
            assert_eq!(adjacent(&tiles, from, Order::Next), Some(to));
            assert_eq!(adjacent(&tiles, to, Order::Previous), Some(from));
        }
        assert_eq!(adjacent(&tiles, windows[4].0, Order::Next), None);
        assert_eq!(ordered_tiles(&windows[1..], area, 8), None);
    }
}
