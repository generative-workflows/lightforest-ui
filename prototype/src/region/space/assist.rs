//! Stationary neighbors for a single gesture. All coordinates are surface-local.
//! Use the original pointer delta on every event, so a snap never accumulates.
mod pocket;
mod settings;
#[cfg(test)]
mod tests;

use super::{Direction, Rect};
use crate::theme::GAP;

pub use settings::SnapSettings;

/// A pointer-directed fit. When two neighbors offer different sizes in one
/// gap, the pointer selects one and the other stays available to switch to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapOffer {
    pub slot: Rect,
    pub alternate: Option<Rect>,
}

pub struct SnapTargets {
    area: Rect,
    neighbors: Vec<Rect>,
    settings: SnapSettings,
}

impl SnapTargets {
    /// Supply the visible frames, excluding the region being dragged.
    pub fn new(area: Rect, neighbors: impl IntoIterator<Item = Rect>) -> Self {
        Self {
            area,
            neighbors: neighbors.into_iter().collect(),
            settings: SnapSettings::default(),
        }
    }

    /// Keep the same thresholds from pointer down through release.
    pub fn with_settings(mut self, settings: SnapSettings) -> Self {
        self.settings = settings;
        self
    }

    pub fn settings(&self) -> &SnapSettings {
        &self.settings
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
            // Track the closest candidate on each side. Two overlapping
            // attraction bands must both release at their midpoint.
            let mut nearest = [(f32::INFINITY, 0.); 2];
            for other in self.neighbors.iter().chain([&self.area]) {
                let (origin, extent) = span(*other);
                let end = origin + extent;
                let mut consider = |edge: f32, line: f32| {
                    // A neighbor flush with the canvas can also supply a perimeter line.
                    if line <= low || line >= low + size {
                        return;
                    }
                    let correction = line - edge - delta[axis];
                    let closest = &mut nearest[usize::from(correction > 0.)];
                    if correction.abs() < closest.0.abs() {
                        *closest = (correction, line);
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
            let [(left, _), (right, _)] = nearest;
            let (offset, line) = nearest[usize::from(right.abs() < left.abs())];
            let reach = self.settings.alignment_reach;
            let band = reach + self.settings.alignment_falloff.max(0.);
            let radius = band.min((left.abs() + right.abs()) * 0.5);
            let distance = offset.abs();
            if reach <= 0. || distance > radius {
                continue;
            }
            let hold = reach * (radius / band);
            if distance <= hold {
                delta[axis] += offset;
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
            } else {
                // Only a true alignment draws a guide. Keep fractional motion.
                delta[axis] += offset.signum() * hold * (radius - distance) / (radius - hold);
            }
        }
        (delta, guides)
    }
}
