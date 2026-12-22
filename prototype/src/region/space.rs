//! Non-overlapping geometry for one surface. The host keeps view ownership,
//! key bindings, focus handles and workspace switching outside the layout.
mod assist;
mod floating;
mod placement;
#[cfg(test)]
mod tests;

use super::tiles::{Direction, Id, Rect, Tiles};
use crate::theme::GAP;
use std::collections::{HashMap, HashSet};

pub use assist::{SnapOffer, SnapSettings, SnapTargets};
pub use floating::SharedDivider;

const MIN_WIDTH: f32 = 144.;
const MIN_HEIGHT: f32 = 96.;

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Space {
    tiles: Tiles,
    // Stable placement order. Changing focus must never change layout.
    floats: Vec<Id>,
    frames: HashMap<Id, Rect>,
    pseudo: HashSet<Id>,
    focus: Option<Id>,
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

    pub fn constrained(self, area: Self) -> Self {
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

impl Space {
    pub fn focused(&self) -> Option<Id> {
        self.focus
    }
    pub fn maximized(&self) -> bool {
        self.maximized
    }
    pub fn floating(&self, id: Id) -> bool {
        self.floats.contains(&id)
    }
    pub fn ids(&self) -> Vec<Id> {
        let mut ids = self.tiles.ids();
        ids.extend(&self.floats);
        ids
    }
    pub fn focus(&mut self, id: Id) {
        if !self.floating(id) && !self.tiles.contains(id) {
            return;
        }
        self.focus = Some(id);
    }
    pub fn maximize(&mut self) {
        self.maximized = self.focus.is_some() && !self.maximized;
    }
    pub fn layout(&self, area: Rect, gap: f32) -> Vec<(Id, Rect)> {
        if self.maximized
            && let Some(id) = self.focus
        {
            return vec![(id, area)];
        }
        self.layout_all(area, gap)
    }
    fn layout_all(&self, area: Rect, gap: f32) -> Vec<(Id, Rect)> {
        let mut layout = self.tiled_frames(area, gap);
        for &id in &self.floats {
            placement::place(id, self.frames[&id], area, gap, &mut layout);
        }
        layout
    }

    fn tiled_frames(&self, area: Rect, gap: f32) -> Vec<(Id, Rect)> {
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
    pub fn dock(&mut self, id: Id, target: Option<Id>, side: Option<Direction>, area: Rect) {
        self.maximized = false;
        self.floats.retain(|v| *v != id);
        self.tiles.insert(id, target, side, area);
        self.focus = Some(id);
    }
    /// Lift a tile without stretching its neighbors into the exposed space.
    pub fn lift(&mut self, id: Id, rect: Rect) {
        if !self.floating(id) {
            self.tiles.reserve(id);
        }
        self.place_float(id, rect);
    }

    pub fn float(&mut self, id: Id, rect: Rect) {
        if !self.floating(id) {
            self.tiles.remove(id);
        }
        self.place_float(id, rect);
    }

    fn place_float(&mut self, id: Id, rect: Rect) {
        self.maximized = false;
        self.frames.insert(id, rect);
        if !self.floating(id) {
            self.pseudo.remove(&id);
            self.floats.push(id);
        }
        self.focus = Some(id);
    }
    pub fn remove(&mut self, id: Id) {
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
    pub fn toggle_float(&mut self, area: Rect) {
        let Some(id) = self.focus else { return };
        if self.floating(id) {
            let r = self.frames[&id].constrained(area);
            let target = self
                .tiles
                .layout(area, 0.)
                .into_iter()
                .find(|(_, t)| t.contains([r.x + r.w * 0.5, r.y + r.h * 0.5]))
                .map(|(i, _)| i);
            self.dock(id, target, None, area);
        } else {
            let r = self
                .frames
                .get(&id)
                .copied()
                .unwrap_or_else(|| area.centered(area.w * 0.38, area.h * 0.44));
            self.lift(id, r.constrained(area));
            self.settle(area);
        }
    }
    pub fn toggle_pseudo(&mut self) {
        if let Some(id) = self.focus
            && self.tiles.contains(id)
            && !self.pseudo.remove(&id)
        {
            self.pseudo.insert(id);
        }
    }
    /// Grow one visible region without moving any of its neighbors.
    pub fn fill_available(&mut self, id: Id, area: Rect) {
        if self.maximized || !(self.floating(id) || self.tiles.contains(id)) {
            return;
        }
        let mut frames = self.settled_frames(area);
        let Some(index) = frames.iter().position(|(key, _)| *key == id) else {
            return;
        };
        let (_, frame) = frames.swap_remove(index);
        let filled = placement::fill(frame, area, &mut frames, GAP);
        if filled.w > frame.w + 0.001 || filled.h > frame.h + 0.001 {
            self.lift(id, filled);
        }
    }

    /// Restore remembered positions, or start inside each former tile.
    pub fn float_all(&mut self, area: Rect) {
        let focused = self.focus;
        self.maximized = false;
        for (id, slot) in self.tiles.layout(area, 0.) {
            let rect = self
                .frames
                .get(&id)
                .copied()
                .unwrap_or_else(|| slot.centered(slot.w * 0.8, slot.h * 0.8).constrained(area));
            self.place_float(id, rect.fit_inside(area));
        }
        self.tiles = Tiles::default();
        self.settle(area);
        if let Some(id) = focused {
            self.focus(id)
        }
    }

    /// Solve the visible arrangement once. Repeating Tile on a tiled workspace
    /// preserves manual divider adjustments and the existing split hierarchy.
    pub fn tile_all(&mut self, area: Rect) {
        self.maximized = false;
        if self.has_floats() {
            let visible = self.layout_all(area, GAP);
            // Remember both sides of a mixed layout for Float All.
            self.frames.extend(visible.iter().copied());
            self.tiles = Tiles::from_frames(visible, area);
            self.floats.clear();
        }
        self.pseudo.clear();
    }

    /// Commit display positions after adding or transferring regions. Merely
    /// resizing the host window leaves their remembered positions intact.
    pub fn settle(&mut self, area: Rect) {
        if !self.has_floats() {
            return;
        }
        self.settled_frames(area);
    }

    fn settled_frames(&mut self, area: Rect) -> Vec<(Id, Rect)> {
        let tiles = self.tiled_frames(area, GAP);
        let frames = self.layout_all(area, GAP);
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

    pub fn floating_frame(&self, id: Id) -> Option<Rect> {
        self.frames.get(&id).copied().filter(|_| self.floating(id))
    }
    pub fn move_to_edge(&mut self, id: Id, dir: Direction) {
        self.tiles.move_to_edge(id, dir)
    }
    pub fn has_edge(&self, id: Id, dir: Direction, area: Rect) -> bool {
        self.tiles.neighbor(id, dir, area).is_some()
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
    pub fn swap(&mut self, a: Id, b: Id) {
        self.tiles.swap(a, b)
    }
    pub fn resize(&mut self, id: Id, dir: Direction, delta: f32, area: Rect) {
        if !delta.is_finite() {
            return;
        }
        if self.floating(id) {
            self.resize_float(id, dir, delta, area);
        } else {
            self.tiles.resize(id, dir, delta, area)
        }
    }
    pub fn neighbor(&self, id: Id, dir: Direction, area: Rect) -> Option<Id> {
        if let Some(next) = self.tiles.neighbor(id, dir, area) {
            return Some(next);
        }
        let frames = self.layout_all(area, GAP);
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
