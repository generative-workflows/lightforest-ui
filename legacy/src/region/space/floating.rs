//! Resizing stops at neighbors. A dragged preview can cross them.
use super::{Direction, Id, MIN_HEIGHT, MIN_WIDTH, Rect, Space, placement};
use crate::theme::GAP;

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
    pub fn move_float(&mut self, id: Id, [x, y]: [f32; 2], area: Rect) {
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
        if let Some(r) = placement::nearest(request, area, &obstacles, GAP) {
            self.frames.insert(id, r);
        }
    }

    fn travel(&mut self, id: Id, dir: Direction, area: Rect) -> f32 {
        use Direction::*;
        let frames = self.settled_frames(area);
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
                    r.y < o.y + o.h + CLEARANCE && o.y < r.y + r.h + CLEARANCE
                } else {
                    r.x < o.x + o.w + CLEARANCE && o.x < r.x + r.w + CLEARANCE
                }
            })
            .map(distance)
            .filter(|d| *d >= 0.)
            .map(|d| d - GAP)
            .fold(boundary, f32::min)
            .max(0.)
    }

    pub fn resize_float(&mut self, id: Id, dir: Direction, delta: f32, area: Rect) {
        use Direction::*;
        if !self.floating(id) || !delta.is_finite() {
            return;
        }
        let limit = self.travel(id, dir, area);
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
