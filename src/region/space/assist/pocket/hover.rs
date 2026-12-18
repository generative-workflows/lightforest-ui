//! A held pointer can start a row or column with just one neighbor.
//! The free rectangles already include the gutter and exclude every obstacle.
use super::{GAP, MIN_HEIGHT, MIN_WIDTH, REACH, Rect, SnapTargets, fit_length, oriented};

impl SnapTargets {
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
}

fn edge_count(area: Rect, r: Rect) -> f32 {
    let x = r.x - area.x <= REACH || area.x + area.w - r.x - r.w <= REACH;
    let y = r.y - area.y <= REACH || area.y + area.h - r.y - r.h <= REACH;
    f32::from(x) + f32::from(y)
}

// Work in row coordinates. A column is the same calculation with axes exchanged.
fn beside(room: Rect, neighbor: Rect, preferred: Rect, horizontal: bool) -> Option<Rect> {
    let after = room.x == neighbor.x + neighbor.w + GAP;
    if !after && (room.x + room.w + GAP - neighbor.x).abs() > 0.001 {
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
