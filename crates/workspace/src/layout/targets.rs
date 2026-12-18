//! Stationary neighbors for a single gesture. All coordinates are surface-local.
//! Use the original pointer delta on every event, so a snap never accumulates.
use super::model::{MIN_HEIGHT, MIN_WIDTH, Surface};
use super::tree::{Direction, Rect};

const REACH: f32 = 5.;
const ASPECT_TOLERANCE: f32 = 1.2;

pub struct SnapTargets {
    area: Rect,
    gap: f32,
    neighbors: Vec<Rect>,
}

impl SnapTargets {
    /// Supply the visible frames, excluding the region being dragged.
    pub fn new(surface: Surface, neighbors: impl IntoIterator<Item = Rect>) -> Self {
        Self {
            area: surface.bounds,
            gap: surface.gap,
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
                    if end + self.gap + length <= low + size {
                        consider(start, end + self.gap);
                    }
                }
                if moving || !leading {
                    consider(start + length, end);
                    if origin - self.gap - length >= low {
                        consider(start + length, origin - self.gap);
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

    /// Match a row’s height or a column’s width while the pointer rests beside it.
    /// A partial fit can change the aspect ratio without consuming the whole gap.
    pub fn pocket_at(&self, source: Rect, pointer: [f32; 2]) -> Option<Rect> {
        if !self.area.contains(pointer) || source.contains(pointer) {
            return None;
        }
        let origin = [source.x + source.w * 0.5, source.y + source.h * 0.5];
        let mut best = None;
        let mut score = f32::INFINITY;
        for (room, walls) in self.gaps_at(pointer) {
            if walls == 0 || room.w < MIN_WIDTH || room.h < MIN_HEIGHT {
                continue;
            }
            // Close a well-proportioned hole before offering a partial fit.
            let sx = room.w / source.w;
            let sy = room.h / source.h;
            if walls >= 2
                && !room.contains(origin)
                && sx.max(sy) <= 1.5
                && sx.max(sy) <= 1.5 * sx.min(sy)
            {
                return Some(room);
            }
            for &neighbor in &self.neighbors {
                let edges = edge_count(self.area, neighbor);
                for horizontal in [true, false] {
                    let [x, y] = pointer;
                    let Some(slot) = beside(
                        oriented(room, horizontal),
                        oriented(neighbor, horizontal),
                        oriented(source, horizontal),
                        horizontal,
                        self.gap,
                    ) else {
                        continue;
                    };
                    let slot = oriented(slot, horizontal);
                    if slot == source {
                        continue;
                    }
                    let dx = x - x.clamp(slot.x, slot.x + slot.w);
                    let dy = y - y.clamp(slot.y, slot.y + slot.h);
                    // Favor a shared workspace edge and give corners extra reach.
                    let distance = dx.hypot(dy);
                    let reach = 24. + 32. * edges;
                    if distance > reach {
                        continue;
                    }
                    let center = (x - slot.x - slot.w * 0.5).hypot(y - slot.y - slot.h * 0.5);
                    let rank = distance + 0.1 * center - 6. * edges;
                    if rank < score {
                        best = Some(slot);
                        score = rank;
                    }
                }
            }
        }
        best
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

    // Expand the pointer position or the first pass's line until each end hits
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
            if d + self.gap <= near || c - self.gap >= far {
                continue;
            }
            if b + self.gap <= center {
                lo = lo.max(b + self.gap);
            } else if a - self.gap >= center {
                hi = hi.min(a - self.gap);
            } else {
                return None;
            }
        }
        Some((lo, hi, usize::from(lo > start) + usize::from(hi < end)))
    }
}

// Match the row height independently of width (transpose for columns).
// Keep the dragged length unless the gap is tight or nearly proportional.
fn fit_length(source: Rect, height: f32, available: f32) -> f32 {
    let sx = available / source.w;
    let sy = height / source.h;
    if sx <= ASPECT_TOLERANCE || (sx <= 1.5 && sx.max(sy) <= ASPECT_TOLERANCE * sx.min(sy)) {
        available
    } else {
        source.w
    }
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

fn edge_count(area: Rect, r: Rect) -> f32 {
    let x = r.x - area.x <= REACH || area.x + area.w - r.x - r.w <= REACH;
    let y = r.y - area.y <= REACH || area.y + area.h - r.y - r.h <= REACH;
    f32::from(x) + f32::from(y)
}

// Work in row coordinates. A column is the same calculation with axes exchanged.
fn beside(room: Rect, neighbor: Rect, preferred: Rect, horizontal: bool, gap: f32) -> Option<Rect> {
    let after = room.x == neighbor.x + neighbor.w + gap;
    if !after && (room.x + room.w + gap - neighbor.x).abs() > 0.001 {
        return None;
    }
    let top = neighbor.y.max(room.y);
    let bottom = (neighbor.y + neighbor.h).min(room.y + room.h);
    if top >= bottom {
        return None;
    }

    let (min_w, min_h) = if horizontal {
        (MIN_WIDTH, MIN_HEIGHT)
    } else {
        (MIN_HEIGHT, MIN_WIDTH)
    };
    let h = (bottom - top).max(min_h);
    let w = fit_length(preferred, h, room.w).max(min_w);
    let x = if after { room.x } else { room.x + (room.w - w) };
    let y = top.min(room.y + (room.h - h));
    Some(Rect { x, y, w, h })
}
