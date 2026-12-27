//! BSP divides the work area in two, and either part can be divided again. Splits turn the way
//! bspwm's `alternate` scheme turns them, so sizes never decide the direction of a new split.

use crate::{
    geometry::Rect,
    keys::Direction,
    layout::{Axis, fitted, share_at, split},
    workspaces::{RATIO_MAX, RATIO_MIN, WindowId, distance},
};
use serde::{Deserialize, Serialize};

const EVEN: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
enum Node {
    Window(WindowId),
    Split { axis: Axis, share: f64 },
}

/// A workspace's splits as a list, each one followed by its first part and then its second.
/// The saved file stays flat this way, however many windows are open.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tree(Vec<Node>);

/// A split around a node, by its place in the list of live nodes.
#[derive(Clone, Copy)]
struct Parent {
    place: usize,
    /// Whether the node is in the second part.
    second: bool,
}

/// What moving a window in a direction means for its workspace.
#[derive(Debug, PartialEq)]
pub enum Step {
    Swap(WindowId),
    /// The tree changed.
    Rearranged,
    /// The window already fills that side.
    Edge,
}

impl Tree {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Windows from the first part to the second, so left to right and top to bottom.
    pub fn windows(&self) -> impl Iterator<Item = WindowId> {
        self.0.iter().filter_map(|node| match *node {
            Node::Window(id) => Some(id),
            Node::Split { .. } => None,
        })
    }

    /// Nodes left when only `keep` windows take space. A split with one part left goes away.
    fn live(&self, keep: impl Fn(WindowId) -> bool) -> Vec<usize> {
        let mut live: Vec<usize> = (0..self.0.len()).collect();
        while let Some(place) = live
            .iter()
            .position(|&node| matches!(self.0[node], Node::Window(id) if !keep(id)))
        {
            let parent = self.parents(&live, place).pop();
            live.remove(place);
            if let Some(parent) = parent {
                live.remove(parent.place);
            }
        }
        live
    }

    /// Splits around a node, outermost first.
    fn parents(&self, live: &[usize], place: usize) -> Vec<Parent> {
        let mut open: Vec<Parent> = vec![];
        for (at, &node) in live[..place].iter().enumerate() {
            if let Node::Split { .. } = self.0[node] {
                open.push(Parent {
                    place: at,
                    second: false,
                });
                continue;
            }
            while open.pop_if(|split| split.second).is_some() {}
            if let Some(split) = open.last_mut() {
                split.second = true;
            }
        }
        open
    }

    /// The area each live node covers.
    fn areas(&self, live: &[usize], area: Rect, gap: i32) -> Vec<Rect> {
        let mut waiting = vec![area];
        live.iter()
            .map(|&node| {
                let area = waiting.pop().unwrap_or(area);
                if let Node::Split { axis, share } = self.0[node] {
                    let (first, second) = split(area, axis, share, gap);
                    waiting.extend([second, first]);
                }
                area
            })
            .collect()
    }

    /// Where the part that starts at a place ends.
    fn end(&self, live: &[usize], start: usize) -> usize {
        let mut missing = 1;
        let mut end = start;
        while missing > 0 {
            match self.0[live[end]] {
                Node::Window(_) => missing -= 1,
                Node::Split { .. } => missing += 1,
            }
            end += 1;
        }
        end
    }

    fn axis(&self, node: usize) -> Option<Axis> {
        match self.0[node] {
            Node::Split { axis, .. } => Some(axis),
            Node::Window(_) => None,
        }
    }

    fn splits(&self, node: usize, along: Axis) -> bool {
        self.axis(node) == Some(along)
    }

    /// The way a split inside `parent` divides its area. The outermost one follows the work area.
    fn axis_inside(&self, parent: Option<usize>, area: Rect) -> Axis {
        parent
            .and_then(|node| self.axis(node))
            .map_or_else(|| Axis::longer(area), Axis::other)
    }

    fn place(&self, live: &[usize], id: WindowId) -> Option<usize> {
        live.iter()
            .position(|&node| self.0[node] == Node::Window(id))
    }

    /// Splits the tile of `beside`, or the last one, across the split around it. The new window
    /// takes the right or bottom part. Like bspwm, this ignores minimized windows, and restoring one
    /// turns nothing.
    pub fn insert(
        &mut self,
        id: WindowId,
        beside: Option<WindowId>,
        area: Rect,
        keep: impl Fn(WindowId) -> bool,
    ) {
        let Some(beside) = beside.or_else(|| self.windows().last()) else {
            self.0.push(Node::Window(id));
            return;
        };
        let live = self.live(|other| other == beside || keep(other));
        let Some(place) = self.place(&live, beside) else {
            return;
        };
        let parent = self.parents(&live, place).pop();
        let axis = self.axis_inside(parent.map(|split| live[split.place]), area);
        let node = live[place];
        self.0.insert(node, Node::Split { axis, share: EVEN });
        self.0.insert(node + 2, Node::Window(id));
    }

    /// Closes a tile. The other part of its split takes its space and turns if it would divide that
    /// space the same way as the split around it.
    pub fn remove(&mut self, id: WindowId, area: Rect) {
        let all: Vec<usize> = (0..self.0.len()).collect();
        let Some(place) = self.place(&all, id) else {
            return;
        };
        let mut parents = self.parents(&all, place);
        let shared = parents.pop();
        let axis = self.axis_inside(parents.pop().map(|split| split.place), area);
        self.retain(|other| other != id);
        let Some(shared) = shared else {
            return;
        };
        if self.splits(shared.place, axis.other()) {
            let part = self.part(shared.place);
            for node in &mut self.0[part] {
                if let Node::Split { axis, .. } = node {
                    *axis = axis.other();
                }
            }
        }
    }

    fn retain(&mut self, keep: impl Fn(WindowId) -> bool) {
        self.0 = self
            .live(keep)
            .into_iter()
            .map(|node| self.0[node])
            .collect();
    }

    pub fn swap(&mut self, a: WindowId, b: WindowId) {
        for node in &mut self.0 {
            match node {
                Node::Window(id) if *id == a => *id = b,
                Node::Window(id) if *id == b => *id = a,
                _ => {}
            }
        }
    }

    /// Moves a window one step. A window that fills its side trades places with whatever fills the
    /// side next to it. One that shares its side swaps with the nearest window across. With nothing
    /// that way, it leaves the split it shares and fills that side, like i3's `move`.
    pub fn step(
        &mut self,
        id: WindowId,
        direction: Direction,
        area: Rect,
        keep: impl Fn(WindowId) -> bool,
    ) -> Step {
        let axis = match direction {
            Direction::Left | Direction::Right => Axis::Width,
            Direction::Up | Direction::Down => Axis::Height,
        };
        let forward = matches!(direction, Direction::Right | Direction::Down);
        let live = self.live(keep);
        let Some(place) = self.place(&live, id) else {
            return Step::Edge;
        };
        let parents = self.parents(&live, place);
        let along = |parent: &Parent| self.splits(live[parent.place], axis);
        let Some(across) = parents
            .iter()
            .rposition(|parent| along(parent) && parent.second != forward)
        else {
            let Some(shared) = parents.iter().rfind(|parent| !along(parent)) else {
                return Step::Edge;
            };
            let start = live[shared.place];
            self.pull_out(start, id, axis, forward);
            return Step::Rearranged;
        };
        let first = parents[across].place + 1;
        let second = self.end(&live, first);
        let mut other = if forward { second } else { first };
        if !parents[across..].iter().all(along) {
            let areas = self.areas(&live, area, 0);
            let from = areas[place].center();
            let nearest = (other..self.end(&live, other))
                .filter_map(|at| match self.0[live[at]] {
                    Node::Window(id) => Some((distance(from, areas[at].center(), direction)?, id)),
                    Node::Split { .. } => None,
                })
                .min();
            return nearest.map_or(Step::Edge, |(_, id)| Step::Swap(id));
        }
        while self.splits(live[other], axis) {
            other = if forward {
                other + 1
            } else {
                self.end(&live, other + 1)
            };
        }
        if let Node::Window(id) = self.0[live[other]] {
            return Step::Swap(id);
        }
        self.trade(live[place], live[other]);
        Step::Rearranged
    }

    fn part(&self, start: usize) -> std::ops::Range<usize> {
        let all: Vec<usize> = (0..self.0.len()).collect();
        start..self.end(&all, start)
    }

    /// Exchanges a window with a part that doesn't contain it. The splits around them stay put.
    fn trade(&mut self, window: usize, start: usize) {
        let part = self.part(start);
        let nodes = self.0[part.clone()].to_vec();
        let window_node = self.0[window];
        // The later one goes first, so the earlier one's place stays right.
        if window < start {
            self.0.splice(part, [window_node]);
            self.0.splice(window..=window, nodes);
        } else {
            self.0.splice(window..=window, nodes);
            self.0.splice(part, [window_node]);
        }
    }

    /// Takes a window out of a part and gives it one side of that part's area.
    fn pull_out(&mut self, start: usize, id: WindowId, axis: Axis, forward: bool) {
        let part = self.part(start);
        let mut rest = Tree(self.0[part.clone()].to_vec());
        rest.retain(|other| other != id);
        let mut nodes = vec![Node::Split { axis, share: EVEN }];
        if forward {
            nodes.extend(rest.0);
            nodes.push(Node::Window(id));
        } else {
            nodes.push(Node::Window(id));
            nodes.extend(rest.0);
        }
        self.0.splice(part, nodes);
    }

    pub fn even_out(&mut self) {
        for node in &mut self.0 {
            if let Node::Split { share, .. } = node {
                *share = EVEN;
            }
        }
    }

    /// Empties a saved tree that isn't one or that repeats a window, and repairs its shares.
    pub fn repair(&mut self) {
        let mut seen = std::collections::BTreeSet::new();
        let mut missing = 1usize;
        let is_tree = self.0.iter().all(|node| {
            let expected = missing > 0;
            match *node {
                Node::Window(id) => {
                    missing = missing.saturating_sub(1);
                    expected && seen.insert(id)
                }
                Node::Split { .. } => {
                    missing += 1;
                    expected
                }
            }
        });
        if !is_tree || missing > 0 {
            self.0.clear();
        }
        for node in &mut self.0 {
            if let Node::Split { share, .. } = node {
                *share = share.clamp(RATIO_MIN, RATIO_MAX);
            }
        }
    }

    pub fn arrange(
        &self,
        area: Rect,
        gap: i32,
        keep: impl Fn(WindowId) -> bool,
    ) -> Vec<(WindowId, Rect)> {
        let live = self.live(keep);
        let tiles = |gap| {
            let areas = self.areas(&live, area.inset(gap), gap);
            live.iter()
                .zip(areas)
                .filter(|&(&node, _)| matches!(self.0[node], Node::Window(_)))
                .map(|(_, area)| area)
                .collect::<Vec<_>>()
        };
        let windows = live.iter().filter_map(|&node| match self.0[node] {
            Node::Window(id) => Some(id),
            Node::Split { .. } => None,
        });
        windows.zip(fitted(gap, tiles).1).collect()
    }

    fn set_share(&mut self, node: usize, new: f64) {
        if let Node::Split { share, .. } = &mut self.0[node] {
            *share = new.clamp(RATIO_MIN, RATIO_MAX);
        }
    }

    /// Moves the splits a tile's dragged edges sit on. Returns false if no split moved.
    pub fn resize(
        &mut self,
        area: Rect,
        gap: i32,
        keep: impl Fn(WindowId) -> bool,
        id: WindowId,
        from: Rect,
        to: Rect,
    ) -> bool {
        let live = self.live(keep);
        let Some(place) = self.place(&live, id) else {
            return false;
        };
        let gap = fitted(gap, |gap| self.areas(&live, area.inset(gap), gap)).0;
        let areas = self.areas(&live, area.inset(gap), gap);
        let parents = self.parents(&live, place);
        let mut moved = false;
        for axis in [Axis::Width, Axis::Height] {
            // A tile's left or top edge is a split it is the second part of.
            for (second, was, boundary) in [
                (true, axis.start(from), axis.start(to)),
                (false, axis.end(from) + gap, axis.end(to) + gap),
            ] {
                if was == boundary {
                    continue;
                }
                let split = parents.iter().rev().find(|parent| {
                    parent.second == second
                        && matches!(self.0[live[parent.place]], Node::Split { axis: a, .. } if a == axis)
                });
                if let Some(split) = split {
                    let share = share_at(areas[split.place], axis, boundary, gap);
                    self.set_share(live[split.place], share);
                    moved = true;
                }
            }
        }
        moved
    }

    /// Grows a tile by a share of its split, or shrinks it if `delta` is negative.
    pub fn grow(&mut self, id: WindowId, delta: f64, keep: impl Fn(WindowId) -> bool) {
        let live = self.live(keep);
        let Some(parent) = self
            .place(&live, id)
            .and_then(|place| self.parents(&live, place).pop())
        else {
            return;
        };
        let node = live[parent.place];
        if let Node::Split { share, .. } = self.0[node] {
            self.set_share(
                node,
                if parent.second {
                    share - delta
                } else {
                    share + delta
                },
            );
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

    fn all(_: WindowId) -> bool {
        true
    }

    /// Opens windows in order, each beside the one named with it.
    fn tree(opened: &[(WindowId, WindowId)]) -> Tree {
        let mut tree = Tree::default();
        for &(id, beside) in opened {
            tree.insert(id, (!tree.is_empty()).then_some(beside), AREA, all);
        }
        tree
    }

    fn tile(tree: &Tree, id: WindowId) -> Rect {
        let tiles = tree.arrange(AREA, 8, all);
        tiles.into_iter().find(|&(tile, _)| tile == id).unwrap().1
    }

    /// Two tiles on the left and two on the right.
    fn grid() -> Tree {
        tree(&[(1, 0), (2, 1), (3, 1), (4, 2)])
    }

    #[test]
    fn a_new_window_splits_across_the_split_it_opens_in() {
        assert_eq!(
            grid().arrange(AREA, 8, all),
            [
                (1, rect(8, 38, 496, 426)),
                (3, rect(8, 434, 496, 822)),
                (2, rect(504, 38, 992, 426)),
                (4, rect(504, 434, 992, 822)),
            ]
        );
        let first = tree(&[(1, 0), (2, 1), (3, 1), (4, 1)]);
        assert_eq!(tile(&first, 1), rect(8, 38, 248, 426));
        assert_eq!(tile(&first, 2), rect(504, 38, 992, 822));
    }

    #[test]
    fn a_closed_window_gives_its_space_to_the_other_part_of_its_split() {
        let mut tree = grid();
        tree.remove(1, AREA);
        assert_eq!(tile(&tree, 3), rect(8, 38, 496, 822));
        assert_eq!(tile(&tree, 2), rect(504, 38, 992, 426));
        tree.remove(3, AREA);
        assert_eq!(tile(&tree, 2), rect(8, 38, 496, 822));
        assert_eq!(tile(&tree, 4), rect(504, 38, 992, 822));
        tree.remove(2, AREA);
        tree.remove(4, AREA);
        assert!(tree.is_empty());
    }

    #[test]
    fn resized_tiles_still_split_across_the_split_around_them() {
        for share in [RATIO_MIN, 0.3, 0.7, RATIO_MAX] {
            let mut tree = tree(&[(1, 0), (2, 1)]);
            tree.set_share(0, share);
            for id in 3..=8 {
                tree.insert(id, Some(id - 1), AREA, all);
                tree.set_share(tree.0.len() - 3, share);
            }
            let axes: Vec<_> = (0..tree.0.len())
                .filter_map(|node| tree.axis(node))
                .collect();
            assert!(
                axes.windows(2).all(|pair| pair[0] != pair[1]),
                "{share}: {axes:?}"
            );
        }
    }

    #[test]
    fn closing_a_window_never_leaves_columns() {
        // 1 | (2 / (3 | (4 / 5)))
        let mut tree = tree(&[(1, 0), (2, 1), (3, 2), (4, 3), (5, 4)]);
        tree.remove(2, AREA);
        assert_eq!(tile(&tree, 3), rect(504, 38, 992, 426));
        assert_eq!(tile(&tree, 4), rect(504, 434, 744, 822));
        assert_eq!(tile(&tree, 5), rect(752, 434, 992, 822));
    }

    #[test]
    fn a_minimized_window_returns_to_its_tile() {
        let tree = grid();
        let without = tree.arrange(AREA, 8, |id| id != 4);
        assert_eq!(without[2], (2, rect(504, 38, 992, 822)));
        assert_eq!(tile(&tree, 4), rect(504, 434, 992, 822));
    }

    #[test]
    fn a_new_window_ignores_minimized_ones_as_in_bspwm() {
        let mut tree = tree(&[(1, 0), (2, 1)]);
        tree.insert(3, Some(1), AREA, |id| id != 2);
        assert_eq!(
            tree.arrange(AREA, 8, |id| id != 2),
            [(1, rect(8, 38, 496, 822)), (3, rect(504, 38, 992, 822))]
        );
        assert_eq!(
            tree.arrange(AREA, 8, all),
            [
                (1, rect(8, 38, 248, 822)),
                (3, rect(256, 38, 496, 822)),
                (2, rect(504, 38, 992, 822)),
            ]
        );
    }

    #[test]
    fn dragging_an_edge_moves_only_the_split_it_sits_on() {
        let drag = |id, edge: fn(&mut Rect) -> &mut i32, to| {
            let mut tree = grid();
            let from = tile(&tree, id);
            let mut moved = from;
            *edge(&mut moved) = to;
            tree.resize(AREA, 8, all, id, from, moved).then_some(tree)
        };
        let downward = drag(1, |r| &mut r.bottom, 526).unwrap();
        assert_eq!(tile(&downward, 1).bottom, 526);
        assert_eq!(tile(&downward, 3).top, 534);
        assert_eq!(tile(&downward, 2), tile(&grid(), 2));
        let sideways = drag(4, |r| &mut r.left, 604).unwrap();
        assert_eq!(tile(&sideways, 1).right, 596);
        assert_eq!(tile(&sideways, 3).right, 596);
        assert_eq!(tile(&sideways, 2).left, 604);
        assert_eq!(drag(4, |r| &mut r.right, 900), None);
    }

    #[test]
    fn growing_a_tile_takes_space_from_the_other_part_of_its_split() {
        let mut tree = grid();
        tree.grow(4, 0.1, all);
        assert!(tile(&tree, 4).height() > tile(&tree, 2).height());
        assert_eq!(tile(&tree, 1), tile(&grid(), 1));
        tree.grow(4, -0.1, all);
        assert_eq!(tile(&tree, 4), tile(&grid(), 4));
        // With its neighbor minimized, the tile's edge is the split between left and right.
        tree.grow(2, 0.1, |id| id != 4);
        assert!(tile(&tree, 2).width() > tile(&tree, 1).width());
    }

    #[test]
    fn moves_never_lose_a_window_or_leave_a_hole() {
        let mut tree = tree(&[(1, 0), (2, 1), (3, 1), (4, 2), (5, 3), (6, 2), (7, 6)]);
        let ways = [
            Direction::Left,
            Direction::Down,
            Direction::Up,
            Direction::Right,
        ];
        let mut seed = 1_u32;
        for _ in 0..5000 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let id = (seed >> 8) as WindowId % 7 + 1;
            let hidden = (seed >> 16) as WindowId % 14;
            let way = ways[(seed >> 24) as usize % 4];
            if let Step::Swap(other) = tree.step(id, way, AREA, |tile| tile != hidden) {
                assert!(other != id && other != hidden);
                tree.swap(id, other);
            }
            let mut checked = tree.clone();
            checked.repair();
            assert_eq!(checked, tree);
            let tiles = tree.arrange(AREA, 0, all);
            let mut windows: Vec<_> = tiles.iter().map(|tile| tile.0).collect();
            windows.sort();
            assert_eq!(windows, [1, 2, 3, 4, 5, 6, 7]);
            let covered: i32 = tiles.iter().map(|t| t.1.width() * t.1.height()).sum();
            assert_eq!(covered, AREA.width() * AREA.height());
        }
    }

    #[test]
    fn every_window_gets_a_tile_however_many_are_open() {
        let mut tree = Tree::default();
        for id in 1..=60 {
            tree.insert(id, (id > 1).then_some(id - 1), AREA, all);
        }
        let tiles = tree.arrange(AREA, 8, all);
        assert_eq!(tiles.len(), 60);
        for (id, tile) in tiles {
            assert!(tile.width() > 0 && tile.height() > 0, "{id}: {tile:?}");
            assert!(tile.left >= AREA.left && tile.right <= AREA.right);
        }
    }

    #[test]
    fn a_saved_tree_survives_and_a_broken_one_is_emptied() {
        let mut deep = Tree::default();
        for id in 1..=500 {
            deep.insert(id, None, AREA, all);
        }
        let saved = serde_json::to_string(&deep).unwrap();
        let mut read: Tree = serde_json::from_str(&saved).unwrap();
        read.repair();
        assert_eq!(read, deep);
        let split = r#"{"axis":"width","share":0.5}"#;
        for broken in [
            format!("[{split}]"),
            format!("[{split},1]"),
            format!("[{split},1,1]"),
            format!("[{split},1,2,3]"),
            "[1,2]".to_owned(),
        ] {
            let mut tree: Tree = serde_json::from_str(&broken).unwrap();
            tree.repair();
            assert!(tree.is_empty(), "{broken}");
        }
        let mut wide: Tree = serde_json::from_str(r#"[{"axis":"width","share":7.0},1,2]"#).unwrap();
        wide.repair();
        assert!(tile(&wide, 2).width() > 0);
    }
}
