//! The tiling layouts as geometry: a work area in, one rectangle per tile out. The gap
//! surrounds every tile, so tiles keep it from each other and from the edges of the work area.
//! The float layout places nothing, so windows stay where the user puts them.

use crate::{geometry::Rect, keys::Order};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Layout {
    /// The main window on the left, the others stacked on the right.
    #[default]
    MainStack,
    /// Each window splits what the previous ones left, alternating sideways and downward.
    Bsp,
    /// Every tile fills the work area, and the focused one is on top.
    Monocle,
    /// Equal columns from left to right.
    Columns,
    /// No tiling: windows stay where the user or the app puts them.
    Float,
}

/// waku layouts that Aeos doesn't offer. A saved one reads as main and stack.
pub const RETIRED: [&str; 4] = ["mainStackTop", "centerMain", "rows", "grid"];

impl Layout {
    /// The order Mod+[ and Mod+] step through.
    const CYCLE: [Layout; 5] = [
        Layout::MainStack,
        Layout::Bsp,
        Layout::Monocle,
        Layout::Columns,
        Layout::Float,
    ];

    pub fn step(self, order: Order) -> Layout {
        let index = Self::CYCLE.iter().position(|&l| l == self).unwrap_or(0);
        let offset = match order {
            Order::Next => 1,
            Order::Previous => Self::CYCLE.len() - 1,
        };
        Self::CYCLE[(index + offset) % Self::CYCLE.len()]
    }

    /// The layout a saved name means, and whether the name is a retired layout.
    pub fn from_setting(name: &str) -> Option<(Layout, bool)> {
        if RETIRED.contains(&name) {
            return Some((Layout::MainStack, true));
        }
        let layout = match name {
            "mainStack" => Layout::MainStack,
            "bsp" => Layout::Bsp,
            "monocle" => Layout::Monocle,
            "columns" => Layout::Columns,
            "float" => Layout::Float,
            _ => return None,
        };
        Some((layout, false))
    }

    /// Whether the ratio and resizing change this layout.
    pub fn resizes(self) -> bool {
        matches!(self, Layout::MainStack | Layout::Bsp)
    }
}

#[derive(Clone, Copy)]
enum Axis {
    Width,
    Height,
}

/// Splits `rect` into two parts with `gap` between them. The first takes `share` of the space.
fn split(rect: Rect, axis: Axis, share: f64, gap: i32) -> (Rect, Rect) {
    match axis {
        Axis::Width => {
            let first = ((rect.width() - gap) as f64 * share).round() as i32;
            (
                Rect {
                    right: rect.left + first,
                    ..rect
                },
                Rect {
                    left: rect.left + first + gap,
                    ..rect
                },
            )
        }
        Axis::Height => {
            let first = ((rect.height() - gap) as f64 * share).round() as i32;
            (
                Rect {
                    bottom: rect.top + first,
                    ..rect
                },
                Rect {
                    top: rect.top + first + gap,
                    ..rect
                },
            )
        }
    }
}

/// Divides `rect` into `count` equal parts with `gap` between them. Leftover pixels go to
/// different parts, so the parts end exactly at the edge.
fn divide(rect: Rect, count: usize, axis: Axis, gap: i32) -> Vec<Rect> {
    let (start, length) = match axis {
        Axis::Width => (rect.left, rect.width()),
        Axis::Height => (rect.top, rect.height()),
    };
    let parts = count as i64;
    let total = i64::from(length) - i64::from(gap) * (parts - 1);
    let edge = |index: i64| start + (total * index / parts) as i32 + gap * index as i32;
    (0..parts)
        .map(|index| {
            let (from, to) = (edge(index), edge(index + 1) - gap);
            match axis {
                Axis::Width => Rect {
                    left: from,
                    right: to,
                    ..rect
                },
                Axis::Height => Rect {
                    top: from,
                    bottom: to,
                    ..rect
                },
            }
        })
        .collect()
}

/// One rectangle per tile, in tile order. `ratio` is the first window's share of the width in
/// main and stack and BSP. The float layout returns none.
pub fn arrange(layout: Layout, area: Rect, count: usize, gap: i32, ratio: f64) -> Vec<Rect> {
    let inner = area.inset(gap);
    match (layout, count) {
        (Layout::Float, _) | (_, 0) => vec![],
        (Layout::Monocle, _) | (_, 1) => vec![inner; count],
        (Layout::MainStack, _) => {
            let (main, stack) = split(inner, Axis::Width, ratio, gap);
            std::iter::once(main)
                .chain(divide(stack, count - 1, Axis::Height, gap))
                .collect()
        }
        (Layout::Columns, _) => divide(inner, count, Axis::Width, gap),
        (Layout::Bsp, _) => {
            let mut rest = inner;
            let mut tiles = Vec::with_capacity(count);
            for index in 0..count - 1 {
                let axis = if index % 2 == 0 {
                    Axis::Width
                } else {
                    Axis::Height
                };
                let share = if index == 0 { ratio } else { 0.5 };
                let (first, second) = split(rest, axis, share, gap);
                tiles.push(first);
                rest = second;
            }
            tiles.push(rest);
            tiles
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        left: 0,
        top: 30,
        right: 1000,
        bottom: 830,
    };

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn one_window_fills_the_area_inside_the_gap() {
        for layout in Layout::CYCLE.into_iter().filter(|&l| l != Layout::Float) {
            assert_eq!(arrange(layout, AREA, 1, 8, 0.5), [rect(8, 38, 992, 822)]);
        }
        assert!(arrange(Layout::MainStack, AREA, 0, 8, 0.5).is_empty());
    }

    #[test]
    fn main_and_stack_split_by_the_ratio() {
        assert_eq!(
            arrange(Layout::MainStack, AREA, 3, 8, 0.5),
            [
                rect(8, 38, 496, 822),
                rect(504, 38, 992, 426),
                rect(504, 434, 992, 822)
            ]
        );
        let wide = arrange(Layout::MainStack, AREA, 2, 8, 0.75);
        assert_eq!(wide[0].right, 8 + 732);
    }

    #[test]
    fn columns_share_the_width_and_reach_the_edge() {
        let tiles = arrange(Layout::Columns, AREA, 3, 8, 0.5);
        assert_eq!(tiles[0].left, 8);
        assert_eq!(tiles[2].right, 992);
        for pair in tiles.windows(2) {
            assert_eq!(pair[1].left - pair[0].right, 8);
            assert!((pair[0].width() - pair[1].width()).abs() <= 1);
        }
    }

    #[test]
    fn bsp_alternates_sideways_and_downward() {
        assert_eq!(
            arrange(Layout::Bsp, AREA, 4, 8, 0.5),
            [
                rect(8, 38, 496, 822),
                rect(504, 38, 992, 426),
                rect(504, 434, 744, 822),
                rect(752, 434, 992, 822)
            ]
        );
    }

    #[test]
    fn monocle_stacks_every_tile_on_the_area() {
        assert_eq!(arrange(Layout::Monocle, AREA, 3, 0, 0.5), [AREA; 3]);
    }

    #[test]
    fn float_places_no_tiles() {
        assert!(arrange(Layout::Float, AREA, 3, 8, 0.5).is_empty());
    }

    #[test]
    fn retired_layouts_read_as_main_and_stack() {
        for name in RETIRED {
            assert_eq!(Layout::from_setting(name), Some((Layout::MainStack, true)));
        }
        assert_eq!(Layout::from_setting("bsp"), Some((Layout::Bsp, false)));
        assert_eq!(Layout::from_setting("spiral"), None);
        assert_eq!(Layout::Columns.step(Order::Next), Layout::Float);
        assert_eq!(Layout::Float.step(Order::Next), Layout::MainStack);
        assert_eq!(Layout::MainStack.step(Order::Previous), Layout::Float);
    }
}
