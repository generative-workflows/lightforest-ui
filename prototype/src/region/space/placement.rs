//! Floating placement considers the destination, never the route taken to it.
use super::{Id, MIN_HEIGHT, MIN_WIDTH, Rect};

const EPSILON: f32 = 0.001;

/// Find the nearest free origin for this exact size. Most pointer positions
/// are already clear. On collision, scan vertical gaps at each obstacle edge.
pub fn nearest(
    frame: Rect,
    area: Rect,
    obstacles: &[(Id, Rect)],
    gap: f32,
    preference: Option<(Rect, f32)>,
) -> Option<Rect> {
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
            let slot = Rect { x, y, ..r };
            // Compare legal destinations only. Preserve movement along a wall,
            // penalizing just the jump to a disjoint landing.
            let mut score = (x - r.x).powi(2) + (y - r.y).powi(2);
            if let Some((previous, margin)) = preference
                && !slot.intersects(previous)
                && margin > 0.
            {
                score = (score.sqrt() + margin).powi(2);
            }
            if score < distance
                || (score == distance && preference.is_some_and(|(p, _)| slot.intersects(p)))
            {
                distance = score;
                best = Some(slot);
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
    let destination = nearest(frame, area, placed, gap, None)
        .or_else(|| nearest(small, area, placed, gap, None))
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

/// Largest clear rectangle containing the entire frame. A maximal left edge
/// sits against the canvas or a neighbor. For each such edge, sweep right,
/// tightening the vertical limits as more obstacles enter the span.
pub fn fill(frame: Rect, area: Rect, others: &mut [(Id, Rect)], gap: f32) -> Rect {
    others.sort_unstable_by(|a, b| a.1.x.total_cmp(&b.1.x));
    let lefts = std::iter::once(area.x).chain(others.iter().filter_map(|(_, r)| {
        let left = r.x + r.w + gap;
        (left <= frame.x + EPSILON).then_some(left.min(frame.x))
    }));
    let mut best = frame;
    'span: for left in lefts {
        let mut top = area.y;
        let mut bottom = area.y + area.h;
        let mut consider = |right: f32, top: f32, bottom: f32| {
            let w = right - left;
            let h = bottom - top;
            if w * h > best.w * best.h {
                best = Rect {
                    x: left,
                    y: top,
                    w,
                    h,
                };
            }
        };
        for &(_, r) in others.iter() {
            if r.x + r.w + gap <= left + EPSILON {
                continue;
            }
            let edge = r.x - gap;
            if edge >= frame.x + frame.w - EPSILON {
                consider(edge.max(frame.x + frame.w), top, bottom);
            }
            if r.y + r.h + gap <= frame.y + EPSILON {
                top = top.max((r.y + r.h + gap).min(frame.y));
            } else if r.y - gap >= frame.y + frame.h - EPSILON {
                bottom = bottom.min((r.y - gap).max(frame.y + frame.h));
            } else {
                // This neighbor spans the original height. We cannot pass it.
                continue 'span;
            }
        }
        consider(area.x + area.w, top, bottom);
    }
    best
}
