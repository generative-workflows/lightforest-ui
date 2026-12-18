//! Stationary neighbors for a single gesture. All coordinates are surface-local.
//! Use the original pointer delta on every event, so a snap never accumulates.
mod pocket;
#[cfg(test)]
mod tests;

use super::{Direction, Rect};
use crate::theme::GAP;

const REACH: f32 = 5.;

pub struct SnapTargets {
    area: Rect,
    neighbors: Vec<Rect>,
}

impl SnapTargets {
    /// Supply the visible frames, excluding the region being dragged.
    pub fn new(area: Rect, neighbors: impl IntoIterator<Item = Rect>) -> Self {
        Self {
            area,
            neighbors: neighbors.into_iter().collect(),
        }
    }

    /// Return adjusted movement and up to two one-pixel guide lines.
    /// With no resize handles, align both edges and the center of the moving frame.
    /// When resizing, only the moving edges can attract a guide.
    pub fn align(
        &self,
        frame: Rect,
        mut delta: [f32; 2],
        handles: [Option<Direction>; 2],
    ) -> ([f32; 2], [Option<Rect>; 2]) {
        let mut guides = [None; 2];
        let moving = handles == [None, None];
        for axis in 0..2 {
            if !moving && handles[axis].is_none() {
                continue;
            }
            let span = |r: Rect| if axis == 0 { (r.x, r.w) } else { (r.y, r.h) };
            let (start, length) = span(frame);
            let (low, size) = span(self.area);
            let leading = matches!(handles[axis], Some(Direction::Left | Direction::Up));
            let mut best = REACH + 1.;
            for other in self.neighbors.iter().chain([&self.area]) {
                let (origin, extent) = span(*other);
                let end = origin + extent;
                let mut consider = |edge: f32, line: f32| {
                    let correction = line - edge - delta[axis];
                    if correction.abs() <= REACH && correction.abs() < best.abs() {
                        best = correction;
                        guides[axis] = Some(if axis == 0 {
                            Rect {
                                x: line,
                                w: 1.,
                                ..self.area
                            }
                        } else {
                            Rect {
                                y: line,
                                h: 1.,
                                ..self.area
                            }
                        });
                    }
                };
                if moving || leading {
                    consider(start, origin);
                    if end + GAP + length <= low + size {
                        consider(start, end + GAP);
                    }
                }
                if moving || !leading {
                    consider(start + length, end);
                    if origin - GAP - length >= low {
                        consider(start + length, origin - GAP);
                    }
                }
                if moving {
                    consider(start + length * 0.5, origin + extent * 0.5);
                }
            }
            if guides[axis].is_some() {
                delta[axis] += best;
            }
        }
        (delta, guides)
    }
}
