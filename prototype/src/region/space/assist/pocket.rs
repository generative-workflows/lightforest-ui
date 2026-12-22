mod hover;

use super::{GAP, Rect, SnapSettings, SnapTargets};
use crate::region::space::{MIN_HEIGHT, MIN_WIDTH};

impl SnapTargets {
    /// Fit a bounded hole or extend a row or column along a canvas edge.
    /// The same target is used for the outline and for placement.
    pub fn pocket(&self, frame: Rect) -> Option<Rect> {
        self.pocket_near(frame, None)
    }

    /// Keep a valid center fit across close ties between full and partial fits.
    pub fn pocket_near(&self, frame: Rect, previous: Option<Rect>) -> Option<Rect> {
        let x = frame.x + frame.w * 0.5;
        let y = frame.y + frame.h * 0.5;
        if !self.area.contains([x, y]) || self.neighbors.len() < 2 {
            return None;
        }
        let distance = |r: Rect| {
            let dx = x - (r.x + r.w * 0.5);
            let dy = y - (r.y + r.h * 0.5);
            dx.hypot(dy)
        };

        let settings = &self.settings;
        let scale = settings.min_fit_scale..=settings.max_fit_scale;
        let rank = |r| {
            distance(r)
                - if previous == Some(r) {
                    settings.switch_margin
                } else {
                    0.
                }
        };
        self.gaps_at([x, y])
            .filter_map(|(r, walls)| {
                let sx = r.w / frame.w;
                let sy = r.h / frame.h;
                // Require a deliberate approach to the center. Open canvas and
                // thin strips should never capture an ordinary alignment drag.
                (walls >= 2
                    && r.w >= MIN_WIDTH
                    && r.h >= MIN_HEIGHT
                    && scale.contains(&sx)
                    && scale.contains(&sy)
                    && sx.max(sy) <= settings.aspect_tolerance * sx.min(sy)
                    && distance(r)
                        <= (settings.gap_reach_fraction * r.w.min(r.h))
                            .min(settings.gap_reach_limit))
                .then_some(r)
            })
            .chain(self.extensions(frame))
            .min_by(|a, b| rank(*a).total_cmp(&rank(*b)))
    }

    fn gaps_at(&self, [x, y]: [f32; 2]) -> impl Iterator<Item = (Rect, usize)> + '_ {
        // Try both growth orders for staggered neighbors.
        [true, false].into_iter().filter_map(move |horizontal| {
            let mut r = Rect { x, y, w: 0., h: 0. };
            let mut walls = 0;
            for along_x in [horizontal, !horizontal] {
                let (lo, hi, count) = self.open_span(r, along_x)?;
                walls += count;
                if along_x {
                    r.x = lo;
                    r.w = hi - lo;
                } else {
                    r.y = lo;
                    r.h = hi - lo;
                }
            }
            Some((r, walls))
        })
    }

    fn extensions(&self, frame: Rect) -> impl Iterator<Item = Rect> + '_ {
        [true, false]
            .into_iter()
            .flat_map(move |horizontal| {
                [true, false]
                    .into_iter()
                    .filter_map(move |after| self.extension(frame, horizontal, after))
            })
            .filter(move |r| {
                let dx = frame.x + frame.w * 0.5 - (r.x + r.w * 0.5);
                let dy = frame.y + frame.h * 0.5 - (r.y + r.h * 0.5);
                let settings = &self.settings;
                dx.hypot(dy)
                    <= (settings.extension_reach_fraction * r.w.min(r.h))
                        .min(settings.extension_reach_limit)
            })
    }

    // Use the end region to set the height, even when the other panels are shorter.
    fn extension(&self, frame: Rect, horizontal: bool, after: bool) -> Option<Rect> {
        // Transposition lets columns use exactly the same rules as rows.
        let orient = |r: Rect| oriented(r, horizontal);
        let moving = orient(frame);
        let x = moving.x + moving.w * 0.5;
        let y = moving.y + moving.h * 0.5;
        let mut neighbors = self.neighbors.iter().copied().map(orient);
        let end = neighbors
            .clone()
            .filter(|r| y >= r.y && y < r.y + r.h)
            .filter_map(|r| {
                let gap = if after { x - r.x - r.w } else { r.x - x };
                (gap >= GAP).then_some((gap, r))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        let area = orient(self.area);
        if !neighbors.any(|r| r != end && shares_edge(area, r, end, self.settings.layout_tolerance))
        {
            return None;
        }

        // Check the full height, including corners the center line missed.
        let band = orient(Rect { x, w: 0., ..end });
        let (lo, hi, _) = self.open_span(band, horizontal)?;
        let adjacent = if after {
            lo == end.x + end.w + GAP
        } else {
            hi == end.x - GAP
        };
        if !adjacent {
            return None;
        }

        // Large changes wait for a deliberate hover.
        if end.h > moving.h * self.settings.max_fit_scale {
            return None;
        }
        let ideal = moving.w * end.h / moving.h;
        let available = hi - lo;
        if available * self.settings.aspect_tolerance < ideal {
            return None;
        }
        let minimum = if horizontal { MIN_WIDTH } else { MIN_HEIGHT };
        let width = fit_length(moving, end.h, available, &self.settings)
            .max(minimum)
            .min(available);
        let target = orient(Rect {
            x: if after { lo } else { hi - width },
            w: width,
            ..end
        });
        (target.w >= MIN_WIDTH && target.h >= MIN_HEIGHT).then_some(target)
    }

    // Expand the center point or the first pass's line until each end hits
    // a neighbor or the canvas. The second pass checks the entire line.
    fn open_span(&self, r: Rect, along_x: bool) -> Option<(f32, f32, usize)> {
        let axes = |r: Rect| {
            if along_x {
                (r.x, r.x + r.w, r.y, r.y + r.h)
            } else {
                (r.y, r.y + r.h, r.x, r.x + r.w)
            }
        };
        let (start, end, ..) = axes(self.area);
        let (mut lo, mut hi) = (start, end);
        let (center, _, near, far) = axes(r);
        for other in &self.neighbors {
            let (a, b, c, d) = axes(*other);
            if d + GAP <= near || c - GAP >= far {
                continue;
            }
            if b + GAP <= center {
                lo = lo.max(b + GAP);
            } else if a - GAP >= center {
                hi = hi.min(a - GAP);
            } else {
                return None;
            }
        }
        Some((lo, hi, usize::from(lo > start) + usize::from(hi < end)))
    }
}

// In row coordinates both regions must follow the same top or bottom edge.
// Transposing a column makes its left and right edges the top and bottom.
fn shares_edge(area: Rect, a: Rect, b: Rect, reach: f32) -> bool {
    let bottom = area.y + area.h;
    ((a.y - area.y).abs() <= reach && (b.y - area.y).abs() <= reach)
        || ((a.y + a.h - bottom).abs() <= reach && (b.y + b.h - bottom).abs() <= reach)
}

// Match the neighbor's height, transposing for columns. Limit the
// change in the free dimension when the neighbor is unusually tall or short.
fn fit_length(source: Rect, height: f32, available: f32, settings: &SnapSettings) -> f32 {
    let ideal = source.w * height / source.h;
    let limit = source.w * settings.max_fit_scale;
    // Close a small remainder only when the entire span fits both limits.
    if available <= ideal * settings.aspect_tolerance && available <= limit {
        return available;
    }
    ideal
        .max(source.w * settings.min_fit_scale)
        .min(limit)
        .min(available)
}

fn oriented(r: Rect, horizontal: bool) -> Rect {
    if horizontal {
        r
    } else {
        Rect {
            x: r.y,
            y: r.x,
            w: r.h,
            h: r.w,
        }
    }
}
