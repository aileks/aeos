//! Each monitor shows one of its nine workspaces. The agent applies the placements from `plan`.

use crate::{
    bsp::{Step, Tree},
    geometry::{Point, Rect},
    keys::{Direction, Order, Size},
    layout::{self, Layout, Sizes},
    tiling::Tiling,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const COUNT: usize = 9;
pub const RATIO_MIN: f64 = 0.1;
pub const RATIO_MAX: f64 = 0.9;
/// How far one resize step moves the main area's edge, as waku's tiler did.
const RATIO_STEP: f64 = 0.05;

pub type WindowId = i64;

/// What tells a window from a later one reusing its handle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    pub pid: u32,
    /// Process start time, as a FILETIME.
    pub started: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Workspace {
    /// Chosen for this workspace. None follows the default layout.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio: Option<f64>,
    /// Missing sizes use the layout default.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub sizes: BTreeMap<WindowId, f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sizes_layout: Option<Layout>,
    /// Tiled windows in layout order: main first, or columns left to right.
    pub tiles: Vec<WindowId>,
    /// The same windows as BSP splits them. Kept in every layout, so switching to BSP has it.
    #[serde(skip_serializing_if = "Tree::is_empty")]
    tree: Tree,
    pub floats: Vec<WindowId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focused: Option<WindowId>,
}

impl Workspace {
    fn holds(&self, id: WindowId) -> bool {
        self.tiles.contains(&id) || self.floats.contains(&id)
    }

    fn remove_tile(&mut self, id: WindowId, area: Rect) {
        self.tiles.retain(|&tile| tile != id);
        self.tree.remove(id, area);
        self.sizes.remove(&id);
        if self.tiles.is_empty() {
            self.reset_sizes();
        }
    }

    fn sizes(&self, tiles: &[WindowId], tiling: &Tiling) -> Sizes {
        let layout = self.layout.unwrap_or(tiling.layout);
        let compatible = self.sizes_layout == Some(layout);
        Sizes {
            ratio: self.ratio.unwrap_or(tiling.ratio),
            tiles: tiles
                .iter()
                .map(|id| {
                    if compatible {
                        self.sizes.get(id).copied()
                    } else {
                        None
                    }
                })
                .collect(),
        }
    }

    fn size_for(&mut self, layout: Layout) {
        if self.sizes_layout != Some(layout) {
            self.sizes.clear();
            self.sizes_layout = Some(layout);
        }
    }

    fn reset_sizes(&mut self) {
        self.ratio = None;
        self.sizes.clear();
        self.tree.even_out();
    }

    /// In BSP, a tile splits the one used last.
    fn split_for(
        &mut self,
        id: WindowId,
        area: Rect,
        recent: &[WindowId],
        windows: &BTreeMap<WindowId, Window>,
    ) {
        let beside = recent.iter().copied().find(|&other| {
            takes_tile(windows, other) && self.tree.windows().any(|tile| tile == other)
        });
        self.tree
            .insert(id, beside, area, |tile| takes_tile(windows, tile));
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Display {
    /// Device name, such as `\\.\DISPLAY1`, which outlives the monitor handle.
    pub device: String,
    pub work: Rect,
    pub bounds: Rect,
    pub dpi: u32,
}

impl Display {
    /// Windows can omit the bar from the work area after sign-in.
    pub fn include_top_bar(&mut self, bar: Rect) {
        // waku counts in scaled pixels, so the bar can miss an edge by a few real ones, such as at 125%.
        const ROUNDING: i32 = 4;
        let is_near = |a: i32, b: i32| (a - b).abs() <= ROUNDING;
        if is_near(bar.top, self.bounds.top)
            && is_near(bar.left, self.bounds.left)
            && is_near(bar.right, self.bounds.right)
            && bar.bottom < self.work.bottom
        {
            self.work.top = self.work.top.max(bar.bottom);
        }
    }

    /// What the bars leave of the screen if nothing else can reserve space on it.
    pub fn beside_bars(&self, bars: &[Rect]) -> Rect {
        let mut free = Display {
            work: self.bounds,
            ..self.clone()
        };
        for &bar in bars {
            free.include_top_bar(bar);
        }
        free.work
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Monitor {
    pub device: String,
    /// Shown workspace, 0 to 8.
    pub active: usize,
    pub workspaces: Vec<Workspace>,
    #[serde(skip)]
    pub work: Rect,
    /// The previous screen order still matters if a display disappears while the agent is stopped.
    #[serde(default)]
    pub bounds: Rect,
    #[serde(skip, default = "standard_dpi")]
    pub dpi: u32,
}

fn standard_dpi() -> u32 {
    96
}

impl Monitor {
    fn new(device: String) -> Self {
        Self {
            device,
            active: 0,
            workspaces: vec![Workspace::default(); COUNT],
            work: Rect::default(),
            bounds: Rect::default(),
            dpi: standard_dpi(),
        }
    }

    fn shown(&self) -> &Workspace {
        &self.workspaces[self.active]
    }

    /// Drops windows that `keep` refuses and values that can't be used, and splits for every tile.
    fn repair(
        &mut self,
        windows: &BTreeMap<WindowId, Window>,
        recent: &[WindowId],
        mut keep: impl FnMut(WindowId) -> bool,
    ) {
        self.workspaces.resize_with(COUNT, Workspace::default);
        self.active = self.active.min(COUNT - 1);
        for space in &mut self.workspaces {
            space.tiles.retain(|&id| keep(id));
            space.floats.retain(|&id| keep(id));
            space.focused = space.focused.filter(|&id| space.holds(id));
            space.ratio = space.ratio.map(|r| r.clamp(RATIO_MIN, RATIO_MAX));
            let tiles = &space.tiles;
            space
                .sizes
                .retain(|id, size| tiles.contains(id) && size.is_finite() && *size > 0.0);
            space.tree.repair();
            let gone: Vec<_> = space
                .tree
                .windows()
                .filter(|id| !tiles.contains(id))
                .collect();
            for id in gone {
                space.tree.remove(id, self.work);
            }
            for id in tiles.clone() {
                if !space.tree.windows().any(|tile| tile == id) {
                    space.split_for(id, self.work, recent, windows);
                }
            }
        }
    }

    /// Gap in this monitor's pixels.
    fn gap(&self, gap: i32) -> i32 {
        (f64::from(gap) * f64::from(self.dpi) / 96.0).round() as i32
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Window {
    pub identity: Identity,
    pub class: String,
    /// Minimized windows keep their workspace but take no tile.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub minimized: bool,
    /// Covers its whole monitor, bar included.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fullscreen: bool,
    /// A floating window's bounds before fullscreen. Tiles return to their slot.
    #[serde(skip_serializing_if = "Option::is_none")]
    restore: Option<Rect>,
    /// The work area `restore` was in. The window can change monitors while fullscreen.
    #[serde(skip_serializing_if = "Option::is_none")]
    restore_area: Option<Rect>,
    /// The disconnected display this window goes back to. Moving the window clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    home: Option<String>,
}

fn takes_tile(windows: &BTreeMap<WindowId, Window>, id: WindowId) -> bool {
    windows.get(&id).is_some_and(|window| !window.minimized)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Window(WindowId),
    /// Nothing to focus on this monitor's workspace.
    Desktop(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neighbor {
    Window(WindowId),
    Monitor(usize),
}

/// Where a window should be. `rect` is None for windows the tiler doesn't place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub window: WindowId,
    pub shown: bool,
    pub rect: Option<Rect>,
    pub fullscreen: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Workspaces {
    logon_time: Option<i64>,
    pub monitors: Vec<Monitor>,
    pub windows: BTreeMap<WindowId, Window>,
    /// Windows by focus, most recent first.
    pub recent: Vec<WindowId>,
    /// Displays as they were when they disconnected, to restore when they return.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    disconnected: Vec<Monitor>,
}

fn step(index: usize, count: usize, order: Order) -> usize {
    match order {
        Order::Next => (index + 1) % count,
        Order::Previous => (index + count - 1) % count,
    }
}

/// Screens in a row share at least one horizontal line, even if their top edges differ.
fn screen_order(bounds: &[Rect]) -> Vec<usize> {
    let mut order: Vec<_> = (0..bounds.len()).collect();
    order.sort_by_key(|&i| bounds[i].top);
    let mut remaining = order.as_mut_slice();
    while let Some(&first) = remaining.first() {
        let mut bottom = bounds[first].bottom;
        let mut count = 1;
        for &i in &remaining[1..] {
            if bounds[i].top >= bottom {
                break;
            }
            bottom = bottom.min(bounds[i].bottom);
            count += 1;
        }
        remaining[..count].sort_by_key(|&i| bounds[i].left);
        remaining = &mut remaining[count..];
    }
    order
}

/// Like waku, count lateral distance twice and ignore candidates in the wrong direction.
pub(crate) fn distance(from: Point, to: Point, direction: Direction) -> Option<i64> {
    let dx = i64::from(to.x) - i64::from(from.x);
    let dy = i64::from(to.y) - i64::from(from.y);
    let (ahead, sideways) = match direction {
        Direction::Left => (-dx, dy),
        Direction::Right => (dx, dy),
        Direction::Up => (-dy, dx),
        Direction::Down => (dy, dx),
    };
    (ahead > 0).then_some(ahead + 2 * sideways.abs())
}

impl Workspaces {
    /// Remove stale assignments first. A new sign-in resets active workspaces and ratios.
    /// For older saves without a sign-in time, a surviving window identifies the same session.
    pub fn resume(&mut self, logon_time: Option<i64>) {
        let same_session = match (self.logon_time, logon_time) {
            (Some(saved), Some(current)) => saved == current,
            _ => !self.windows.is_empty(),
        };
        self.logon_time = logon_time;
        if !same_session {
            for monitor in self.monitors.iter_mut().chain(&mut self.disconnected) {
                monitor.active = 0;
                for space in &mut monitor.workspaces {
                    space.reset_sizes();
                }
            }
        }
    }

    pub fn locate(&self, id: WindowId) -> Option<(usize, usize)> {
        self.monitors.iter().enumerate().find_map(|(m, monitor)| {
            monitor
                .workspaces
                .iter()
                .position(|space| space.holds(id))
                .map(|w| (m, w))
        })
    }

    fn space(&mut self, (monitor, workspace): (usize, usize)) -> &mut Workspace {
        &mut self.monitors[monitor].workspaces[workspace]
    }

    fn add_tile(&mut self, (monitor, workspace): (usize, usize), id: WindowId) {
        let monitor = &mut self.monitors[monitor];
        let space = &mut monitor.workspaces[workspace];
        space.tiles.push(id);
        space.split_for(id, monitor.work, &self.recent, &self.windows);
    }

    pub fn is_floating(&self, id: WindowId) -> bool {
        self.locate(id)
            .is_some_and(|(m, w)| self.monitors[m].workspaces[w].floats.contains(&id))
    }

    /// Whether the layout places the window: a tile on a workspace whose layout isn't float.
    pub fn is_tiled(&self, id: WindowId, tiling: &Tiling) -> bool {
        self.locate(id).is_some_and(|(m, w)| {
            let space = &self.monitors[m].workspaces[w];
            space.tiles.contains(&id) && space.layout.unwrap_or(tiling.layout) != Layout::Float
        })
    }

    /// Fullscreen takes priority over floats even when the app entered fullscreen itself.
    pub fn topmost_windows(
        &self,
        tiling: &Tiling,
        fullscreen_apps: &BTreeMap<usize, WindowId>,
    ) -> BTreeSet<WindowId> {
        let mut pins = BTreeSet::new();
        for (index, monitor) in self.monitors.iter().enumerate() {
            let space = monitor.shown();
            let mut has_fullscreen = fullscreen_apps.contains_key(&index);
            for &id in space.tiles.iter().chain(&space.floats) {
                if self
                    .windows
                    .get(&id)
                    .is_some_and(|w| w.fullscreen && !w.minimized)
                {
                    pins.insert(id);
                    has_fullscreen = true;
                }
            }
            if !has_fullscreen
                && self.layout(index, tiling) != Layout::Float
                && space.tiles.iter().any(|&id| self.focusable(id))
            {
                pins.extend(
                    space
                        .floats
                        .iter()
                        .copied()
                        .filter(|&id| self.focusable(id)),
                );
            }
        }
        pins
    }

    pub fn is_shown(&self, id: WindowId) -> bool {
        self.locate(id)
            .is_some_and(|(m, w)| self.monitors[m].active == w)
    }

    fn focusable(&self, id: WindowId) -> bool {
        takes_tile(&self.windows, id)
    }

    pub fn layout(&self, monitor: usize, tiling: &Tiling) -> Layout {
        self.monitors[monitor]
            .shown()
            .layout
            .unwrap_or(tiling.layout)
    }

    /// Returns true if adding the window revealed a hidden workspace.
    pub fn add(
        &mut self,
        id: WindowId,
        identity: Identity,
        monitor: usize,
        workspace: Option<usize>,
        floating: bool,
    ) -> bool {
        if self.windows.contains_key(&id) || monitor >= self.monitors.len() {
            return false;
        }
        let shown = self.monitors[monitor].active;
        let target = workspace.filter(|&w| w < COUNT).unwrap_or(shown);
        if floating {
            self.space((monitor, target)).floats.push(id);
        } else {
            self.add_tile((monitor, target), id);
        }
        self.windows.insert(
            id,
            Window {
                identity,
                ..Window::default()
            },
        );
        self.monitors[monitor].active = target;
        target != shown
    }

    /// Removing the last tile resets the workspace ratio.
    fn detach(&mut self, id: WindowId) -> Option<((usize, usize), bool)> {
        let place = self.locate(id)?;
        let area = self.monitors[place.0].work;
        let space = self.space(place);
        let floating = space.floats.contains(&id);
        space.remove_tile(id, area);
        space.floats.retain(|&f| f != id);
        if space.focused == Some(id) {
            space.focused = None;
        }
        Some((place, floating))
    }

    /// Returns the next focus target if the removed window had focus.
    pub fn remove(&mut self, id: WindowId) -> Option<Focus> {
        let had_focus = self.recent.first() == Some(&id);
        let (place, _) = self.detach(id)?;
        self.windows.remove(&id);
        self.recent.retain(|&r| r != id);
        (had_focus && self.monitors[place.0].active == place.1).then(|| self.focus_on(place.0))
    }

    pub fn set_minimized(&mut self, id: WindowId, minimized: bool) {
        if let Some(window) = self.windows.get_mut(&id) {
            window.minimized = minimized;
        }
    }

    /// Prefer the workspace's last focus, then recent windows, then the first tile or float.
    pub fn focus_on(&self, monitor: usize) -> Focus {
        let space = self.monitors[monitor].shown();
        let candidate = |id: &WindowId| space.holds(*id) && self.focusable(*id);
        space
            .focused
            .filter(candidate)
            .or_else(|| self.recent.iter().copied().find(candidate))
            .or_else(|| {
                space
                    .tiles
                    .iter()
                    .chain(&space.floats)
                    .copied()
                    .find(candidate)
            })
            .map_or(Focus::Desktop(monitor), Focus::Window)
    }

    /// Returns true if focusing this window revealed its workspace.
    pub fn focused(&mut self, id: WindowId) -> bool {
        let Some(place) = self.locate(id) else {
            return false;
        };
        self.recent.retain(|&r| r != id);
        self.recent.insert(0, id);
        self.space(place).focused = Some(id);
        let monitor = &mut self.monitors[place.0];
        let switched = monitor.active != place.1;
        monitor.active = place.1;
        switched
    }

    pub fn switch(&mut self, monitor: usize, workspace: usize) -> Option<Focus> {
        if workspace >= COUNT {
            return None;
        }
        self.monitors.get_mut(monitor)?.active = workspace;
        Some(self.focus_on(monitor))
    }

    /// Keeps shown workspaces unchanged. Returns the focus target left behind, if any.
    pub fn send(
        &mut self,
        id: WindowId,
        monitor: Option<usize>,
        workspace: usize,
    ) -> Option<Focus> {
        let from = self.locate(id)?;
        let monitor = monitor.unwrap_or(from.0);
        if workspace >= COUNT || monitor >= self.monitors.len() || (monitor, workspace) == from {
            return None;
        }
        let had_focus = self.recent.first() == Some(&id);
        let (_, floating) = self.detach(id)?;
        if let Some(window) = self.windows.get_mut(&id) {
            window.home = None;
        }
        let to = (monitor, workspace);
        if floating {
            self.space(to).floats.push(id);
        } else {
            self.add_tile(to, id);
        }
        self.space(to).focused = Some(id);
        let left_view =
            self.monitors[from.0].active == from.1 && self.monitors[monitor].active != workspace;
        (had_focus && left_view).then(|| self.focus_on(from.0))
    }

    /// Returns whether the window changed between tiled and floating.
    pub fn set_floating(&mut self, id: WindowId, floating: bool) -> bool {
        let Some(place) = self.locate(id) else {
            return false;
        };
        let area = self.monitors[place.0].work;
        let space = self.space(place);
        if space.floats.contains(&id) == floating {
            return false;
        }
        if floating {
            space.remove_tile(id, area);
            space.floats.push(id);
        } else {
            space.floats.retain(|&f| f != id);
            self.add_tile(place, id);
        }
        true
    }

    /// A workspace's tiles in the order its layout places them, minimized ones included.
    pub fn tiles_in_order(space: &Workspace, tiling: &Tiling) -> Vec<WindowId> {
        match space.layout.unwrap_or(tiling.layout) {
            Layout::Bsp => space.tree.windows().collect(),
            _ => space.tiles.clone(),
        }
    }

    /// Tiles that take a slot: all but minimized ones.
    fn tiles_at(&self, (monitor, workspace): (usize, usize), tiling: &Tiling) -> Vec<WindowId> {
        let mut tiles = Self::tiles_in_order(&self.monitors[monitor].workspaces[workspace], tiling);
        tiles.retain(|&id| self.focusable(id));
        tiles
    }

    fn tiles_shown(&self, monitor: usize, tiling: &Tiling) -> Vec<WindowId> {
        self.tiles_at((monitor, self.monitors[monitor].active), tiling)
    }

    /// Next or previous tile of a monitor's shown workspace, wrapping. From a float or another
    /// window, starts at the first or last tile.
    pub fn cycle(
        &self,
        monitor: usize,
        from: Option<WindowId>,
        order: Order,
        tiling: &Tiling,
    ) -> Option<WindowId> {
        let tiles = self.tiles_shown(monitor, tiling);
        match from.and_then(|id| tiles.iter().position(|&t| t == id)) {
            Some(index) => (tiles.len() > 1).then(|| tiles[step(index, tiles.len(), order)]),
            None => match order {
                Order::Next => tiles.first(),
                Order::Previous => tiles.last(),
            }
            .copied(),
        }
    }

    /// Swaps a tile with the next or previous one, wrapping at both ends.
    pub fn swap(&mut self, id: WindowId, order: Order, tiling: &Tiling) -> bool {
        let Some(place) = self.locate(id) else {
            return false;
        };
        let tiles = self.tiles_at(place, tiling);
        let Some(index) = tiles.iter().position(|&tile| tile == id) else {
            return false;
        };
        if tiles.len() < 2 {
            return false;
        }
        self.swap_tiles(place, id, tiles[step(index, tiles.len(), order)]);
        true
    }

    fn swap_tiles(&mut self, place: (usize, usize), a: WindowId, b: WindowId) {
        let space = self.space(place);
        for tile in &mut space.tiles {
            if *tile == a {
                *tile = b;
            } else if *tile == b {
                *tile = a;
            }
        }
        space.tree.swap(a, b);
    }

    pub fn cycle_layout(&mut self, monitor: usize, order: Order, tiling: &Tiling) {
        let layout = self.layout(monitor, tiling).step(order);
        let active = self.monitors[monitor].active;
        let space = self.space((monitor, active));
        space.layout = Some(layout);
        // Each layout reads tile sizes its own way.
        space.sizes.clear();
    }

    /// Growing a stack tile shrinks the main tile. In Columns, the other columns scale together. In
    /// BSP, the tile and the other part of its split trade space. Monocle and Float show no split.
    pub fn resize(&mut self, monitor: usize, id: Option<WindowId>, size: Size, tiling: &Tiling) {
        let place = id
            .and_then(|id| self.locate(id))
            .unwrap_or((monitor, self.monitors[monitor].active));
        let monitor = &mut self.monitors[place.0];
        let space = &mut monitor.workspaces[place.1];
        let layout = space.layout.unwrap_or(tiling.layout);
        if matches!(layout, Layout::Monocle | Layout::Float) {
            return;
        }
        if layout == Layout::Bsp {
            if let Some(id) = id {
                let delta = if size == Size::Grow {
                    RATIO_STEP
                } else {
                    -RATIO_STEP
                };
                space
                    .tree
                    .grow(id, delta, |tile| takes_tile(&self.windows, tile));
            }
            return;
        }
        if layout == Layout::Columns {
            let tiles = self.tiles_at(place, tiling);
            let Some(index) = id.and_then(|id| tiles.iter().position(|&t| t == id)) else {
                return;
            };
            let delta = if size == Size::Grow {
                RATIO_STEP
            } else {
                -RATIO_STEP
            };
            let space = self.space(place);
            space.size_for(Layout::Columns);
            let current = space.sizes(&tiles, tiling).tiles;
            let grown = layout::grow_column(&current, index, delta);
            for (tile, size) in tiles.into_iter().zip(grown) {
                if let Some(size) = size {
                    space.sizes.insert(tile, size);
                }
            }
            return;
        }
        // A minimized tile takes no slot, so the main tile is the first one that does.
        let tiles = self.tiles_at(place, tiling);
        let is_main = match id {
            Some(id) => tiles.first() == Some(&id) || !tiles.contains(&id),
            None => true,
        };
        let space = self.space(place);
        let delta = if (size == Size::Grow) == is_main {
            RATIO_STEP
        } else {
            -RATIO_STEP
        };
        let ratio = space.ratio.unwrap_or(tiling.ratio) + delta;
        space.ratio = Some(ratio.clamp(RATIO_MIN, RATIO_MAX));
    }

    /// Returns false if the resize moved no shared edge.
    pub fn resized(&mut self, id: WindowId, from: Rect, to: Rect, tiling: &Tiling) -> bool {
        let Some((m, w)) = self.locate(id) else {
            return false;
        };
        if self.monitors[m].active != w {
            return false;
        }
        if self.layout(m, tiling) == Layout::Bsp {
            let monitor = &mut self.monitors[m];
            let gap = monitor.gap(tiling.gap);
            return monitor.workspaces[w].tree.resize(
                monitor.work,
                gap,
                |tile| takes_tile(&self.windows, tile),
                id,
                from,
                to,
            );
        }
        let tiles = self.tiles_shown(m, tiling);
        let Some(index) = tiles.iter().position(|&t| t == id) else {
            return false;
        };
        let monitor = &self.monitors[m];
        let sizes = monitor.shown().sizes(&tiles, tiling);
        let Some(resized) = layout::resize(
            self.layout(m, tiling),
            monitor.work,
            monitor.gap(tiling.gap),
            &sizes,
            index,
            from,
            to,
        ) else {
            return false;
        };
        let space = self.space((m, w));
        space.size_for(space.layout.unwrap_or(tiling.layout));
        if resized.ratio != sizes.ratio {
            space.ratio = Some(resized.ratio);
        }
        for (tile, size) in tiles.into_iter().zip(resized.tiles) {
            match size {
                Some(size) => space.sizes.insert(tile, size),
                None => space.sizes.remove(&tile),
            };
        }
        true
    }

    /// Turns fullscreen on or off. Returns the new state and, on leaving, the bounds an unplaced
    /// window returns to. A tile's bounds are kept too, in case it floats while fullscreen.
    pub fn toggle_fullscreen(
        &mut self,
        id: WindowId,
        current: Rect,
        tiling: &Tiling,
    ) -> Option<(bool, Option<Rect>)> {
        let tiled = self.is_tiled(id, tiling);
        let area = self.locate(id).map(|(m, _)| self.monitors[m].work);
        let window = self.windows.get_mut(&id)?;
        window.fullscreen = !window.fullscreen;
        if window.fullscreen {
            window.restore = Some(current);
            window.restore_area = area;
            return Some((true, None));
        }
        let restore = match (window.restore.take(), window.restore_area.take(), area) {
            (Some(rect), Some(from), Some(to)) if from != to => Some(rect.moved_between(from, to)),
            (restore, ..) => restore,
        };
        Some((false, restore.filter(|_| !tiled)))
    }

    fn slots(&self, monitor: usize, tiling: &Tiling) -> Vec<(WindowId, Rect)> {
        let m = &self.monitors[monitor];
        let space = m.shown();
        let gap = m.gap(tiling.gap);
        let layout = self.layout(monitor, tiling);
        if layout == Layout::Bsp {
            return space.tree.arrange(m.work, gap, |id| self.focusable(id));
        }
        let tiles = self.tiles_shown(monitor, tiling);
        let rects = layout::arrange(layout, m.work, gap, &space.sizes(&tiles, tiling));
        tiles.into_iter().zip(rects).collect()
    }

    /// Nearest tile in a direction on the same monitor, else the nearest monitor that way.
    pub fn neighbor(
        &self,
        monitor: usize,
        from: Rect,
        exclude: Option<WindowId>,
        direction: Direction,
        tiling: &Tiling,
    ) -> Option<Neighbor> {
        let center = from.center();
        let nearest_tile = self
            .slots(monitor, tiling)
            .into_iter()
            .filter(|&(id, _)| Some(id) != exclude)
            .filter_map(|(id, rect)| Some((distance(center, rect.center(), direction)?, id)))
            .min();
        match nearest_tile {
            Some((_, id)) => Some(Neighbor::Window(id)),
            None => self
                .next_monitor(monitor, center, direction)
                .map(Neighbor::Monitor),
        }
    }

    fn next_monitor(&self, monitor: usize, center: Point, direction: Direction) -> Option<usize> {
        self.monitors
            .iter()
            .enumerate()
            .filter(|&(index, _)| index != monitor)
            .filter_map(|(index, m)| Some((distance(center, m.bounds.center(), direction)?, index)))
            .min()
            .map(|(_, index)| index)
    }

    /// Rearrange tiles within the current workspace.
    pub fn move_direction(
        &mut self,
        id: WindowId,
        from: Rect,
        direction: Direction,
        tiling: &Tiling,
    ) -> bool {
        let Some(place @ (monitor, workspace)) = self.locate(id) else {
            return false;
        };
        if self.monitors[monitor].active != workspace || !self.is_tiled(id, tiling) {
            return false;
        }
        let other = if self.layout(monitor, tiling) == Layout::Bsp {
            let area = self.monitors[monitor].work;
            let tree = &mut self.monitors[monitor].workspaces[workspace].tree;
            match tree.step(id, direction, area, |tile| takes_tile(&self.windows, tile)) {
                Step::Swap(other) => other,
                Step::Rearranged => return true,
                Step::Edge => return false,
            }
        } else if let Some(Neighbor::Window(other)) =
            self.neighbor(monitor, from, Some(id), direction, tiling)
        {
            other
        } else {
            return false;
        };
        self.swap_tiles(place, id, other);
        true
    }

    /// Keep workspace numbers when a display goes away. Return the windows that changed monitors
    /// so the agent can also move windows that the layout doesn't place.
    pub fn set_displays(&mut self, displays: &[Display]) -> Vec<WindowId> {
        if displays.is_empty() {
            return vec![];
        }
        let mut old = std::mem::take(&mut self.monitors);
        let mut previous = Vec::with_capacity(displays.len());
        for display in displays {
            let mut monitor = match old.iter().position(|m| m.device == display.device) {
                Some(index) => old.remove(index),
                None => Monitor::new(display.device.clone()),
            };
            // Windows can rearrange the remaining displays or change the primary.
            previous.push(if monitor.bounds == Rect::default() {
                display.bounds
            } else {
                monitor.bounds
            });
            monitor.work = display.work;
            monitor.bounds = display.bounds;
            monitor.dpi = display.dpi;
            self.monitors.push(monitor);
        }
        // A returning display can reclaim windows from one that is leaving in the same change.
        // Restore its saved workspaces before adding any windows from the departing display.
        self.monitors.append(&mut old);
        let mut moved: Vec<_> = (0..displays.len())
            .flat_map(|index| self.reconnect(index))
            .collect();
        let connected = displays.len();
        if self.monitors.len() == connected {
            return moved;
        }
        let disconnected = self.monitors.split_off(connected);
        previous.extend(disconnected.iter().map(|m| m.bounds));
        let order = screen_order(&previous);
        for (index, gone) in disconnected.into_iter().enumerate() {
            let position = order.iter().position(|&i| i == connected + index).unwrap();
            let next = order[position + 1..]
                .iter()
                .chain(&order[..position])
                .copied()
                .find(|&i| i < connected)
                .unwrap();
            self.disconnect(gone, next, &mut moved);
        }
        moved
    }

    fn disconnect(&mut self, gone: Monitor, next: usize, moved: &mut Vec<WindowId>) {
        // `retain` repairs saved workspace counts after this, so either side can be longer.
        let count = self.monitors[next].workspaces.len();
        for (number, space) in gone.workspaces.iter().enumerate().take(count) {
            for id in space.tiles.iter().chain(&space.floats) {
                if let Some(window) = self.windows.get_mut(id) {
                    window.home.get_or_insert_with(|| gone.device.clone());
                    moved.push(*id);
                }
            }
            for &id in &space.tiles {
                self.add_tile((next, number), id);
            }
            let target = self.space((next, number));
            target.floats.extend(&space.floats);
            target.focused = target.focused.or(space.focused);
        }
        self.disconnected.push(gone);
    }

    fn reconnect(&mut self, index: usize) -> Vec<WindowId> {
        let device = &self.monitors[index].device;
        let Some(place) = self.disconnected.iter().position(|m| m.device == *device) else {
            return vec![];
        };
        let saved = self.disconnected.remove(place);
        let mut returning = BTreeSet::new();
        for id in saved
            .workspaces
            .iter()
            .flat_map(|space| space.tiles.iter().chain(&space.floats))
        {
            if let Some(window) = self.windows.get_mut(id)
                && window.home.take_if(|home| *home == saved.device).is_some()
            {
                returning.insert(*id);
            }
        }
        // The user can float or tile a window while its display is away.
        let floating: Vec<(WindowId, bool)> = returning
            .iter()
            .map(|&id| (id, self.is_floating(id)))
            .collect();
        for &id in &returning {
            self.detach(id);
        }
        let monitor = &mut self.monitors[index];
        monitor.active = saved.active;
        monitor.workspaces = saved.workspaces;
        let mut missing = returning;
        monitor.repair(&self.windows, &self.recent, |id| missing.remove(&id));
        for space in &mut monitor.workspaces {
            if space.tiles.is_empty() {
                space.reset_sizes();
            }
        }
        for &(id, floats) in &floating {
            self.set_floating(id, floats);
        }
        // Don't hide the window in use.
        if let Some(&id) = self.recent.first()
            && let Some((monitor, workspace)) = self.locate(id)
            && monitor == index
        {
            self.monitors[index].active = workspace;
        }
        floating.into_iter().map(|(id, _)| id).collect()
    }

    /// Puts every window on its monitor's shown workspace, so none stays hidden.
    pub fn gather(&mut self) {
        for index in 0..self.monitors.len() {
            let active = self.monitors[index].active;
            for number in (0..COUNT).filter(|&number| number != active) {
                let space = self.space((index, number));
                space.focused = None;
                space.tree = Tree::default();
                let tiles = std::mem::take(&mut space.tiles);
                let floats = std::mem::take(&mut space.floats);
                for id in tiles {
                    self.add_tile((index, active), id);
                }
                self.space((index, active)).floats.extend(floats);
            }
        }
    }

    /// Brings an earlier copy up to date with the windows and displays in `now`. Windows opened
    /// since then join the shown workspace.
    pub fn catch_up(&mut self, now: &Self) {
        let displays: Vec<Display> = now
            .monitors
            .iter()
            .map(|m| Display {
                device: m.device.clone(),
                work: m.work,
                bounds: m.bounds,
                dpi: m.dpi,
            })
            .collect();
        self.set_displays(&displays);
        self.retain(|id, window| {
            now.windows
                .get(&id)
                .is_some_and(|w| w.identity == window.identity)
        });
        for (&id, window) in &now.windows {
            if let Some((monitor, _)) = now.locate(id) {
                self.add(id, window.identity, monitor, None, now.is_floating(id));
                self.windows.insert(id, window.clone());
            }
        }
    }

    /// Repair saved state by keeping each valid window once across nine workspaces per monitor.
    pub fn retain(&mut self, mut keep: impl FnMut(WindowId, &Window) -> bool) {
        self.windows.retain(|&id, window| keep(id, window));
        let mut devices = BTreeSet::new();
        self.monitors.retain(|m| devices.insert(m.device.clone()));
        let mut seen = BTreeSet::new();
        for monitor in &mut self.monitors {
            monitor.repair(&self.windows, &self.recent, |id| {
                self.windows.contains_key(&id) && seen.insert(id)
            });
        }
        self.windows.retain(|id, _| seen.contains(id));
        // Removing from `seen` also drops repeats.
        self.recent.retain(|id| seen.remove(id));
    }

    pub fn plan(&self, tiling: &Tiling) -> Vec<Placement> {
        let mut list = Vec::with_capacity(self.windows.len());
        for (index, monitor) in self.monitors.iter().enumerate() {
            let slots: BTreeMap<_, _> = self.slots(index, tiling).into_iter().collect();
            for (number, space) in monitor.workspaces.iter().enumerate() {
                let shown = number == monitor.active;
                for &id in space.tiles.iter().chain(&space.floats) {
                    let fullscreen = self.windows.get(&id).is_some_and(|w| w.fullscreen);
                    let rect = if !shown {
                        None
                    } else if fullscreen {
                        Some(monitor.bounds)
                    } else {
                        slots.get(&id).copied()
                    };
                    list.push(Placement {
                        window: id,
                        shown,
                        rect,
                        fullscreen,
                    });
                }
            }
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: Identity = Identity { pid: 1, started: 1 };

    fn display(device: &str, left: i32) -> Display {
        let bounds = Rect {
            left,
            top: 0,
            right: left + 1000,
            bottom: 800,
        };
        Display {
            device: device.into(),
            work: Rect { top: 30, ..bounds },
            bounds,
            dpi: 96,
        }
    }

    fn two_monitors() -> Workspaces {
        let mut state = Workspaces::default();
        state.set_displays(&[display("one", 0), display("two", 1000)]);
        state
    }

    fn tiling() -> Tiling {
        Tiling::default()
    }

    fn shown(state: &Workspaces) -> Vec<WindowId> {
        state
            .plan(&tiling())
            .into_iter()
            .filter(|p| p.shown)
            .map(|p| p.window)
            .collect()
    }

    #[test]
    fn floats_stay_pinned_across_focus_changes_only_while_sharing_a_workspace_with_tiles() {
        let mut state = two_monitors();
        let pins = |state: &Workspaces| state.topmost_windows(&tiling(), &BTreeMap::new());
        state.add(1, ID, 0, None, true);
        state.add(2, ID, 0, None, true);
        assert!(pins(&state).is_empty());
        state.add(3, ID, 0, None, false);
        for id in [1, 3, 2] {
            state.focused(id);
            assert_eq!(pins(&state), BTreeSet::from([1, 2]));
        }
        state.set_minimized(1, true);
        assert_eq!(pins(&state), BTreeSet::from([2]));
        state.set_minimized(3, true);
        assert!(pins(&state).is_empty());
        state.set_minimized(3, false);
        state.switch(0, 1);
        assert!(pins(&state).is_empty());
        state.switch(0, 0);
        assert_eq!(pins(&state), BTreeSet::from([2]));
        state.monitors[0].workspaces[0].layout = Some(Layout::Float);
        assert!(pins(&state).is_empty());
        state.monitors[0].workspaces[0].layout = None;
        state.set_floating(2, false);
        assert!(pins(&state).is_empty());
    }

    #[test]
    fn fullscreen_supersedes_floating_only_on_its_monitor() {
        let mut state = two_monitors();
        for (monitor, tile, float) in [(0, 1, 2), (1, 3, 4)] {
            state.add(tile, ID, monitor, None, false);
            state.add(float, ID, monitor, None, true);
        }
        state.add(5, ID, 0, None, true);
        let pins = |state: &Workspaces| state.topmost_windows(&tiling(), &BTreeMap::new());
        assert_eq!(
            state.topmost_windows(&tiling(), &BTreeMap::from([(0, 1)])),
            BTreeSet::from([4])
        );
        for id in [1, 2] {
            state.toggle_fullscreen(id, Rect::default(), &tiling());
            assert_eq!(pins(&state), BTreeSet::from([id, 4]));
            state.toggle_fullscreen(id, Rect::default(), &tiling());
            assert_eq!(pins(&state), BTreeSet::from([2, 4, 5]));
        }
        state.send(1, Some(1), 0);
        assert_eq!(pins(&state), BTreeSet::from([4]));
    }

    #[test]
    fn switching_hides_the_old_workspace_and_focuses_the_new_one() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 0, None, false);
        state.focused(2);
        assert_eq!(state.switch(0, 3), Some(Focus::Desktop(0)));
        assert!(shown(&state).is_empty());
        state.add(3, ID, 0, None, false);
        assert_eq!(shown(&state), [3]);
        assert_eq!(state.switch(0, 0), Some(Focus::Window(2)));
        assert_eq!(shown(&state), [1, 2]);
        assert_eq!(state.locate(3), Some((0, 3)));
    }

    #[test]
    fn each_monitor_switches_on_its_own() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 1, None, false);
        state.switch(1, 4);
        assert_eq!(shown(&state), [1]);
        assert_eq!(state.monitors[0].active, 0);
    }

    #[test]
    fn sending_keeps_the_current_workspace() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 0, None, false);
        state.focused(2);
        assert_eq!(state.send(2, None, 5), Some(Focus::Window(1)));
        assert_eq!(state.monitors[0].active, 0);
        assert_eq!(state.locate(2), Some((0, 5)));
        assert_eq!(state.switch(0, 5), Some(Focus::Window(2)));
        assert_eq!(state.send(2, None, 5), None);
    }

    #[test]
    fn an_assigned_app_brings_its_workspace() {
        let mut state = two_monitors();
        assert!(state.add(1, ID, 1, Some(2), false));
        assert_eq!(state.monitors[1].active, 2);
        assert!(!state.add(2, ID, 1, Some(2), true));
        assert!(state.is_floating(2));
    }

    #[test]
    fn focusing_a_hidden_window_shows_its_workspace() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.switch(0, 1);
        assert!(state.focused(1));
        assert_eq!(state.monitors[0].active, 0);
        assert_eq!(state.recent, [1]);
    }

    #[test]
    fn cycle_and_swap_wrap_in_tile_order() {
        let mut state = two_monitors();
        for id in 1..=3 {
            state.add(id, ID, 0, None, false);
        }
        state.add(9, ID, 0, None, true);
        assert_eq!(state.cycle(0, Some(3), Order::Next, &tiling()), Some(1));
        assert_eq!(state.cycle(0, Some(1), Order::Previous, &tiling()), Some(3));
        assert_eq!(state.cycle(0, Some(9), Order::Next, &tiling()), Some(1));
        assert_eq!(state.cycle(0, None, Order::Previous, &tiling()), Some(3));
        assert!(state.swap(3, Order::Next, &tiling()));
        assert_eq!(state.monitors[0].workspaces[0].tiles, [3, 2, 1]);
        assert!(state.swap(3, Order::Previous, &tiling()));
        assert_eq!(state.monitors[0].workspaces[0].tiles, [1, 2, 3]);
        assert!(!state.swap(9, Order::Next, &tiling()));
        state.set_minimized(2, true);
        assert_eq!(state.cycle(0, Some(1), Order::Next, &tiling()), Some(3));
        assert!(state.swap(1, Order::Next, &tiling()));
        assert_eq!(state.monitors[0].workspaces[0].tiles, [3, 2, 1]);
    }

    #[test]
    fn layouts_belong_to_each_workspace() {
        let mut state = two_monitors();
        state.cycle_layout(0, Order::Next, &tiling());
        assert_eq!(state.layout(0, &tiling()), Layout::Bsp);
        state.switch(0, 1);
        assert_eq!(state.layout(0, &tiling()), Layout::MainStack);
        assert_eq!(state.layout(1, &tiling()), Layout::MainStack);
    }

    #[test]
    fn resizing_moves_the_main_edge() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 0, None, false);
        let ratio = |state: &Workspaces| state.monitors[0].workspaces[0].ratio.unwrap();
        state.resize(0, Some(1), Size::Grow, &tiling());
        assert!((ratio(&state) - 0.55).abs() < 1e-9);
        state.resize(0, Some(2), Size::Grow, &tiling());
        assert!((ratio(&state) - 0.5).abs() < 1e-9);
        let frame = Rect {
            left: 8,
            top: 38,
            right: 8 + 732,
            bottom: 792,
        };
        let from = Rect {
            right: 496,
            ..frame
        };
        assert!(state.resized(1, from, frame, &tiling()));
        assert_eq!(state.monitors[0].workspaces[0].ratio, Some(0.75));
        for _ in 0..10 {
            state.resize(0, None, Size::Grow, &tiling());
        }
        assert_eq!(state.monitors[0].workspaces[0].ratio, Some(RATIO_MAX));
        for _ in 0..20 {
            state.resize(0, None, Size::Shrink, &tiling());
        }
        assert_eq!(state.monitors[0].workspaces[0].ratio, Some(RATIO_MIN));
    }

    #[test]
    fn layouts_without_a_visible_split_ignore_resizing() {
        for layout in [Layout::Monocle, Layout::Float] {
            let mut state = two_monitors();
            state.add(1, ID, 0, None, false);
            state.add(2, ID, 0, None, false);
            let before = state.clone();
            let tiling = Tiling { layout, ..tiling() };
            for id in [Some(1), Some(2), None] {
                state.resize(0, id, Size::Grow, &tiling);
            }
            assert_eq!(state, before);
        }
    }

    #[test]
    fn growing_the_main_tile_skips_a_minimized_first_tile() {
        let mut state = two_monitors();
        for id in 1..=3 {
            state.add(id, ID, 0, None, false);
        }
        state.set_minimized(1, true);
        let main = |state: &Workspaces| state.slots(0, &tiling())[0];
        assert_eq!(main(&state).0, 2);
        let before = main(&state).1.width();
        state.resize(0, Some(2), Size::Grow, &tiling());
        assert!(main(&state).1.width() > before);
    }

    #[test]
    fn only_main_and_stack_starts_from_the_main_area_setting() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 0, None, false);
        let main_right = |layout| {
            let tiling = Tiling {
                layout,
                ratio: 0.75,
                ..tiling()
            };
            state.plan(&tiling)[0].rect.unwrap().right
        };
        assert_eq!(main_right(Layout::MainStack), 8 + 732);
        assert_eq!(main_right(Layout::Bsp), 8 + 488);
    }

    #[test]
    fn mouse_and_shortcut_sizes_last_until_the_layout_changes() {
        let mut state = two_monitors();
        for id in 1..=3 {
            state.add(id, ID, 0, None, false);
        }
        let columns = Tiling {
            layout: Layout::Columns,
            ..tiling()
        };
        let slot = |state: &Workspaces, id| {
            let plan = state.plan(&columns);
            plan.into_iter()
                .find(|p| p.window == id)
                .and_then(|p| p.rect)
                .unwrap()
        };
        let from = slot(&state, 2);
        let to = Rect {
            left: from.left + 100,
            ..from
        };
        assert!(state.resized(2, from, to, &columns));
        assert_eq!(slot(&state, 2).left, to.left);
        let before = slot(&state, 3);
        state.resize(0, Some(3), Size::Grow, &columns);
        assert!(slot(&state, 3).width() > before.width());
        let bsp = Tiling {
            layout: Layout::Bsp,
            ..tiling()
        };
        let mut fresh = state.clone();
        fresh.monitors[0].workspaces[0].reset_sizes();
        assert_eq!(state.plan(&bsp), fresh.plan(&bsp));
        state.cycle_layout(0, Order::Next, &columns);
        assert!(state.monitors[0].workspaces[0].sizes.is_empty());
    }

    fn bsp() -> Tiling {
        Tiling {
            layout: Layout::Bsp,
            ..tiling()
        }
    }

    fn slot(state: &Workspaces, id: WindowId) -> Rect {
        let plan = state.plan(&bsp());
        plan.iter().find(|p| p.window == id).unwrap().rect.unwrap()
    }

    #[test]
    fn bsp_splits_the_tile_used_last_and_leaves_the_others() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.focused(1);
        state.add(2, ID, 0, None, false);
        let second = slot(&state, 2);
        for id in 3..=4 {
            state.focused(1);
            state.add(id, ID, 0, None, false);
        }
        assert_eq!(slot(&state, 2), second);
        assert!(slot(&state, 1).right < second.left / 2);
        state.focused(2);
        state.add(5, ID, 0, None, false);
        assert!(slot(&state, 5).left >= second.left);
    }

    #[test]
    fn bsp_keeps_its_splits_through_moves_and_a_restart() {
        let mut state = two_monitors();
        for id in 1..=4 {
            state.add(id, ID, 0, None, false);
            state.focused(id);
        }
        let from = slot(&state, 1);
        let to = Rect {
            right: from.right + 100,
            ..from
        };
        assert!(state.resized(1, from, to, &bsp()));
        assert_eq!(slot(&state, 1).right, to.right);
        assert_eq!(state.cycle(0, Some(1), Order::Next, &bsp()), Some(2));
        let (first, second) = (slot(&state, 1), slot(&state, 2));
        assert!(state.swap(1, Order::Next, &bsp()));
        assert_eq!((slot(&state, 1), slot(&state, 2)), (second, first));
        let grown = slot(&state, 4);
        state.resize(0, Some(4), Size::Grow, &bsp());
        assert_ne!(slot(&state, 4), grown);
        assert_eq!(slot(&state, 2), first);

        let saved = serde_json::to_vec(&state).unwrap();
        let mut read: Workspaces = serde_json::from_slice(&saved).unwrap();
        read.set_displays(&[display("one", 0), display("two", 1000)]);
        read.retain(|_, _| true);
        assert_eq!(read.plan(&bsp()), state.plan(&bsp()));
        read.set_floating(4, true);
        read.set_floating(4, false);
        assert_eq!(read.plan(&bsp()).len(), 4);
    }

    /// Windows in tree order with their rects after moving one, on one 1000 x 800 monitor.
    fn moved(state: &mut Workspaces, id: WindowId, way: Direction) -> Vec<(WindowId, Rect)> {
        let from = slot(state, id);
        state.move_direction(id, from, way, &bsp());
        state.slots(0, &bsp())
    }

    fn windows_on_one_monitor(opened: &[(WindowId, WindowId)]) -> Workspaces {
        let mut state = Workspaces::default();
        state.set_displays(&[display("one", 0)]);
        for &(id, beside) in opened {
            state.focused(beside);
            state.add(id, ID, 0, None, false);
        }
        state
    }

    #[test]
    fn moving_a_tall_bsp_window_trades_sides_with_the_windows_beside_it() {
        // Window 2 fills the right side. Windows 1 and 3 share the left.
        let mut state = windows_on_one_monitor(&[(1, 0), (2, 1), (3, 1)]);
        let before = state.slots(0, &bsp());
        let after = moved(&mut state, 2, Direction::Left);
        assert_eq!(after.iter().map(|t| t.0).collect::<Vec<_>>(), [2, 1, 3]);
        assert_eq!(after[0].1.height(), before[2].1.height());
        assert!(after[0].1.right < after[1].1.left);
        assert_eq!(after[1].1.left, after[2].1.left);
        assert_eq!(moved(&mut state, 2, Direction::Right), before);
    }

    #[test]
    fn moving_a_stacked_bsp_window_sideways_puts_it_beside_the_other() {
        let mut state = windows_on_one_monitor(&[(1, 0), (3, 1)]);
        let stacked = moved(&mut state, 1, Direction::Up);
        assert!(stacked[0].1.bottom < stacked[1].1.top);
        let beside = moved(&mut state, 1, Direction::Right);
        assert_eq!(beside.iter().map(|t| t.0).collect::<Vec<_>>(), [3, 1]);
        assert!(beside[0].1.right < beside[1].1.left);
        assert_eq!(beside[0].1.height(), beside[1].1.height());
        assert_eq!(moved(&mut state, 1, Direction::Up), stacked);
    }

    #[test]
    fn a_bsp_window_that_shares_a_side_swaps_with_the_nearest_across() {
        let mut state = windows_on_one_monitor(&[(1, 0), (2, 1), (3, 1), (4, 2)]);
        let order = |tiles: Vec<(WindowId, Rect)>| tiles.iter().map(|t| t.0).collect::<Vec<_>>();
        assert_eq!(order(state.slots(0, &bsp())), [1, 3, 2, 4]);
        assert_eq!(order(moved(&mut state, 3, Direction::Right)), [1, 4, 2, 3]);
        // At the right edge, the next moves take it out of its column, then stop.
        let column = moved(&mut state, 3, Direction::Right);
        assert_eq!(order(column.clone()), [1, 4, 2, 3]);
        assert_eq!(column[2].1.height(), column[3].1.height());
        assert_eq!(moved(&mut state, 3, Direction::Right), column);
    }

    #[test]
    fn a_bsp_window_passes_one_column_at_a_time() {
        let mut state = windows_on_one_monitor(&[(1, 0), (2, 1), (3, 2)]);
        moved(&mut state, 3, Direction::Right);
        let mut order =
            |id, way| -> Vec<WindowId> { moved(&mut state, id, way).iter().map(|t| t.0).collect() };
        assert_eq!(order(1, Direction::Right), [2, 1, 3]);
        assert_eq!(order(1, Direction::Right), [2, 3, 1]);
        assert_eq!(order(1, Direction::Left), [2, 1, 3]);
    }

    #[test]
    fn a_bsp_window_moves_past_minimized_ones() {
        let mut state = windows_on_one_monitor(&[(1, 0), (2, 1), (3, 1), (4, 2)]);
        state.set_minimized(4, true);
        let order = |tiles: Vec<(WindowId, Rect)>| tiles.iter().map(|t| t.0).collect::<Vec<_>>();
        assert_eq!(order(moved(&mut state, 2, Direction::Left)), [2, 1, 3]);
        state.set_minimized(4, false);
        let mut all = order(state.slots(0, &bsp()));
        all.sort();
        assert_eq!(all, [1, 2, 3, 4]);
    }

    #[test]
    fn a_bsp_window_stops_when_it_fills_a_side() {
        let mut state = two_monitors();
        for id in 1..=2 {
            state.add(id, ID, 0, None, false);
            state.focused(id);
        }
        state.move_direction(2, slot(&state, 2), Direction::Down, &bsp());
        state.move_direction(2, slot(&state, 2), Direction::Right, &bsp());
        assert_eq!(state.locate(2), Some((0, 0)));
        assert_eq!(slot(&state, 2).height(), slot(&state, 1).height());
        state.move_direction(2, slot(&state, 2), Direction::Right, &bsp());
        assert_eq!(state.locate(2), Some((0, 0)));
    }

    #[test]
    fn bsp_places_windows_saved_without_splits() {
        let mut state = two_monitors();
        for id in 1..=3 {
            state.add(id, ID, 0, None, false);
        }
        let mut saved = serde_json::to_value(&state).unwrap();
        saved["monitors"][0]["workspaces"][0]
            .as_object_mut()
            .unwrap()
            .remove("tree");
        let mut read: Workspaces = serde_json::from_value(saved).unwrap();
        read.set_displays(&[display("one", 0), display("two", 1000)]);
        read.retain(|_, _| true);
        assert!(read.plan(&bsp()).iter().all(|p| p.rect.is_some()));
        read.set_displays(&[display("two", 1000)]);
        read.gather();
        assert_eq!(
            read.plan(&bsp())
                .iter()
                .filter(|p| p.rect.is_some())
                .count(),
            3
        );
    }

    #[test]
    fn fullscreen_covers_the_monitor_and_restores_floats() {
        let mut state = two_monitors();
        state.add(1, ID, 1, None, false);
        state.add(2, ID, 1, None, true);
        let float = Rect {
            left: 1100,
            top: 100,
            right: 1400,
            bottom: 400,
        };
        assert_eq!(
            state.toggle_fullscreen(2, float, &tiling()),
            Some((true, None))
        );
        let plan = state.plan(&tiling());
        assert_eq!(plan[1].rect, Some(display("two", 1000).bounds));
        assert!(plan[1].fullscreen);
        assert_eq!(
            state.toggle_fullscreen(2, Rect::default(), &tiling()),
            Some((false, Some(float)))
        );
        assert_eq!(
            state.toggle_fullscreen(1, float, &tiling()),
            Some((true, None))
        );
        assert_eq!(
            state.toggle_fullscreen(1, float, &tiling()),
            Some((false, None))
        );

        let tile = state.plan(&tiling())[0].rect.unwrap();
        state.toggle_fullscreen(1, tile, &tiling());
        state.set_floating(1, true);
        assert_eq!(
            state.toggle_fullscreen(1, Rect::default(), &tiling()),
            Some((false, Some(tile)))
        );
    }

    #[test]
    fn leaving_fullscreen_restores_a_float_on_the_monitor_it_is_on_now() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, true);
        let first = Rect {
            left: 100,
            top: 100,
            right: 400,
            bottom: 400,
        };
        let second = first.at(1100, 100);
        let leave = |state: &mut Workspaces| {
            state
                .toggle_fullscreen(1, Rect::default(), &tiling())
                .unwrap()
        };

        let spanning = first.at(800, 100);
        state.toggle_fullscreen(1, spanning, &tiling());
        assert_eq!(leave(&mut state), (false, Some(spanning)));
        state.toggle_fullscreen(1, first, &tiling());
        state.send(1, Some(1), 0);
        assert_eq!(leave(&mut state), (false, Some(second)));

        state.toggle_fullscreen(1, second, &tiling());
        state.set_displays(&[display("one", 0)]);
        assert_eq!(leave(&mut state), (false, Some(first)));

        state.toggle_fullscreen(1, first, &tiling());
        state.set_displays(&[display("one", 0), display("two", 1000)]);
        assert_eq!(leave(&mut state), (false, Some(second)));
    }

    #[test]
    fn the_float_layout_leaves_tiles_where_they_are() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        let float = Tiling {
            layout: Layout::Float,
            ..tiling()
        };
        assert!(state.is_tiled(1, &tiling()));
        assert!(!state.is_tiled(1, &float));
        assert!(!state.move_direction(1, Rect::default(), Direction::Right, &float));
        assert_eq!(state.locate(1), Some((0, 0)));
        assert_eq!(state.plan(&float)[0].rect, None);
        let frame = Rect {
            left: 100,
            top: 100,
            right: 400,
            bottom: 400,
        };
        state.toggle_fullscreen(1, frame, &float);
        assert_eq!(
            state.toggle_fullscreen(1, Rect::default(), &float),
            Some((false, Some(frame)))
        );
    }

    #[test]
    fn directions_pick_tiles_then_monitors() {
        let mut state = two_monitors();
        for id in 1..=3 {
            state.add(id, ID, 0, None, false);
        }
        state.add(4, ID, 1, None, false);
        let slots = state.slots(0, &tiling());
        let main = slots[0].1;
        let lower = slots[2].1;
        let t = tiling();
        // Lower stack tile is a pixel nearer the main window's middle.
        assert_eq!(
            state.neighbor(0, main, Some(1), Direction::Right, &t),
            Some(Neighbor::Window(3))
        );
        assert_eq!(
            state.neighbor(0, lower, Some(3), Direction::Left, &t),
            Some(Neighbor::Window(1))
        );
        assert_eq!(
            state.neighbor(0, lower, Some(3), Direction::Right, &t),
            Some(Neighbor::Monitor(1))
        );
        assert_eq!(state.neighbor(0, main, Some(1), Direction::Left, &t), None);
        assert!(state.move_direction(1, main, Direction::Right, &t));
        assert_eq!(state.monitors[0].workspaces[0].tiles, [3, 2, 1]);
        assert!(!state.move_direction(1, lower, Direction::Right, &t));
        assert_eq!(state.locate(1), Some((0, 0)));
        assert_eq!(state.monitors[1].workspaces[0].tiles, [4]);

        state.add(5, ID, 0, None, true);
        let work = state.monitors[0].work;
        let float = Rect {
            left: work.right - 300,
            top: work.top + 50,
            right: work.right,
            bottom: work.top + 350,
        };
        assert!(!state.move_direction(5, float, Direction::Right, &t));
        // A tile on that side doesn't trade places with a floating window.
        assert!(!state.move_direction(5, float, Direction::Left, &t));
        assert_eq!(state.locate(5), Some((0, 0)));
        assert_eq!(state.monitors[0].workspaces[0].tiles, [3, 2, 1]);
    }

    #[test]
    fn a_removed_display_gets_its_windows_back_when_it_returns() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 1, Some(4), false);
        state.add(3, ID, 1, Some(0), true);
        let before = state.clone();
        state.set_displays(&[display("one", 0)]);
        assert_eq!(state.monitors.len(), 1);
        assert_eq!(state.locate(2), Some((0, 4)));
        assert_eq!(state.locate(3), Some((0, 0)));
        assert_eq!(
            state.set_displays(&[display("one", 0), display("two", 1000)]),
            [2, 3]
        );
        assert_eq!(state, before);
    }

    #[test]
    fn switching_directly_between_displays_keeps_both_sets_of_windows_reachable() {
        let both = [display("one", 0), display("two", 1000)];
        let mut state = two_monitors();
        state.add(1, ID, 0, Some(3), false);
        state.add(2, ID, 0, Some(3), true);
        state.switch(0, 0);
        state.add(3, ID, 1, Some(3), false);
        state.switch(1, 0);
        state.set_displays(&both[..1]);
        state.set_floating(3, true);
        state.set_displays(&both[1..]);

        assert!(shown(&state).is_empty());
        state.switch(0, 3);
        let mut visible = shown(&state);
        visible.sort_unstable();
        assert_eq!(visible, [1, 2, 3]);
        assert!(state.is_floating(2) && state.is_floating(3));
        state.send(2, None, 5);
        state.set_displays(&both);
        assert_eq!(state.locate(1), Some((0, 3)));
        assert_eq!(state.locate(2), Some((1, 5)));
        assert_eq!(state.locate(3), Some((1, 3)));
        assert_eq!(state.plan(&tiling()).len(), 3);
    }

    #[test]
    fn a_taller_neighbor_still_comes_next_when_the_gap_closes() {
        let mut state = Workspaces::default();
        let mut right = display("right", 1000);
        right.bounds.top = -200;
        right.work.top = -170;
        state.set_displays(&[
            display("left", -1000),
            display("middle", 0),
            right,
            display("last", 2000),
        ]);
        state.add(1, ID, 1, Some(4), false);
        state.set_displays(&[
            display("last", 1000),
            display("left", -1000),
            display("right", 0),
        ]);
        assert_eq!(state.locate(1), Some((2, 4)));
    }

    #[test]
    fn disconnections_follow_the_previous_screen_order_even_after_a_restart() {
        let mut lower_left = display("lower left", -1000);
        let mut lower_right = display("lower right", 0);
        for screen in [&mut lower_left, &mut lower_right] {
            screen.bounds = screen.bounds.at(screen.bounds.left, 800);
            screen.work = screen.work.at(screen.work.left, 830);
        }
        let mut state = Workspaces::default();
        state.set_displays(&[
            display("upper right", 0),
            lower_right,
            display("upper left", -1000),
            lower_left,
        ]);
        state.add(1, ID, 0, Some(1), true);
        state.add(2, ID, 1, Some(2), false);
        state.add(3, ID, 3, Some(1), false);
        let mut state: Workspaces =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        // Windows made the upper left display primary and put the other one beside it.
        let moved = state.set_displays(&[display("upper left", 0), display("lower left", 1000)]);
        assert_eq!(state.locate(1), Some((1, 1)));
        assert_eq!(state.locate(2), Some((0, 2)));
        assert_eq!(state.locate(3), Some((1, 1)));
        assert!(moved.contains(&1));
        assert!(state.is_floating(1));
    }

    #[test]
    fn a_returning_display_gets_back_its_layouts_and_splits_after_a_restart() {
        let mut state = two_monitors();
        let both = [display("one", 0), display("two", 1000)];
        state.add(9, ID, 0, None, false);
        for id in 1..=4 {
            state.add(id, ID, 1, Some(2), false);
            state.focused(id);
        }
        state.monitors[1].workspaces[2].layout = Some(Layout::Bsp);
        state.resize(1, Some(1), Size::Grow, &tiling());
        state.monitors[1].workspaces[5].layout = Some(Layout::Columns);
        let slots = state.slots(1, &tiling());
        // It can return as the primary, or after the agent restarted.
        state.set_displays(&both[..1]);
        let json = serde_json::to_string(&state).unwrap();
        let mut read: Workspaces = serde_json::from_str(&json).unwrap();
        read.set_displays(&both[..1]);
        read.retain(|_, _| true);
        assert_eq!(
            read.set_displays(&[both[1].clone(), both[0].clone()]),
            [1, 2, 3, 4]
        );
        assert_eq!(read.slots(0, &tiling()), slots);
        assert_eq!(read.monitors[0].workspaces[5].layout, Some(Layout::Columns));
        assert_eq!(read.locate(9), Some((1, 0)));
    }

    #[test]
    fn windows_moved_or_closed_while_a_display_is_away_do_not_return_to_it() {
        let mut state = two_monitors();
        for id in 1..=5 {
            state.add(id, ID, 1, None, false);
        }
        state.set_displays(&[display("one", 0)]);
        state.send(1, None, 6);
        state.remove(2);
        state.add(2, ID, 0, None, false);
        state.set_floating(3, true);
        state.add(6, ID, 0, None, false);
        assert_eq!(
            state.set_displays(&[display("one", 0), display("two", 1000)]),
            [3, 4, 5]
        );
        assert_eq!(state.locate(1), Some((0, 6)));
        assert_eq!(state.locate(2), Some((0, 0)));
        assert_eq!(state.locate(6), Some((0, 0)));
        assert!(state.is_floating(3));
        assert_eq!(state.monitors[1].workspaces[0].tiles, [4, 5]);
        let tree = &state.monitors[1].workspaces[0].tree;
        assert_eq!(tree.windows().collect::<Vec<_>>(), [4, 5]);
    }

    #[test]
    fn each_window_returns_to_its_own_display_in_any_order() {
        let displays = [
            display("one", 0),
            display("two", 1000),
            display("three", 2000),
        ];
        for order in [[0, 2, 1], [0, 1, 2], [1, 2, 0], [2, 0, 1]] {
            let mut state = Workspaces::default();
            state.set_displays(&displays);
            for (monitor, id) in [(0, 1), (1, 2), (2, 3)] {
                state.add(id, ID, monitor, None, false);
            }
            // Three's window stays on one, then follows it to two.
            state.set_displays(&displays[..2]);
            state.set_displays(&displays[1..2]);
            for connected in 1..=3 {
                let mut now: Vec<_> = order[..connected]
                    .iter()
                    .map(|&i| displays[i].clone())
                    .collect();
                if !order[..connected].contains(&1) {
                    now.push(displays[1].clone());
                }
                state.set_displays(&now);
            }
            for (device, id) in [("one", 1), ("two", 2), ("three", 3)] {
                let (monitor, _) = state.locate(id).unwrap();
                assert_eq!(state.monitors[monitor].device, device, "{order:?}");
            }
            assert!(state.disconnected.is_empty());
        }
    }

    #[test]
    fn the_window_in_use_stays_shown_when_its_display_returns() {
        let mut state = two_monitors();
        state.add(1, ID, 1, Some(3), false);
        state.switch(1, 0);
        state.set_displays(&[display("one", 0)]);
        state.focused(1);
        state.set_displays(&[display("one", 0), display("two", 1000)]);
        assert_eq!(state.locate(1), Some((1, 3)));
        assert!(state.is_shown(1));
    }

    #[test]
    fn gather_shows_every_window() {
        let mut state = two_monitors();
        state.add(1, ID, 0, Some(3), false);
        state.add(2, ID, 0, Some(5), true);
        state.switch(0, 0);
        state.gather();
        assert_eq!(shown(&state), [1, 2]);
        assert_eq!(state.plan(&tiling()).len(), 2);
    }

    #[test]
    fn closing_the_focused_window_focuses_the_next_one() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 0, None, false);
        state.focused(1);
        state.focused(2);
        assert_eq!(state.remove(2), Some(Focus::Window(1)));
        assert_eq!(state.remove(1), Some(Focus::Desktop(0)));
        assert_eq!(state.remove(1), None);
    }

    #[test]
    fn only_a_new_sign_in_resets_shown_workspaces_and_ratios() {
        let mut state = two_monitors();
        state.resume(Some(100));
        state.switch(0, 2);
        state.switch(1, 5);
        state.resize(1, None, Size::Grow, &tiling());
        state.cycle_layout(1, Order::Next, &tiling());
        let layout = state.layout(1, &tiling());
        let saved = serde_json::to_vec(&state).unwrap();
        let mut read: Workspaces = serde_json::from_slice(&saved).unwrap();
        read.resume(Some(100));
        assert_eq!(read.monitors[0].active, 2);
        assert_eq!(read.monitors[1].active, 5);
        assert!(read.monitors[1].workspaces[5].ratio.is_some());
        read.resume(Some(200));
        assert!(read.monitors.iter().all(|m| m.active == 0));
        assert_eq!(read.monitors[1].workspaces[5].layout, Some(layout));
        assert_eq!(read.monitors[1].workspaces[5].ratio, None);
    }

    #[test]
    fn a_workspace_without_tiles_resets_its_ratio() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 0, None, false);
        state.add(3, ID, 0, None, true);
        state.resize(0, Some(1), Size::Grow, &tiling());
        state.monitors[0].workspaces[0].sizes.insert(2, 1.5);
        state.remove(1);
        assert!(state.monitors[0].workspaces[0].ratio.is_some());
        let mut floated = state.clone();
        floated.set_floating(2, true);
        assert_eq!(floated.monitors[0].workspaces[0].ratio, None);
        state.send(2, None, 4);
        assert_eq!(state.monitors[0].workspaces[0].ratio, None);
        assert!(state.monitors[0].workspaces[0].sizes.is_empty());
    }

    #[test]
    fn old_saves_resume_only_when_an_assigned_window_survived() {
        let mut state = two_monitors();
        state.add(1, ID, 0, Some(3), false);
        let mut saved = serde_json::to_value(&state).unwrap();
        saved.as_object_mut().unwrap().remove("logon_time");
        let mut read: Workspaces = serde_json::from_value(saved).unwrap();
        read.resume(Some(100));
        assert_eq!(read.monitors[0].active, 3);
        state.retain(|_, _| false);
        state.resume(Some(100));
        assert_eq!(state.monitors[0].active, 0);
    }

    #[test]
    fn a_saved_state_round_trips_and_repairs_itself() {
        let mut state = two_monitors();
        state.add(1, ID, 0, Some(2), false);
        state.add(2, ID, 1, None, true);
        state.cycle_layout(1, Order::Next, &tiling());
        let text = serde_json::to_string(&state).unwrap();
        let mut read: Workspaces = serde_json::from_str(&text).unwrap();
        read.set_displays(&[display("one", 0), display("two", 1000)]);
        assert_eq!(read, state);
        read.monitors[0].workspaces[5].tiles.push(2);
        read.monitors[0].workspaces[6].tiles.push(7);
        read.monitors[1].workspaces.truncate(3);
        read.retain(|id, _| id != 1);
        assert_eq!(read.locate(1), None);
        assert_eq!(read.locate(2), Some((0, 5)));
        assert_eq!(read.locate(7), None);
        assert_eq!(read.monitors[1].workspaces.len(), COUNT);
    }

    #[test]
    fn tiles_clear_the_bar_even_when_windows_reports_the_whole_screen() {
        let mut primary = display("one", 0);
        primary.work = primary.bounds;
        let bar = Rect {
            bottom: 30,
            ..primary.bounds
        };
        primary.include_top_bar(bar);
        primary.include_top_bar(bar);
        let mut other = display("two", 1000);
        other.work = other.bounds;
        other.include_top_bar(bar);

        let mut state = Workspaces::default();
        let bounds = primary.bounds;
        state.set_displays(&[primary, other]);
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 1, None, false);
        let plan = state.plan(&tiling());
        assert_eq!(plan[0].rect.unwrap().top, 38);
        assert_eq!(plan[1].rect.unwrap().top, 8);
        state.toggle_fullscreen(1, plan[0].rect.unwrap(), &tiling());
        assert_eq!(state.plan(&tiling())[0].rect, Some(bounds));
    }

    #[test]
    fn only_the_bars_count_when_nothing_else_reserves_space() {
        let mut screen = display("one", 0);
        screen.work.top = 200;
        let bar = Rect {
            bottom: 30,
            ..screen.bounds
        };
        let below = Rect {
            top: 30,
            ..screen.bounds
        };
        assert_eq!(screen.beside_bars(&[bar]), below);
        // 1517 pixels at 125% are 1213.6 scaled ones.
        for off in [-1, 1] {
            let rounded = Rect {
                right: bar.right + off,
                bottom: 38,
                ..bar
            };
            assert_eq!(screen.beside_bars(&[rounded]).top, 38);
        }
        let popup = Rect {
            left: bar.right - 360,
            ..bar
        };
        assert_eq!(screen.beside_bars(&[popup]), screen.bounds);
        assert_eq!(screen.beside_bars(&[]), screen.bounds);
        assert_eq!(display("two", 1000).beside_bars(&[bar]).top, 0);
    }

    #[test]
    fn bar_uses_physical_edges_and_keeps_larger_reservations() {
        let mut screen = display("above", -1000);
        screen.bounds = screen.bounds.at(-1000, -800);
        screen.work = screen.bounds;
        screen.dpi = 144;
        let bar = Rect {
            bottom: -755,
            ..screen.bounds
        };
        screen.include_top_bar(Rect { right: -100, ..bar });
        screen.include_top_bar(screen.bounds);
        assert_eq!(screen.work, screen.bounds);
        screen.include_top_bar(bar);
        assert_eq!(screen.work.top, -755);
        screen.work.top = -740;
        screen.include_top_bar(bar);
        assert_eq!(screen.work.top, -740);
    }

    #[test]
    fn plans_scale_the_gap_with_the_display() {
        let mut state = Workspaces::default();
        state.set_displays(&[Display {
            dpi: 144,
            ..display("one", 0)
        }]);
        state.add(1, ID, 0, None, false);
        assert_eq!(state.plan(&tiling())[0].rect.unwrap().left, 12);
    }

    #[test]
    fn a_disconnected_monitor_with_too_many_workspaces_is_repaired() {
        let mut state = two_monitors();
        state.add(1, ID, 1, Some(8), false);
        state.add(2, ID, 1, Some(0), false);
        state.monitors[1].workspaces[0].tiles.clear();
        state.monitors[1].workspaces.push(Workspace {
            tiles: vec![2],
            ..Workspace::default()
        });
        state.set_displays(&[display("one", 0)]);
        state.retain(|_, _| true);
        assert_eq!(state.locate(1), Some((0, 8)));
        assert_eq!(state.windows.keys().copied().collect::<Vec<_>>(), [1]);
    }

    #[test]
    fn repairing_focus_history_keeps_the_latest_entry_of_each_window() {
        let mut state = two_monitors();
        state.add(1, ID, 0, None, false);
        state.add(2, ID, 0, None, false);
        state.recent = vec![1, 2, 1, 3];
        state.retain(|_, _| true);
        assert_eq!(state.recent, [1, 2]);
    }

    #[test]
    fn a_plan_lists_every_tile_in_order_with_its_slot() {
        let mut state = two_monitors();
        let tiling = Tiling {
            layout: Layout::Columns,
            gap: 0,
            ..tiling()
        };
        for id in 1..=400 {
            state.add(id, ID, usize::from(id > 200), None, false);
        }
        state.set_minimized(7, true);
        let plan = state.plan(&tiling);
        let ids: Vec<_> = plan.iter().map(|p| p.window).collect();
        assert_eq!(ids, (1..=400).collect::<Vec<_>>());
        for (monitor, range) in [(0, 1..=200), (1, 201..=400)] {
            let slots = state.slots(monitor, &tiling);
            for id in range {
                let slot = slots.iter().find(|&&(t, _)| t == id).map(|&(_, r)| r);
                assert_eq!(plan[id as usize - 1].rect, slot);
            }
        }
        assert_eq!(plan[6].rect, None);
    }

    #[test]
    fn an_earlier_layout_catches_up_with_windows_and_displays() {
        let mut now = two_monitors();
        now.add(1, ID, 0, Some(3), false);
        now.add(2, ID, 0, Some(5), false);
        now.add(3, ID, 1, Some(2), true);
        let mut before = now.clone();
        now.gather();
        now.remove(2);
        now.add(4, ID, 0, None, true);
        now.set_minimized(1, true);
        now.set_displays(&[display("one", 0)]);
        before.catch_up(&now);
        assert_eq!(before.monitors.len(), 1);
        assert_eq!(before.locate(1), Some((0, 3)));
        assert_eq!(before.locate(2), None);
        assert_eq!(before.locate(3), Some((0, 2)));
        assert_eq!(before.locate(4), Some((0, 5)));
        assert!(before.is_floating(4));
        assert!(before.windows[&1].minimized);
        assert_eq!(before.monitors[0].active, 5);
    }
}
