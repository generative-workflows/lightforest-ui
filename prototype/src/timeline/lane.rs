//! Build once per lane edit. Scrolling and playback query the same index.
use std::ops::Range;

use super::{Clip, Edit};

struct Slot<K> {
    key: K,
    clip: Clip,
    order: usize,
    through: u32,
}

pub struct Lane<K> {
    slots: Vec<Slot<K>>,
    non_overlapping: bool,
}

impl<K> Lane<K> {
    pub fn new(input: impl IntoIterator<Item = (K, Clip)>) -> Self {
        let mut slots: Vec<_> = input
            .into_iter()
            .enumerate()
            .map(|(order, (key, clip))| Slot {
                key,
                clip,
                order,
                through: 0,
            })
            .collect();
        slots.sort_by_key(|s| s.clip.start());
        let mut through = 0;
        let mut non_overlapping = true;
        for slot in &mut slots {
            non_overlapping &= slot.clip.start() >= through;
            through = through.max(slot.clip.end());
            slot.through = through;
        }
        Self {
            slots,
            non_overlapping,
        }
    }
    /// Visit only visible clips, in original paint order. A long clip can
    /// begin before any number of shorter clips in the viewport.
    pub fn visible(&self, range: Range<u32>) -> impl Iterator<Item = (&K, Clip)> {
        let first = self.slots.partition_point(|s| s.through <= range.start);
        let end = self.slots.partition_point(|s| s.clip.start() < range.end);
        let mut slots: Vec<_> = self.slots[first.min(end)..end]
            .iter()
            .filter(|s| range.start < range.end && s.clip.end() > range.start)
            .collect();
        slots.sort_unstable_by_key(|s| s.order);
        slots.into_iter().map(|s| (&s.key, s.clip))
    }
    pub fn layers(&self, time: u32) -> impl Iterator<Item = (&K, u32, f32)> {
        self.visible(time..time.saturating_add(1))
            .filter_map(move |(k, clip)| {
                let (offset, weight) = clip.layer(time)?;
                Some((k, offset, weight))
            })
    }

    /// Roll the cut at a tick. A slide keeps the middle clip's source and
    /// length, rolling the cuts on both sides. Ambiguous overlaps are rejected.
    pub fn roll(&self, cut: u32, delta: i64) -> Option<[(&K, Clip); 2]> {
        let i = self.slots.partition_point(|s| s.clip.start() < cut);
        let left = self.slots.get(i.checked_sub(1)?)?;
        let right = self.slots.get(i)?;
        if !self.non_overlapping || left.clip.end() != cut || right.clip.start() != cut {
            return None;
        }
        Some(adjust(left, right, delta).0)
    }

    pub fn slide(&self, start: u32, delta: i64) -> Option<[(&K, Clip); 3]> {
        let i = self.slots.partition_point(|s| s.clip.start() < start);
        let left = self.slots.get(i.checked_sub(1)?)?;
        let middle = self.slots.get(i)?;
        let right = self.slots.get(i + 1)?;
        if !self.non_overlapping
            || left.clip.end() != start
            || middle.clip.start() != start
            || middle.clip.end() != right.clip.start()
        {
            return None;
        }
        let ([a, b], shift) = adjust(left, right, delta);
        Some([
            a,
            (&middle.key, middle.clip.edit(Edit::Move, shift, u32::MAX)),
            b,
        ])
    }
}

fn adjust<'a, K>(left: &'a Slot<K>, right: &'a Slot<K>, delta: i64) -> ([(&'a K, Clip); 2], i64) {
    let a = left.clip;
    let b = right.clip;
    let distance = |end: u32, start: u32| i64::from(end) - i64::from(start);
    let min = distance(
        b.edit(Edit::TrimStart, i64::MIN, u32::MAX).start(),
        b.start(),
    )
    .max(1 - i64::from(a.duration()));
    let max = distance(a.edit(Edit::TrimEnd, i64::MAX, u32::MAX).end(), a.end())
        .min(i64::from(b.duration()) - 1);
    let shift = delta.clamp(min, max);
    (
        [
            (&left.key, a.edit(Edit::TrimEnd, shift, u32::MAX)),
            (&right.key, b.edit(Edit::TrimStart, shift, u32::MAX)),
        ],
        shift,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clip(start: u32, end: u32) -> Clip {
        Clip::new(start, end, None).unwrap()
    }
    #[test]
    fn viewport_includes_long_clips_and_preserves_order() {
        let lane = Lane::new([(2, clip(7, 9)), (3, clip(0, 11)), (4, clip(2, 4))]);
        assert_eq!(
            lane.visible(8..9).map(|(k, _)| *k).collect::<Vec<_>>(),
            [2, 3]
        );
        assert_eq!(lane.layers(9).collect::<Vec<_>>(), [(&3, 9, 1.)]);
        assert_eq!(lane.visible(8..8).count(), 0);
        assert!(lane.roll(7, 1).is_none());
    }
    #[test]
    fn adjacent_moves_clamp_as_one() {
        let lane = Lane::new([(1, clip(0, 10)), (2, clip(10, 15)), (3, clip(15, 25))]);
        let [left, right] = lane.roll(10, 20).unwrap();
        assert_eq!((left.1.end(), right.1.start()), (14, 14));
        let [left, middle, right] = lane.slide(10, -20).unwrap();
        assert_eq!(
            (
                left.1.end(),
                middle.1.start(),
                middle.1.end(),
                right.1.start()
            ),
            (1, 1, 6, 6)
        );
    }
    #[test]
    fn thousand_clips_in_a_lane() {
        let lane = Lane::new((0..1000).map(|i| (i, clip(i * 10, i * 10 + 10))));
        assert_eq!(lane.visible(5010..5110).count(), 10);
        assert_eq!(lane.layers(5012).next(), Some((&501, 2, 1.)));
    }
}
