//! Persistent region positions. Computing frames never changes remembered sizes.
use std::collections::{HashMap, HashSet};

use super::tree::{Direction, Rect, RegionId, Tree};

/// Available space in logical pixels, excluding outer padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub bounds: Rect,
    pub gap: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// Restore a reserved slot or split the largest tile along its longer axis.
    Auto,
    Beside(RegionId, Direction),
}

const EPSILON: f32 = 0.001;
pub const MIN_WIDTH: f32 = 144.;
pub const MIN_HEIGHT: f32 = 96.;

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Layout {
    tiles: Tree,
    // Stable placement order. Changing focus must never change layout.
    floats: Vec<RegionId>,
    // Retain the last free frame even when a region is tiled again.
    frames: HashMap<RegionId, Rect>,
    pseudo: HashSet<RegionId>,
    focus: Option<RegionId>,
    maximized: bool,
}

impl Rect {
    pub fn contains(self, [x, y]: [f32; 2]) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }

    pub fn centered(self, w: f32, h: f32) -> Self {
        let w = w.clamp(0., self.w);
        let h = h.clamp(0., self.h);
        Self {
            x: self.x + (self.w - w) / 2.,
            y: self.y + (self.h - h) / 2.,
            w,
            h,
        }
    }

    fn constrained(self, area: Self) -> Self {
        Self {
            w: self.w.max(MIN_WIDTH),
            h: self.h.max(MIN_HEIGHT),
            ..self
        }
        .fit_inside(area)
    }

    fn fit_inside(self, area: Self) -> Self {
        let w = self.w.min(area.w);
        let h = self.h.min(area.h);
        Self {
            w,
            h,
            x: self.x.clamp(area.x, area.x + (area.w - w)),
            y: self.y.clamp(area.y, area.y + (area.h - h)),
        }
    }
}

impl Layout {
    pub fn focused(&self) -> Option<RegionId> {
        self.focus
    }

    pub fn maximized(&self) -> bool {
        self.maximized
    }

    pub fn floating(&self, id: RegionId) -> bool {
        self.floats.contains(&id)
    }

    /// An initial split has no dependency on the window size.
    pub fn split(first: RegionId, side: Direction, second: RegionId) -> Self {
        Self {
            tiles: Tree::split(first, side, second),
            focus: Some(second),
            ..Self::default()
        }
    }

    pub fn ids(&self) -> Vec<RegionId> {
        let mut ids = self.tiles.ids();
        ids.extend(&self.floats);
        ids
    }

    pub fn focus(&mut self, id: RegionId) {
        if !self.floating(id) && !self.tiles.contains(id) {
            return;
        }
        self.focus = Some(id);
    }

    pub fn toggle_maximized(&mut self) {
        self.maximized = self.focus.is_some() && !self.maximized;
    }

    /// Visible regions in placement order. Focus never changes that order.
    pub fn frames(&self, Surface { bounds: area, gap }: Surface) -> Vec<(RegionId, Rect)> {
        if self.maximized
            && let Some(id) = self.focus
        {
            return vec![(id, area)];
        }
        self.layout_all(area, gap)
    }

    fn layout_all(&self, area: Rect, gap: f32) -> Vec<(RegionId, Rect)> {
        let mut layout = self.tiled_frames(area, gap);
        for &id in &self.floats {
            place(id, self.frames[&id], area, gap, &mut layout);
        }
        layout
    }

    fn tiled_frames(&self, area: Rect, gap: f32) -> Vec<(RegionId, Rect)> {
        let mut layout = self.tiles.layout(area, gap);
        for (id, r) in &mut layout {
            if self.pseudo.contains(id) {
                let size = self
                    .frames
                    .get(id)
                    .copied()
                    .unwrap_or_else(|| area.centered(440., 290.));
                *r = r.centered(size.w, size.h);
            }
        }
        layout
    }

    /// Insert beside a tiled target. Moving a floating view back into the tree
    /// keeps its last free position for the next toggle.
    pub fn dock(&mut self, id: RegionId, placement: Placement, area: Rect) {
        let (target, side) = match placement {
            Placement::Auto => (None, None),
            Placement::Beside(target, direction) => (Some(target), Some(direction)),
        };
        self.insert(id, target, side, area);
    }

    fn insert(
        &mut self,
        id: RegionId,
        target: Option<RegionId>,
        side: Option<Direction>,
        area: Rect,
    ) {
        self.maximized = false;
        self.floats.retain(|v| *v != id);
        self.tiles.insert(id, target, side, area);
        self.focus = Some(id);
    }

    /// Lift a tile without stretching its neighbors into the exposed space.
    pub fn lift(&mut self, id: RegionId, rect: Rect) {
        if !self.floating(id) {
            self.tiles.reserve(id);
        }
        self.place_float(id, rect);
    }

    /// Remove the old slot, allowing its siblings to expand.
    pub fn float(&mut self, id: RegionId, rect: Rect) {
        if !self.floating(id) {
            self.tiles.remove(id);
        }
        self.place_float(id, rect);
    }

    fn place_float(&mut self, id: RegionId, rect: Rect) {
        self.maximized = false;
        self.frames.insert(id, rect);
        if !self.floating(id) {
            self.pseudo.remove(&id);
            self.floats.push(id);
        }
        self.focus = Some(id);
    }

    pub fn remove(&mut self, id: RegionId) {
        self.tiles.remove(id);
        self.pseudo.remove(&id);
        self.floats.retain(|v| *v != id);
        self.frames.remove(&id);
        if self.focus == Some(id) {
            self.maximized = false;
            self.focus = self
                .floats
                .last()
                .copied()
                .or_else(|| self.tiles.ids().pop());
        }
    }

    pub fn toggle_float(&mut self, surface: Surface) {
        let area = surface.bounds;
        let Some(id) = self.focus else { return };
        if self.floating(id) {
            let r = self.frames[&id].constrained(area);
            let target = self
                .tiles
                .layout(area, 0.)
                .into_iter()
                .find(|(_, t)| t.contains([r.x + r.w * 0.5, r.y + r.h * 0.5]))
                .map(|(i, _)| i);
            self.insert(id, target, None, area);
        } else {
            let r = self
                .frames
                .get(&id)
                .copied()
                .unwrap_or_else(|| area.centered(area.w * 0.38, area.h * 0.44));
            self.lift(id, r.constrained(area));
            self.settle(surface);
        }
    }

    /// Center a smaller frame within the focused tile without changing its split.
    pub fn toggle_pseudo(&mut self) {
        if let Some(id) = self.focus
            && self.tiles.contains(id)
            && !self.pseudo.remove(&id)
        {
            self.pseudo.insert(id);
        }
    }

    /// Restore remembered positions, or start inside each former tile.
    pub fn float_all(&mut self, surface: Surface) {
        let area = surface.bounds;
        let focused = self.focus;
        self.maximized = false;
        for (id, slot) in self.tiles.layout(area, 0.) {
            let rect = self
                .frames
                .get(&id)
                .copied()
                .unwrap_or_else(|| slot.centered(slot.w * 0.8, slot.h * 0.8));
            self.place_float(id, rect.constrained(area));
        }
        self.tiles = Tree::default();
        self.settle(surface);
        if let Some(id) = focused {
            self.focus(id)
        }
    }

    pub fn tile_all(&mut self, surface: Surface) {
        let area = surface.bounds;
        self.pseudo.clear();
        self.maximized = false;
        if self.floats.is_empty() {
            self.tiles.reflow(area);
        } else {
            self.tiles = Tree::from_frames(self.settled_frames(surface), area);
            self.floats.clear();
        }
    }

    /// Commit display positions after adding or transferring regions. Merely
    /// resizing the host window leaves their remembered positions intact.
    pub fn settle(&mut self, surface: Surface) {
        if !self.has_floats() {
            return;
        }
        self.settled_frames(surface);
    }

    fn settled_frames(&mut self, surface: Surface) -> Vec<(RegionId, Rect)> {
        let area = surface.bounds;
        let tiles = self.tiled_frames(area, surface.gap);
        let frames = self.layout_all(area, surface.gap);
        for (index, &(id, rect)) in frames.iter().enumerate() {
            if index >= tiles.len() {
                self.frames.insert(id, rect);
            } else if tiles[index].1 != rect {
                self.pseudo.remove(&id);
                self.tiles.reserve(id);
                self.floats.push(id);
                self.frames.insert(id, rect);
            }
        }
        frames
    }

    pub fn floating_frame(&self, id: RegionId) -> Option<Rect> {
        self.frames.get(&id).copied().filter(|_| self.floating(id))
    }

    pub fn move_to_edge(&mut self, id: RegionId, dir: Direction) {
        self.tiles.move_to_edge(id, dir)
    }

    pub fn toggle_split(&mut self) {
        if let Some(id) = self.focus {
            self.tiles.toggle_split(id)
        }
    }

    pub fn swap_split(&mut self) {
        if let Some(id) = self.focus {
            self.tiles.swap_split(id)
        }
    }

    pub fn balance(&mut self) {
        self.tiles.balance()
    }

    pub fn swap(&mut self, a: RegionId, b: RegionId) {
        self.tiles.swap(a, b)
    }

    pub fn resize(&mut self, id: RegionId, dir: Direction, delta: f32, surface: Surface) {
        let area = surface.bounds;
        if !delta.is_finite() {
            return;
        }
        if self.floating(id) {
            self.resize_float(id, dir, delta, surface);
        } else {
            self.tiles.resize(id, dir, delta, area)
        }
    }

    pub fn neighbor(&self, id: RegionId, dir: Direction, surface: Surface) -> Option<RegionId> {
        let area = surface.bounds;
        if let Some(next) = self.tiles.neighbor(id, dir, area) {
            return Some(next);
        }
        let frames = self.layout_all(area, surface.gap);
        let center = |r: Rect| [r.x + r.w * 0.5, r.y + r.h * 0.5];
        let [x, y] = center(frames.iter().find(|(i, _)| *i == id)?.1);
        frames
            .into_iter()
            .filter_map(|(key, r)| {
                let [u, v] = center(r);
                let (along, across) = match dir {
                    Direction::Left => (x - u, y - v),
                    Direction::Right => (u - x, y - v),
                    Direction::Up => (y - v, x - u),
                    Direction::Down => (v - y, x - u),
                };
                (along > 0.).then_some((key, along + across.abs() * 2.))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|p| p.0)
    }
}

impl Rect {
    pub fn intersects(self, other: Self) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

impl Layout {
    fn has_floats(&self) -> bool {
        !self.floats.is_empty()
    }

    /// Evaluate the requested drop from the current arrangement. Excluding the
    /// moving region leaves at least its original footprint available.
    pub fn move_float(&mut self, id: RegionId, [x, y]: [f32; 2], surface: Surface) {
        let area = surface.bounds;
        if !self.floating(id) || !x.is_finite() || !y.is_finite() {
            return;
        }
        let mut obstacles = self.settled_frames(surface);
        obstacles.retain(|(key, _)| *key != id);
        let request = Rect {
            x,
            y,
            ..self.frames[&id]
        };
        if let Some(r) = nearest(request, area, &obstacles, surface.gap) {
            self.frames.insert(id, r);
        }
    }

    fn travel(&mut self, id: RegionId, dir: Direction, surface: Surface) -> f32 {
        let area = surface.bounds;
        use Direction::*;
        let clearance = surface.gap - EPSILON;
        let frames = self.settled_frames(surface);
        let r = self.frames[&id];
        let horizontal = matches!(dir, Left | Right);
        let distance = |o: Rect| match dir {
            Left => r.x - o.x - o.w,
            Right => o.x - r.x - r.w,
            Up => r.y - o.y - o.h,
            Down => o.y - r.y - r.h,
        };
        let boundary = match dir {
            Left => r.x - area.x,
            Right => area.x + area.w - r.x - r.w,
            Up => r.y - area.y,
            Down => area.y + area.h - r.y - r.h,
        };
        frames
            .into_iter()
            .filter_map(|(key, o)| (key != id).then_some(o))
            .filter(|o| {
                if horizontal {
                    r.y < o.y + o.h + clearance && o.y < r.y + r.h + clearance
                } else {
                    r.x < o.x + o.w + clearance && o.x < r.x + r.w + clearance
                }
            })
            .map(distance)
            .filter(|d| *d >= 0.)
            .map(|d| d - surface.gap)
            .fold(boundary, f32::min)
            .max(0.)
    }

    fn resize_float(&mut self, id: RegionId, dir: Direction, delta: f32, surface: Surface) {
        use Direction::*;
        if !self.floating(id) || !delta.is_finite() {
            return;
        }
        let limit = self.travel(id, dir, surface);
        let mut r = self.frames[&id];
        let shrink = match dir {
            Left | Right => (r.w - MIN_WIDTH).max(0.),
            Up | Down => (r.h - MIN_HEIGHT).max(0.),
        };
        let growth = if matches!(dir, Left | Up) {
            -delta
        } else {
            delta
        };
        let d = growth.clamp(-shrink, limit.max(0.));
        match dir {
            Left => {
                r.x -= d;
                r.w += d
            }
            Right => r.w += d,
            Up => {
                r.y -= d;
                r.h += d
            }
            Down => r.h += d,
        }
        self.frames.insert(id, r);
    }
}

/// Find the nearest free origin for this exact size. Most pointer positions
/// are already clear. On collision, scan vertical gaps at each obstacle edge.
fn nearest(frame: Rect, area: Rect, obstacles: &[(RegionId, Rect)], gap: f32) -> Option<Rect> {
    let r = frame.fit_inside(area);
    let pad = (gap - EPSILON).max(0.);
    let blocked = |x, o: Rect| x < o.x + o.w + pad && o.x < x + r.w + pad;
    if !obstacles
        .iter()
        .any(|&(_, o)| blocked(r.x, o) && r.y < o.y + o.h + pad && o.y < r.y + r.h + pad)
    {
        return Some(r);
    }
    let mut rows: Vec<_> = obstacles.iter().map(|&(_, o)| o).collect();
    rows.sort_unstable_by(|a, b| a.y.total_cmp(&b.y));
    let xs =
        std::iter::once(r.x).chain(rows.iter().flat_map(|o| [o.x - r.w - gap, o.x + o.w + gap]));
    let mut best = None;
    let mut distance = f32::INFINITY;
    for x in xs.filter(|x| *x >= area.x && *x <= area.x + (area.w - r.w)) {
        let mut top = area.y;
        let bottom = area.y + (area.h - r.h);
        let mut consider = |low: f32, high: f32| {
            if low > high + pad.min(EPSILON) {
                return;
            }
            let y = r.y.clamp(low, high.max(low));
            let score = (x - r.x).powi(2) + (y - r.y).powi(2);
            if score < distance {
                distance = score;
                best = Some(Rect { x, y, ..r });
            }
        };
        for &o in &rows {
            if blocked(x, o) {
                consider(top, o.y - gap - r.h);
                top = top.max(o.y + o.h + gap);
                if top > bottom {
                    break;
                }
            }
        }
        consider(top, bottom);
    }
    best
}

/// Only a new region or a smaller host can run out of room. Try a smaller
/// footprint before sharing the largest frame. Never repack a drag.
fn place(id: RegionId, frame: Rect, area: Rect, gap: f32, placed: &mut Vec<(RegionId, Rect)>) {
    let small = frame.centered(MIN_WIDTH, MIN_HEIGHT);
    let destination = nearest(frame, area, placed, gap)
        .or_else(|| nearest(small, area, placed, gap))
        .unwrap_or_else(|| {
            let (_, slot) = placed
                .iter_mut()
                .max_by(|a, b| (a.1.w * a.1.h).total_cmp(&(b.1.w * b.1.h)))
                .expect("a frame always fits an empty canvas");
            let mut other = *slot;
            if slot.w >= slot.h {
                let gutter = gap.min(slot.w * 0.25);
                slot.w = (slot.w - gutter) * 0.5;
                other.w = slot.w;
                other.x += slot.w + gutter;
            } else {
                let gutter = gap.min(slot.h * 0.25);
                slot.h = (slot.h - gutter) * 0.5;
                other.h = slot.h;
                other.y += slot.h + gutter;
            }
            other.centered(frame.w, frame.h)
        });
    placed.push((id, destination));
}
