//! Floating placement considers the destination, never the route taken to it.
use super::{Id, MIN_HEIGHT, MIN_WIDTH, Rect};

const EPSILON: f32 = 0.001;

/// Find the nearest free origin for this exact size. Most pointer positions
/// are already clear. On collision, scan vertical gaps at each obstacle edge.
pub fn nearest(frame: Rect, area: Rect, obstacles: &[(Id, Rect)], gap: f32) -> Option<Rect> {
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
pub fn place(id: Id, frame: Rect, area: Rect, gap: f32, placed: &mut Vec<(Id, Rect)>) {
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
