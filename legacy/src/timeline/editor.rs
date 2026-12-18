//! Propose against the version from pointer-down. A rejected operation never
//! mutates the project. The caller chooses when to commit a preview.
use super::{Clip, Edit, Sequence, links, neighbors};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Placement {
    #[default]
    Protect,
    Overlap,
    Insert,
    Overwrite,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Take {
    pub id: u64,
    /// Split clips keep the same media identity.
    pub media: u64,
    pub track: usize,
    pub clip: Clip,
    pub locked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Edit(Edit),
    RollStart,
    RollEnd,
    Slide,
    RippleStart,
    RippleEnd,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub id: u64,
    pub operation: Operation,
    pub delta: i64,
    pub rows: isize,
}

impl Sequence {
    pub fn new(duration: u32, locked: Vec<bool>, takes: Vec<Take>) -> Option<Self> {
        let index: HashMap<_, _> = takes.iter().enumerate().map(|(i, t)| (t.id, i)).collect();
        if duration == 0
            || index.len() != takes.len()
            || locked.is_empty()
            || takes
                .iter()
                .any(|t| t.track >= locked.len() || t.clip.end() > duration)
        {
            return None;
        }
        Some(Self {
            duration,
            locked,
            takes,
            index: Arc::new(index),
            links: Vec::new(),
        })
    }
    pub fn duration(&self) -> u32 {
        self.duration
    }
    pub fn takes(&self) -> &[Take] {
        &self.takes
    }
    pub fn get(&self, id: u64) -> Option<&Take> {
        self.index.get(&id).map(|&i| &self.takes[i])
    }
    pub fn is_locked(&self, take: &Take) -> bool {
        take.locked || self.locked.get(take.track).copied().unwrap_or(true)
    }
    /// Place a new source, applying the same collision rules as moving a clip.
    /// The host resolves file paths and supplies a unique ID and source range.
    pub fn place(&self, take: Take, placement: Placement) -> Option<Self> {
        if self.get(take.id).is_some() || self.is_locked(&take) || take.clip.end() > self.duration {
            return None;
        }
        if placement == Placement::Protect
            && self.takes.iter().any(|other| {
                other.track == take.track
                    && other.clip.start() < take.clip.end()
                    && other.clip.end() > take.clip.start()
            })
        {
            return None;
        }
        let mut next = self.clone();
        next.takes.push(take);
        if matches!(placement, Placement::Insert | Placement::Overwrite) {
            next.splice(take, placement == Placement::Insert)?;
            links::reconcile(&mut next);
        } else {
            Arc::make_mut(&mut next.index).insert(take.id, self.takes.len());
        }
        Some(next)
    }
    /// Selection is used for group moves. Insert and overwrite take one incoming clip.
    pub fn propose(&self, change: Change, selection: &[u64], placement: Placement) -> Option<Self> {
        let mut next = self.apply(change, selection, placement)?;
        links::reconcile(&mut next);
        Some(next)
    }
    fn apply(&self, change: Change, selection: &[u64], placement: Placement) -> Option<Self> {
        let take = *self.get(change.id)?;
        if self.is_locked(&take) {
            return None;
        }
        let Operation::Edit(edit) = change.operation else {
            return neighbors::edit(self, take, change);
        };
        if edit != Edit::Move {
            return self.adjust(take, edit, change.delta, placement);
        }
        let mut group = HashSet::from([take.id]);
        if selection.contains(&take.id) {
            group.extend(selection)
        }
        let mut next = self.clone();
        let mut delta = change.delta;
        let mut members = 0;
        for t in self.takes.iter().filter(|t| group.contains(&t.id)) {
            if self.is_locked(t) {
                return None;
            }
            members += 1;
            delta = delta.clamp(
                -i64::from(t.clip.start()),
                i64::from(self.duration - t.clip.end()),
            )
        }
        if members != group.len() {
            return None;
        }
        for t in next.takes.iter_mut().filter(|t| group.contains(&t.id)) {
            let old = *t;
            t.track = t.track.checked_add_signed(change.rows)?;
            if self.is_locked(t) {
                return None;
            }
            t.clip = t.clip.edit(edit, delta, self.duration);
            if old == *t || placement == Placement::Overlap {
                continue;
            }
            let same_row = old.track == t.track;
            if placement == Placement::Protect
                && self.takes.iter().any(|other| {
                    other.track == t.track
                        && !group.contains(&other.id)
                        && if same_row {
                            t.clip.occupies_new_time(old.clip, other.clip)
                        } else {
                            other.clip.start() < t.clip.end() && other.clip.end() > t.clip.start()
                        }
                })
            {
                return None;
            }
        }
        if matches!(placement, Placement::Insert | Placement::Overwrite) {
            if group.len() != 1 {
                return None;
            }
            let incoming = *next.get(take.id)?;
            if incoming != take {
                next.splice(incoming, placement == Placement::Insert)?;
            }
        }
        Some(next)
    }
    // An edge can stop at contact even if a fast drag never sampled that tick.
    // Only the newly exposed interval participates in collision handling.
    fn adjust(&self, take: Take, edit: Edit, mut delta: i64, placement: Placement) -> Option<Self> {
        let old = take.clip;
        let extends_left = edit == Edit::TrimStart && delta < 0;
        let extends_right = edit == Edit::TrimEnd && delta > 0;
        if (extends_left || extends_right) && placement != Placement::Overlap {
            for other in &self.takes {
                if other.id == take.id
                    || other.track != take.track
                    || (placement == Placement::Overwrite && !self.is_locked(other))
                {
                    continue;
                }
                let c = other.clip;
                if extends_left && c.start() < old.start() {
                    delta = delta.max(diff(c.end(), old.start()).min(0));
                }
                if extends_right && c.end() > old.end() {
                    delta = delta.min(diff(c.start(), old.end()).max(0));
                }
            }
        }
        let mut next = self.clone();
        let clip = old.edit(edit, delta, self.duration);
        next.takes[*self.index.get(&take.id)?].clip = clip;
        if placement == Placement::Overwrite && (extends_left || extends_right) && clip != old {
            let (a, b) = if extends_left {
                (clip.start(), old.start())
            } else {
                (old.end(), clip.end())
            };
            next.splice(
                Take {
                    clip: Clip::new(a, b, None)?,
                    ..take
                },
                false,
            )?;
        }
        Some(next)
    }
    fn splice(&mut self, incoming: Take, insert: bool) -> Option<()> {
        let start = incoming.clip.start();
        let end = if insert { start } else { incoming.clip.end() };
        let shift = if insert { incoming.clip.duration() } else { 0 };
        let mut id = self.takes.iter().map(|t| t.id).max()?;
        let mut out = Vec::with_capacity(self.takes.len() + 1);
        for &t in &self.takes {
            let c = t.clip;
            if t.track != incoming.track
                || t.id == incoming.id
                || c.end() <= start
                || (!insert && c.start() >= end)
            {
                out.push(t);
                continue;
            }
            if self.is_locked(&t) || c.end().checked_add(shift)? > self.duration {
                return None;
            }
            let left = c.start() < start;
            if left {
                let clip = c.edit(Edit::FadeOut, i64::MAX, self.duration).edit(
                    Edit::TrimEnd,
                    diff(start, c.end()),
                    self.duration,
                );
                out.push(Take { clip, ..t })
            }
            if c.end() > end {
                let mut right = t;
                if left {
                    id = id.checked_add(1)?;
                    right.id = id
                }
                if c.start() < end {
                    right.clip = c.edit(Edit::FadeIn, i64::MIN, self.duration).edit(
                        Edit::TrimStart,
                        diff(end, c.start()),
                        self.duration,
                    )
                }
                right.clip = right.clip.edit(Edit::Move, shift.into(), self.duration);
                out.push(right)
            }
        }
        self.index = Arc::new(out.iter().enumerate().map(|(i, t)| (t.id, i)).collect());
        self.takes = out;
        Some(())
    }
}

pub fn diff(a: u32, b: u32) -> i64 {
    i64::from(a) - i64::from(b)
}
