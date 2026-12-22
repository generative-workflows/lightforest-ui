//! A held pointer can start a row or column with just one edge-aligned neighbor.
//! The free rectangles already include the gutter and exclude every obstacle.
use super::{
    GAP, MIN_HEIGHT, MIN_WIDTH, Rect, SnapSettings, SnapTargets, fit_length, oriented, shares_edge,
};
use crate::region::space::SnapOffer;

impl SnapTargets {
    /// Match a row’s height or a column’s width while the pointer rests beside it.
    /// A partial fit can change the aspect ratio without consuming the whole gap.
    pub fn pocket_at(&self, source: Rect, pointer: [f32; 2]) -> Option<Rect> {
        self.hover_target(source, pointer, None)
    }

    /// Favor a still-eligible preview across small reversals at a corner.
    pub fn hover_target(
        &self,
        source: Rect,
        pointer: [f32; 2],
        previous: Option<Rect>,
    ) -> Option<Rect> {
        self.hover_offer(source, pointer, previous)
            .map(|offer| offer.slot)
    }

    /// The pointer can choose between two different sizes in one edge gap,
    /// even when the center of the moving frame favors the other size.
    pub fn hover_offer(
        &self,
        source: Rect,
        pointer: [f32; 2],
        previous: Option<Rect>,
    ) -> Option<SnapOffer> {
        if !self.area.contains(pointer) || source.contains(pointer) {
            return None;
        }
        let origin = [source.x + source.w * 0.5, source.y + source.h * 0.5];
        let settings = &self.settings;
        let mut full = None;
        let mut best = None;
        let mut score = f32::INFINITY;
        for (room, walls) in self.gaps_at(pointer) {
            if walls == 0 || room.w < MIN_WIDTH || room.h < MIN_HEIGHT {
                continue;
            }
            // Preserve the first full fit unless both sides offer different sizes.
            let sx = room.w / source.w;
            let sy = room.h / source.h;
            if walls >= 2
                && !room.contains(origin)
                && sx.max(sy) <= settings.max_fit_scale
                && sx.max(sy) <= settings.hover_aspect_tolerance * sx.min(sy)
            {
                full.get_or_insert(room);
            }
            let mut ends = [[None; 2]; 2];
            for &neighbor in &self.neighbors {
                let edges = edge_count(self.area, neighbor, settings.layout_tolerance);
                if edges == 0. {
                    continue;
                }
                for (horizontal, pair) in [true, false].into_iter().zip(&mut ends) {
                    let span = oriented(room, horizontal);
                    let anchor = oriented(neighbor, horizontal);
                    let [x, y] = pointer;
                    let Some(slot) = beside(
                        span,
                        anchor,
                        oriented(source, horizontal),
                        horizontal,
                        settings,
                    ) else {
                        continue;
                    };
                    if !shares_edge(
                        oriented(self.area, horizontal),
                        anchor,
                        slot,
                        settings.layout_tolerance,
                    ) {
                        continue;
                    }
                    let slot = oriented(slot, horizontal);
                    if slot == source {
                        continue;
                    }
                    let dx = x - x.clamp(slot.x, slot.x + slot.w);
                    let dy = y - y.clamp(slot.y, slot.y + slot.h);
                    // Favor a shared workspace edge and give corners extra reach.
                    let distance = dx.hypot(dy);
                    let reach = settings.hover_reach + settings.hover_edge_bonus * edges;
                    if distance > reach {
                        continue;
                    }
                    let side = usize::from(anchor.x > span.x);
                    pair[side] = Some(slot);
                    let center = (x - slot.x - slot.w * 0.5).hypot(y - slot.y - slot.h * 0.5);
                    let bias = if previous == Some(slot) {
                        settings.switch_margin
                    } else {
                        0.
                    };
                    let rank = distance + 0.1 * center - 6. * edges - bias;
                    if rank < score {
                        best = Some(slot);
                        score = rank;
                    }
                }
            }
            for (horizontal, pair) in [true, false].into_iter().zip(ends) {
                if let Some(offer) = self.between(pair, horizontal, pointer, previous) {
                    return Some(offer);
                }
            }
        }
        full.or(best).map(|slot| SnapOffer {
            slot,
            alternate: None,
        })
    }

    // Both candidates already passed the clearance and reach checks. Choose
    // by distance to the neighbors, since the slots themselves can overlap.
    fn between(
        &self,
        pair: [Option<Rect>; 2],
        horizontal: bool,
        pointer: [f32; 2],
        previous: Option<Rect>,
    ) -> Option<SnapOffer> {
        let [Some(a), Some(b)] = pair else {
            return None;
        };
        let area = oriented(self.area, horizontal);
        let (left, right) = (oriented(a, horizontal), oriented(b, horizontal));
        if left.h == right.h || !shares_edge(area, left, right, self.settings.layout_tolerance) {
            return None;
        }
        let mid = (left.x + right.x + right.w) * 0.5;
        let offset = if horizontal { pointer[0] } else { pointer[1] } - mid;
        let keep = offset.abs() <= self.settings.switch_margin && pair.contains(&previous);
        let choose_right = if keep {
            previous == Some(b)
        } else {
            offset > 0.
        };
        let (slot, other) = if choose_right { (b, a) } else { (a, b) };
        Some(SnapOffer {
            slot,
            alternate: Some(other),
        })
    }
}

fn edge_count(area: Rect, r: Rect, reach: f32) -> f32 {
    let x = r.x - area.x <= reach || area.x + area.w - r.x - r.w <= reach;
    let y = r.y - area.y <= reach || area.y + area.h - r.y - r.h <= reach;
    f32::from(x) + f32::from(y)
}

// Work in row coordinates. A column is the same calculation with axes exchanged.
fn beside(
    room: Rect,
    neighbor: Rect,
    preferred: Rect,
    horizontal: bool,
    settings: &SnapSettings,
) -> Option<Rect> {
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
    let w = fit_length(preferred, h, room.w, settings).max(min_w);
    let x = if after { room.x } else { room.x + (room.w - w) };
    let y = top.min(room.y + (room.h - h));
    Some(Rect { x, y, w, h })
}
