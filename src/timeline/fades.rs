//! Resolve a range against exactly one outer edge or one unambiguous cut.
use std::ops::Range;

use super::{Change, Edit, Falloff, Link, Operation, Placement, Sequence, Transition};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fade {
    Edge(Change),
    Crossfade(Link),
}

impl Sequence {
    /// Return the available portion when the requested range exceeds the source.
    /// The caller can show those limits before explicitly applying the change.
    pub fn fade_target(&self, track: usize, range: Range<u32>, curve: Falloff) -> Option<Fade> {
        if range.is_empty() {
            return None;
        }
        let mut hits = self.takes().iter().filter(|t| {
            t.track == track && t.clip.start() < range.end && range.start < t.clip.end()
        });
        let first = hits.next()?;
        if self.is_locked(first) {
            return None;
        }
        let Some(second) = hits.next() else {
            let c = first.clip;
            let (a, b) = c.fades();
            let len = range.end.min(c.end()) - range.start.max(c.start());
            let (edit, delta) =
                if range.start <= c.start() && range.end < c.end() && len <= c.duration() - b {
                    (Edit::FadeIn, i64::from(len) - i64::from(a))
                } else if range.end >= c.end() && range.start > c.start() && len <= c.duration() - a
                {
                    (Edit::FadeOut, i64::from(b) - i64::from(len))
                } else {
                    return None;
                };
            return Some(Fade::Edge(Change {
                id: first.id,
                operation: Operation::Edit(edit),
                delta,
                rows: 0,
            }));
        };
        if hits.next().is_some() || self.is_locked(second) {
            return None;
        }
        let (left, right) = if first.clip.start() < second.clip.start() {
            (first, second)
        } else {
            (second, first)
        };
        let cut = left.clip.end();
        let (head, tail) = Transition::limits(left.clip, right.clip)?;
        let before = (cut - range.start).min(head);
        let after = (range.end - cut).min(tail);
        if before + after == 0 {
            return None;
        }
        Some(Fade::Crossfade(Link {
            left: left.id,
            right: right.id,
            before,
            after,
            curve,
        }))
    }

    pub fn apply_fade(&self, target: Fade) -> Option<Self> {
        match target {
            Fade::Edge(change) => self.propose(change, &[], Placement::Protect),
            Fade::Crossfade(link) => {
                let mut next = self.clone();
                next.link(link).ok()?;
                Some(next)
            }
        }
    }
}
