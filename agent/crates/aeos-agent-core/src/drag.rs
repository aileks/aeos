//! Rectangle math for Super+drag. The agent feeds it screen coordinates from the mouse hook.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// The window corner nearest the pointer, which a resize drags.
pub fn nearest_corner(window: Rect, pointer: Point) -> Corner {
    let left = pointer.x < (window.left + window.right) / 2;
    let top = pointer.y < (window.top + window.bottom) / 2;
    match (left, top) {
        (true, true) => Corner::TopLeft,
        (false, true) => Corner::TopRight,
        (true, false) => Corner::BottomLeft,
        (false, false) => Corner::BottomRight,
    }
}

/// A window being moved: where it and the pointer were when the drag began.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drag {
    start: Rect,
    pointer: Point,
}

impl Drag {
    pub fn begin(start: Rect, pointer: Point) -> Self {
        Self { start, pointer }
    }

    /// The window's rectangle with the pointer at `pointer`.
    pub fn rect_at(&self, pointer: Point) -> Rect {
        let dx = pointer.x - self.pointer.x;
        let dy = pointer.y - self.pointer.y;
        Rect {
            left: self.start.left + dx,
            top: self.start.top + dy,
            right: self.start.right + dx,
            bottom: self.start.bottom + dy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rect = Rect {
        left: 100,
        top: 100,
        right: 500,
        bottom: 400,
    };

    #[test]
    fn move_keeps_the_size() {
        let drag = Drag::begin(WINDOW, Point { x: 200, y: 200 });
        let moved = drag.rect_at(Point { x: 250, y: 150 });
        assert_eq!(
            moved,
            Rect {
                left: 150,
                top: 50,
                right: 550,
                bottom: 350
            }
        );
    }

    #[test]
    fn resize_takes_the_nearest_corner() {
        assert_eq!(
            nearest_corner(WINDOW, Point { x: 150, y: 150 }),
            Corner::TopLeft
        );
        assert_eq!(
            nearest_corner(WINDOW, Point { x: 450, y: 150 }),
            Corner::TopRight
        );
        assert_eq!(
            nearest_corner(WINDOW, Point { x: 150, y: 350 }),
            Corner::BottomLeft
        );
        assert_eq!(
            nearest_corner(WINDOW, Point { x: 450, y: 350 }),
            Corner::BottomRight
        );
    }
}
