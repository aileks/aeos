//! waku 0.13.4 moves by direction. Only the main slot needs a temporary focus change.
use crate::{
    Result, focus,
    keys::{is_active, wakuc},
};
use aeos_agent_core::keys::{Action, Direction, Order};
use std::fmt;
use windows::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::GetForegroundWindow,
};

#[derive(Debug, PartialEq)]
pub enum TileError {
    LeftEdge,
    NotTiled,
}

impl fmt::Display for TileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LeftEdge => "No window to the left",
            Self::NotTiled => "The focused window isn't tiled",
        })
    }
}

impl std::error::Error for TileError {}

#[derive(Debug, PartialEq)]
enum Slot {
    Main,
    Stack { first: bool, last: bool },
}

fn slot(frame: RECT, area: RECT, gap: i32) -> Option<Slot> {
    // Match waku's kMovedTolerance for visible frame bounds.
    let near = |a: i32, b: i32| a.abs_diff(b) <= 2;
    let first = near(frame.top, area.top + gap);
    let last = near(frame.bottom, area.bottom - gap);
    match (
        near(frame.left, area.left + gap),
        near(frame.right, area.right - gap),
    ) {
        (true, false) if first && last => Some(Slot::Main),
        (false, true) => Some(Slot::Stack { first, last }),
        _ => None,
    }
}

fn position(window: HWND, gap: i32) -> Option<(HMONITOR, Slot)> {
    let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONULL) };
    Some((
        monitor,
        slot(focus::frame(window)?, focus::work_area(monitor)?, gap)?,
    ))
}

fn direction(first: bool, last: bool, order: Order) -> Direction {
    match order {
        Order::Next if !last => Direction::Down,
        Order::Previous if !first => Direction::Up,
        _ => Direction::Left,
    }
}

fn focused(window: HWND) -> bool {
    is_active() && unsafe { GetForegroundWindow() == window }
}

pub fn move_window(window: HWND, order: Order, status: &str) -> Result<()> {
    let Some(gap) = focus::main_stack_gap(status) else {
        return Ok(());
    };
    let Some((monitor, source)) = position(window, gap) else {
        return Ok(());
    };
    if !focused(window) {
        return Ok(());
    }
    if let Slot::Stack { first, last } = source {
        return match wakuc(&Action::Move(direction(first, last, order)).wakuc_args()) {
            Err(err) if err.downcast_ref() != Some(&TileError::NotTiled) => Err(err),
            _ => Ok(()),
        };
    }

    // Ordered focus also works from a float, so first confirm waku recognizes a leftmost tile.
    match wakuc(&Action::Focus(Direction::Left).wakuc_args()) {
        Err(err) if err.downcast_ref() == Some(&TileError::LeftEdge) => (),
        Err(err) if err.downcast_ref() == Some(&TileError::NotTiled) => return Ok(()),
        Err(err) => return Err(err),
        Ok(_) => return Ok(()),
    }
    if !focused(window) {
        return Ok(());
    }
    focus::cycle(window, order, status)?;
    let target = unsafe { GetForegroundWindow() };
    let Some((screen, Slot::Stack { first, last })) = position(target, gap) else {
        return Ok(());
    };
    let expected = match order {
        Order::Next => first,
        Order::Previous => last,
    };
    if screen != monitor || !expected || !focused(target) {
        return Ok(());
    }
    let result = wakuc(&Action::Move(Direction::Left).wakuc_args());
    if focused(target) {
        focus::activate(target, window)?;
    }
    result.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_and_stack_on_a_secondary_monitor() {
        let area = RECT {
            left: -1000,
            top: 30,
            right: 0,
            bottom: 900,
        };
        let main = RECT {
            left: -992,
            top: 38,
            right: -504,
            bottom: 892,
        };
        assert_eq!(slot(main, area, 8), Some(Slot::Main));
        assert_eq!(slot(RECT { right: -8, ..main }, area, 8), None);
        let stack = RECT {
            left: -496,
            right: -8,
            ..main
        };
        assert_eq!(
            slot(stack, area, 8),
            Some(Slot::Stack {
                first: true,
                last: true
            })
        );
        assert_eq!(
            slot(
                RECT {
                    top: 300,
                    bottom: 600,
                    ..stack
                },
                area,
                8
            ),
            Some(Slot::Stack {
                first: false,
                last: false
            })
        );
        assert_eq!(direction(true, false, Order::Previous), Direction::Left);
        assert_eq!(direction(false, true, Order::Next), Direction::Left);
        assert_eq!(direction(true, false, Order::Next), Direction::Down);
        assert_eq!(direction(false, true, Order::Previous), Direction::Up);
    }
}
