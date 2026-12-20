//! Tiling layouts as geometry: work area in, one rectangle per tile out. The gap surrounds every
//! tile, so tiles keep it from each other and from the work area's edges. Float places nothing, so
//! windows stay where the user puts them.

use crate::{
    geometry::Rect,
    keys::Order,
    workspaces::{RATIO_MAX, RATIO_MIN},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Layout {
    /// Main window on the left, the others stacked on the right.
    #[default]
    MainStack,
    /// Each window splits what the previous ones left, alternating sideways and downward.
    Bsp,
    /// Every tile fills the work area. The focused one is on top.
    Monocle,
    /// Columns from left to right, equal until resized.
    Columns,
    /// No tiling. Windows stay where the user or app puts them.
    Float,
}

/// waku layouts Aeos doesn't offer. A saved one reads as main and stack.
pub const RETIRED: [&str; 4] = ["mainStackTop", "centerMain", "rows", "grid"];

impl Layout {
    /// Order Mod+[ and Mod+] step through.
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

    /// Layout a saved name means, and whether the name is a retired layout.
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

    /// Whether the user can resize this layout's tiles.
    pub fn resizes(self) -> bool {
        matches!(self, Layout::MainStack | Layout::Bsp | Layout::Columns)
    }
}

/// Share every BSP split starts with, the first one included.
pub const BSP_SHARE: f64 = 0.5;

/// Sizes the user set. `ratio` is the main tile's share of the width in Main + Stack and BSP. Each
/// tile has one size, None for the default: its weight in Columns and in the Main + Stack stack,
/// and its share of the BSP split it takes the first part of. The first BSP split uses `ratio`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sizes {
    pub ratio: f64,
    pub tiles: Vec<Option<f64>>,
}

#[cfg(test)]
impl Sizes {
    /// Default sizes for `count` tiles.
    fn new(count: usize, ratio: f64) -> Self {
        Self {
            ratio,
            tiles: vec![None; count],
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Axis {
    Width,
    Height,
}

impl Axis {
    fn start(self, rect: Rect) -> i32 {
        match self {
            Axis::Width => rect.left,
            Axis::Height => rect.top,
        }
    }

    fn end(self, rect: Rect) -> i32 {
        match self {
            Axis::Width => rect.right,
            Axis::Height => rect.bottom,
        }
    }

    fn length(self, rect: Rect) -> i32 {
        self.end(rect) - self.start(rect)
    }

    /// `rect` running from `start` to `end` along this axis.
    fn span(self, rect: Rect, start: i32, end: i32) -> Rect {
        match self {
            Axis::Width => Rect {
                left: start,
                right: end,
                ..rect
            },
            Axis::Height => Rect {
                top: start,
                bottom: end,
                ..rect
            },
        }
    }
}

/// Splits `rect` in two with `gap` between. The first part takes `share` of the space.
fn split(rect: Rect, axis: Axis, share: f64, gap: i32) -> (Rect, Rect) {
    let start = axis.start(rect);
    let first = (f64::from(axis.length(rect) - gap) * share).round() as i32;
    (
        axis.span(rect, start, start + first),
        axis.span(rect, start + first + gap, axis.end(rect)),
    )
}

/// The share of `area` that puts the second part's start at `boundary`, as `split` takes it.
fn share_at(area: Rect, axis: Axis, boundary: i32, gap: i32) -> f64 {
    let first = boundary - gap - axis.start(area);
    (f64::from(first) / f64::from(axis.length(area) - gap)).clamp(RATIO_MIN, RATIO_MAX)
}

fn weights(tiles: &[Option<f64>]) -> Vec<f64> {
    tiles.iter().map(|size| size.unwrap_or(1.0)).collect()
}

/// Divides `rect` into parts sized by `weights`, with `gap` between. Leftover pixels go to the
/// parts, so the last one ends exactly at the edge.
fn divide(rect: Rect, weights: &[f64], axis: Axis, gap: i32) -> Vec<Rect> {
    let start = axis.start(rect);
    let parts = weights.len() as i32;
    let total = f64::from(axis.length(rect) - gap * (parts - 1));
    let sum: f64 = weights.iter().sum();
    let mut reached = 0.0;
    let mut edges = vec![start];
    for (index, weight) in (1..).zip(weights) {
        reached += weight;
        edges.push(if index == parts {
            axis.end(rect) + gap
        } else {
            start + (total * reached / sum).round() as i32 + gap * index
        });
    }
    edges
        .windows(2)
        .map(|pair| axis.span(rect, pair[0], pair[1] - gap))
        .collect()
}

/// One BSP split: the area it divides, its direction, and the tile that takes the first part.
struct BspSplit {
    area: Rect,
    axis: Axis,
    first: Rect,
}

/// BSP's splits in tile order, and the last tile, which takes what they leave.
fn bsp(inner: Rect, gap: i32, sizes: &Sizes) -> (Vec<BspSplit>, Rect) {
    let mut rest = inner;
    let mut splits = Vec::new();
    for index in 0..sizes.tiles.len().saturating_sub(1) {
        let axis = if index % 2 == 0 {
            Axis::Width
        } else {
            Axis::Height
        };
        let share = match index {
            0 => sizes.ratio,
            _ => sizes.tiles[index].unwrap_or(BSP_SHARE),
        };
        let (first, second) = split(rest, axis, share, gap);
        splits.push(BspSplit {
            area: rest,
            axis,
            first,
        });
        rest = second;
    }
    (splits, rest)
}

/// One rectangle per tile in `sizes`, in tile order. Float returns none. A gap too large for the
/// area shrinks until every tile has room.
pub fn arrange(layout: Layout, area: Rect, gap: i32, sizes: &Sizes) -> Vec<Rect> {
    fitted(layout, area, gap, sizes).1
}

/// The gap halved as often as needed to give every tile a positive size, and the tiles with it.
fn fitted(layout: Layout, area: Rect, gap: i32, sizes: &Sizes) -> (i32, Vec<Rect>) {
    let mut gap = gap;
    loop {
        let rects = arrange_with_gap(layout, area, gap, sizes);
        if gap <= 0 || rects.iter().all(|r| r.width() > 0 && r.height() > 0) {
            return (gap, rects);
        }
        gap /= 2;
    }
}

fn arrange_with_gap(layout: Layout, area: Rect, gap: i32, sizes: &Sizes) -> Vec<Rect> {
    let count = sizes.tiles.len();
    let inner = area.inset(gap);
    match (layout, count) {
        (Layout::Float, _) | (_, 0) => vec![],
        (Layout::Monocle, _) | (_, 1) => vec![inner; count],
        (Layout::MainStack, _) => {
            let (main, stack) = split(inner, Axis::Width, sizes.ratio, gap);
            let stack_weights = weights(&sizes.tiles[1..]);
            std::iter::once(main)
                .chain(divide(stack, &stack_weights, Axis::Height, gap))
                .collect()
        }
        (Layout::Columns, _) => divide(inner, &weights(&sizes.tiles), Axis::Width, gap),
        (Layout::Bsp, _) => {
            let (splits, last) = bsp(inner, gap, sizes);
            splits
                .iter()
                .map(|split| split.first)
                .chain(std::iter::once(last))
                .collect()
        }
    }
}

/// Sizes after the user dragged tile `index` from `from` to `to`. A dragged edge between two tiles
/// moves that boundary. Edges on the work area's border change nothing. None when no boundary
/// moved.
pub fn resize(
    layout: Layout,
    area: Rect,
    gap: i32,
    sizes: &Sizes,
    index: usize,
    from: Rect,
    to: Rect,
) -> Option<Sizes> {
    let count = sizes.tiles.len();
    if !layout.resizes() || count < 2 || index >= count {
        return None;
    }
    // The gap the tiles were placed with.
    let gap = fitted(layout, area, gap, sizes).0;
    let inner = area.inset(gap);
    let start_moved = |axis: Axis| axis.start(from) != axis.start(to);
    let end_moved = |axis: Axis| axis.end(from) != axis.end(to);
    let mut new = sizes.clone();
    let mut changed = false;
    match layout {
        Layout::MainStack => {
            if index == 0 && end_moved(Axis::Width) {
                new.ratio = share_at(inner, Axis::Width, to.right + gap, gap);
                changed = true;
            }
            if index > 0 && start_moved(Axis::Width) {
                new.ratio = share_at(inner, Axis::Width, to.left, gap);
                changed = true;
            }
            if index > 0 {
                let rects = arrange(layout, area, gap, sizes);
                changed |= move_between(
                    &rects[1..],
                    &mut new.tiles[1..],
                    Axis::Height,
                    index - 1,
                    from,
                    to,
                    gap,
                );
            }
        }
        Layout::Columns => {
            let rects = arrange(layout, area, gap, sizes);
            changed = move_between(&rects, &mut new.tiles, Axis::Width, index, from, to, gap);
        }
        Layout::Bsp => {
            let (splits, _) = bsp(inner, gap, sizes);
            let mut set = |split: usize, boundary: i32| {
                let BspSplit { area, axis, .. } = splits[split];
                let share = share_at(area, axis, boundary, gap);
                match split {
                    0 => new.ratio = share,
                    _ => new.tiles[split] = Some(share),
                }
                changed = true;
            };
            // A tile's right or bottom edge is its own split. Its left or top edge is the last
            // earlier split in that direction.
            if let Some(own) = splits.get(index)
                && end_moved(own.axis)
            {
                set(index, own.axis.end(to) + gap);
            }
            for axis in [Axis::Width, Axis::Height] {
                if start_moved(axis)
                    && let Some(earlier) = (0..index).rev().find(|&k| splits[k].axis == axis)
                {
                    set(earlier, axis.start(to));
                }
            }
        }
        Layout::Monocle | Layout::Float => {}
    }
    changed.then_some(new)
}

/// Moves the boundaries beside tile `index` in a row or column of weighted tiles to the dragged
/// edges. Returns whether any moved.
fn move_between(
    rects: &[Rect],
    tiles: &mut [Option<f64>],
    axis: Axis,
    index: usize,
    from: Rect,
    to: Rect,
    gap: i32,
) -> bool {
    let mut weights = weights(tiles);
    let mut changed = false;
    if index > 0 && axis.start(from) != axis.start(to) {
        trade(rects, &mut weights, axis, index, axis.start(to), gap);
        changed = true;
    }
    if index + 1 < rects.len() && axis.end(from) != axis.end(to) {
        trade(
            rects,
            &mut weights,
            axis,
            index + 1,
            axis.end(to) + gap,
            gap,
        );
        changed = true;
    }
    if changed {
        for (tile, weight) in tiles.iter_mut().zip(weights) {
            *tile = Some(weight);
        }
    }
    changed
}

/// Puts the start of tile `second` at `boundary`, trading weight with the tile before it.
fn trade(rects: &[Rect], weights: &mut [f64], axis: Axis, second: usize, boundary: i32, gap: i32) {
    let first = second - 1;
    let pair = axis.span(
        rects[first],
        axis.start(rects[first]),
        axis.end(rects[second]),
    );
    let share = share_at(pair, axis, boundary, gap);
    let total = weights[first] + weights[second];
    weights[first] = total * share;
    weights[second] = total * (1.0 - share);
}

/// Column weights after the column at `index` grows or shrinks by `delta` of the width. The
/// others keep their proportions.
pub fn grow_column(tiles: &[Option<f64>], index: usize, delta: f64) -> Vec<Option<f64>> {
    let weights = weights(tiles);
    if weights.len() < 2 || index >= weights.len() {
        return tiles.to_vec();
    }
    let sum: f64 = weights.iter().sum();
    let share = weights[index] / sum;
    let grown = (share + delta).clamp(RATIO_MIN.min(share), RATIO_MAX.max(share));
    let rest = (1.0 - grown) / (1.0 - share);
    (0..weights.len())
        .map(|i| {
            Some(if i == index {
                grown * sum
            } else {
                weights[i] * rest
            })
        })
        .collect()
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
            assert_eq!(
                arrange(layout, AREA, 8, &Sizes::new(1, 0.5)),
                [rect(8, 38, 992, 822)]
            );
        }
        assert!(arrange(Layout::MainStack, AREA, 8, &Sizes::new(0, 0.5)).is_empty());
    }

    #[test]
    fn a_large_gap_shrinks_so_every_tile_has_room() {
        let area = rect(0, 0, 1200, 800);
        for layout in Layout::CYCLE.into_iter().filter(|&l| l != Layout::Float) {
            for count in 1..=12 {
                for tile in arrange(layout, area, 200, &Sizes::new(count, 0.5)) {
                    assert!(
                        tile.width() > 0 && tile.height() > 0,
                        "{layout:?} with {count} tiles: {tile:?}"
                    );
                }
            }
        }
        // A gap that fits stays as set.
        assert_eq!(
            arrange(Layout::MainStack, area, 200, &Sizes::new(2, 0.5))[0],
            rect(200, 200, 500, 600)
        );
    }

    #[test]
    fn main_and_stack_split_by_the_ratio() {
        assert_eq!(
            arrange(Layout::MainStack, AREA, 8, &Sizes::new(3, 0.5)),
            [
                rect(8, 38, 496, 822),
                rect(504, 38, 992, 426),
                rect(504, 434, 992, 822)
            ]
        );
        let wide = arrange(Layout::MainStack, AREA, 8, &Sizes::new(2, 0.75));
        assert_eq!(wide[0].right, 8 + 732);
    }

    #[test]
    fn columns_share_the_width_and_reach_the_edge() {
        let tiles = arrange(Layout::Columns, AREA, 8, &Sizes::new(3, 0.5));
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
            arrange(Layout::Bsp, AREA, 8, &Sizes::new(4, 0.5)),
            [
                rect(8, 38, 496, 822),
                rect(504, 38, 992, 426),
                rect(504, 434, 744, 822),
                rect(752, 434, 992, 822)
            ]
        );
    }

    /// Drags tile `index` so `edge` moves to `to`, then arranges with the new sizes.
    fn drag(
        layout: Layout,
        count: usize,
        index: usize,
        edge: fn(&mut Rect) -> &mut i32,
        to: i32,
    ) -> Option<Vec<Rect>> {
        let sizes = Sizes::new(count, 0.5);
        let from = arrange(layout, AREA, 8, &sizes)[index];
        let mut moved = from;
        *edge(&mut moved) = to;
        let resized = resize(layout, AREA, 8, &sizes, index, from, moved)?;
        Some(arrange(layout, AREA, 8, &resized))
    }

    #[test]
    fn dragging_a_column_edge_moves_only_its_neighbor() {
        let before = arrange(Layout::Columns, AREA, 8, &Sizes::new(3, 0.5));
        let after = drag(Layout::Columns, 3, 1, |r| &mut r.left, 438).unwrap();
        assert_eq!((after[0].right, after[1].left), (430, 438));
        assert_eq!(after[2], before[2]);
        assert_eq!(drag(Layout::Columns, 3, 2, |r| &mut r.right, 900), None);
    }

    #[test]
    fn dragging_a_stack_edge_moves_the_tile_beside_it() {
        let after = drag(Layout::MainStack, 3, 2, |r| &mut r.top, 534).unwrap();
        assert_eq!((after[1].bottom, after[2].top), (526, 534));
        assert_eq!(after[0], rect(8, 38, 496, 822));
        let wider = drag(Layout::MainStack, 3, 1, |r| &mut r.left, 604).unwrap();
        assert_eq!(wider[0].right, 596);
    }

    #[test]
    fn dragging_a_bsp_edge_moves_the_split_it_sits_on() {
        let sideways = drag(Layout::Bsp, 4, 3, |r| &mut r.left, 652).unwrap();
        assert_eq!((sideways[2].right, sideways[3].left), (644, 652));
        assert_eq!(sideways[1], rect(504, 38, 992, 426));
        let downward = drag(Layout::Bsp, 4, 3, |r| &mut r.top, 534).unwrap();
        assert_eq!((downward[1].bottom, downward[3].top), (526, 534));
        assert_eq!(downward[0], rect(8, 38, 496, 822));
    }

    #[test]
    fn growing_a_column_keeps_the_others_in_proportion() {
        let grown = grow_column(&[None, None, Some(2.0)], 0, 0.05);
        let weights: Vec<f64> = grown.into_iter().flatten().collect();
        assert!((weights.iter().sum::<f64>() - 4.0).abs() < 1e-9);
        assert!((weights[0] / 4.0 - 0.3).abs() < 1e-9);
        assert!((weights[2] / weights[1] - 2.0).abs() < 1e-9);
    }

    #[test]
    fn monocle_stacks_every_tile_on_the_area() {
        assert_eq!(
            arrange(Layout::Monocle, AREA, 0, &Sizes::new(3, 0.5)),
            [AREA; 3]
        );
    }

    #[test]
    fn float_places_no_tiles() {
        assert!(arrange(Layout::Float, AREA, 8, &Sizes::new(3, 0.5)).is_empty());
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
