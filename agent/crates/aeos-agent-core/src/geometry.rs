//! Screen coordinates in physical pixels, as Windows reports them to a per-monitor aware thread.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn width(self) -> i32 {
        self.right - self.left
    }

    pub fn height(self) -> i32 {
        self.bottom - self.top
    }

    pub fn center(self) -> Point {
        Point {
            x: (self.left + self.right) / 2,
            y: (self.top + self.bottom) / 2,
        }
    }

    #[cfg(test)]
    pub(crate) fn contains(self, point: Point) -> bool {
        (self.left..self.right).contains(&point.x) && (self.top..self.bottom).contains(&point.y)
    }

    /// Rectangle shrunk by `by` on every side.
    pub fn inset(self, by: i32) -> Rect {
        Rect {
            left: self.left + by,
            top: self.top + by,
            right: self.right - by,
            bottom: self.bottom - by,
        }
    }

    /// Same size, top-left corner at `left`, `top`.
    pub fn at(self, left: i32, top: i32) -> Rect {
        Rect {
            left,
            top,
            right: left + self.width(),
            bottom: top + self.height(),
        }
    }

    /// Same size, moved from work area `from` to `to`. Keeps its offset from the top-left corner
    /// but stays inside `to` where it fits.
    pub fn moved_between(self, from: Rect, to: Rect) -> Rect {
        let left = to.left + self.left - from.left;
        let top = to.top + self.top - from.top;
        self.at(
            left.min(to.right - self.width()).max(to.left),
            top.min(to.bottom - self.height()).max(to.top),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rect_keeps_its_offset_and_stays_inside_the_new_area() {
        let first = Rect {
            left: 0,
            top: 0,
            right: 1200,
            bottom: 800,
        };
        let second = Rect {
            left: 1200,
            top: 0,
            right: 2000,
            bottom: 600,
        };
        let float = Rect {
            left: 100,
            top: 50,
            right: 400,
            bottom: 350,
        };
        assert_eq!(float.moved_between(first, second), float.at(1300, 50));
        let right_edge = float.at(1000, 600);
        assert_eq!(right_edge.moved_between(first, second), float.at(1700, 300));
    }
}
