//! Infer a split tree from the empty strips between visible rectangles.
use super::{Id, Node, Rect, Split};

type Frame = (Id, Rect);

struct Cut {
    horizontal: bool,
    count: usize,
    gap: f32,
    position: f32,
}

fn sort_centers(frames: &mut [Frame], horizontal: bool) {
    let center = |r: Rect| {
        if horizontal {
            r.x + r.w * 0.5
        } else {
            r.y + r.h * 0.5
        }
    };
    frames.sort_unstable_by(|a, b| center(a.1).total_cmp(&center(b.1)).then(a.0.cmp(&b.0)));
}

/// In center order, each possible full-span divider separates a prefix
/// from a suffix. Negative gaps measure how far a divider cuts into them.
fn widest(frames: &mut [Frame], horizontal: bool) -> Cut {
    sort_centers(frames, horizontal);
    let start = |r: Rect| if horizontal { r.x } else { r.y };
    let mut trailing = f32::INFINITY;
    let mut suffix: Vec<_> = frames
        .iter()
        .rev()
        .map(|(_, r)| {
            trailing = trailing.min(start(*r));
            trailing
        })
        .collect();
    suffix.reverse();
    let mut end = f32::NEG_INFINITY;
    (1..frames.len())
        .map(|count| {
            let r = frames[count - 1].1;
            end = end.max(start(r) + r.extent(horizontal));
            let gap = suffix[count] - end;
            Cut {
                horizontal,
                count,
                gap,
                position: end + gap * 0.5,
            }
        })
        .max_by(|a, b| {
            let imbalance = |c: &Cut| (2 * c.count).abs_diff(frames.len());
            a.gap
                .total_cmp(&b.gap)
                .then_with(|| imbalance(b).cmp(&imbalance(a)))
        })
        .expect("a branch contains at least two frames")
}

fn spatial(frames: &mut [Frame], bounds: Rect) -> (bool, usize, f32) {
    let longer = bounds.w >= bounds.h;
    let cross = widest(frames, !longer);
    let along = widest(frames, longer);
    let cut = if cross.gap > along.gap {
        sort_centers(frames, cross.horizontal);
        cross
    } else {
        along
    };
    let origin = if cut.horizontal { bounds.x } else { bounds.y };
    let size = bounds.extent(cut.horizontal);
    let mut fraction = (cut.position - origin) / size;
    // Non-slicing arrangements (e.g. a pinwheel) may put a later cut
    // outside its parent. Keep both children usable in that case.
    if !(0. < fraction && fraction < 1.) {
        fraction = cut.count as f32 / frames.len() as f32;
    }
    (cut.horizontal, cut.count, fraction)
}

pub fn build(frames: &mut [Frame], bounds: Rect, preserve_positions: bool) -> Node {
    if frames.len() == 1 {
        return Node::Tile(frames[0].0);
    }
    let (horizontal, count, fraction) = if preserve_positions {
        spatial(frames, bounds)
    } else {
        let count = frames.len().div_ceil(2);
        (
            bounds.w >= bounds.h,
            count,
            count as f32 / frames.len() as f32,
        )
    };
    let (left, right) = frames.split_at_mut(count);
    let [a, b] = bounds.split(horizontal, fraction);
    Node::Branch(Box::new(Split {
        horizontal,
        fraction,
        children: [
            build(left, a, preserve_positions),
            build(right, b, preserve_positions),
        ],
    }))
}
