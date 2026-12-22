//! Resizing stops at neighbors. A dragged preview can cross them.
mod divider;

use super::{Direction, Id, MIN_HEIGHT, MIN_WIDTH, Rect, Space, placement};
use crate::theme::GAP;

pub use divider::SharedDivider;

const CLEARANCE: f32 = GAP - 0.001;

impl Rect {
    pub fn intersects(self, other: Self) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

impl Space {
    pub fn has_floats(&self) -> bool {
        !self.floats.is_empty()
    }

    /// Evaluate the requested drop from the current arrangement. Excluding the
    /// moving region leaves at least its original footprint available.
    pub fn move_float(&mut self, id: Id, position: [f32; 2], area: Rect) {
        self.move_float_near(id, position, area, None);
    }

    /// For a blocked drag, optionally favor the previous landing by a margin
    /// in logical pixels. A free destination always takes precedence.
    pub fn move_float_near(
        &mut self,
        id: Id,
        [x, y]: [f32; 2],
        area: Rect,
        preference: Option<(Rect, f32)>,
    ) {
        if !self.floating(id) || !x.is_finite() || !y.is_finite() {
            return;
        }
        let mut obstacles = self.settled_frames(area);
        obstacles.retain(|(key, _)| *key != id);
        let request = Rect {
            x,
            y,
            ..self.frames[&id]
        };
        if let Some(r) = placement::nearest(request, area, &obstacles, GAP, preference) {
            self.frames.insert(id, r);
        }
    }

    pub fn resize_float(&mut self, id: Id, dir: Direction, delta: f32, area: Rect) {
        if !self.floating(id) || !delta.is_finite() {
            return;
        }
        let frames = self.settled_frames(area);
        let r = self.frames[&id];
        let neighbors = frames
            .into_iter()
            .filter_map(|(key, o)| (key != id).then_some(o));
        let limits = r.resize_limits(dir, area, neighbors);
        self.frames.insert(
            id,
            r.with_edge_delta(dir, delta.clamp(limits[0], limits[1])),
        );
    }
}

impl Rect {
    /// Signed motion in canvas coordinates, with positive deltas right or down.
    fn resize_limits(
        self,
        dir: Direction,
        area: Rect,
        obstacles: impl Iterator<Item = Rect>,
    ) -> [f32; 2] {
        let r = self;
        let horizontal = dir.horizontal();
        let sign = if dir.leading() { -1. } else { 1. };
        let distance = |o: Rect| sign * (o.edge(dir.opposite()) - r.edge(dir));
        let boundary = sign * (area.edge(dir) - r.edge(dir));
        let grow = obstacles
            .filter(|o| {
                if horizontal {
                    r.y < o.y + o.h + CLEARANCE && o.y < r.y + r.h + CLEARANCE
                } else {
                    r.x < o.x + o.w + CLEARANCE && o.x < r.x + r.w + CLEARANCE
                }
            })
            .map(distance)
            .filter(|d| *d >= 0.)
            .map(|d| d - GAP)
            .fold(boundary, f32::min)
            .max(0.);

        let shrink = if horizontal {
            r.w - MIN_WIDTH
        } else {
            r.h - MIN_HEIGHT
        }
        .max(0.);
        if dir.leading() {
            [-grow, shrink]
        } else {
            [-shrink, grow]
        }
    }

    fn with_edge_delta(mut self, dir: Direction, delta: f32) -> Self {
        use Direction::*;
        match dir {
            Left => {
                self.x += delta;
                self.w -= delta;
            }
            Right => self.w += delta,
            Up => {
                self.y += delta;
                self.h -= delta;
            }
            Down => self.h += delta,
        }
        self
    }
}
