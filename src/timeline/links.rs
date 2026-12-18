//! Transitions are explicit relationships between adjacent clips. They follow
//! edits to the cut while both source handles and a common track still exist.
use super::{Falloff, Sequence, Transition};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub left: u64,
    pub right: u64,
    pub before: u32,
    pub after: u32,
    pub curve: Falloff,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkError {
    InvalidCut,
    Locked,
    Overlap,
}
impl Link {
    fn at(self, project: &Sequence) -> Option<Transition> {
        let a = project.get(self.left)?;
        let b = project.get(self.right)?;
        if a.track != b.track {
            return None;
        }
        Transition::new(a.clip, b.clip, self.before, self.after, self.curve)
    }
}

impl Sequence {
    /// Keep one transition per cut and reject overlapping transition spans.
    pub fn link(&mut self, link: Link) -> Result<(), LinkError> {
        let Some(blend) = link.at(self) else {
            return Err(LinkError::InvalidCut);
        };
        let left = self.get(link.left).ok_or(LinkError::InvalidCut)?;
        let right = self.get(link.right).ok_or(LinkError::InvalidCut)?;
        if self.is_locked(left) || self.is_locked(right) {
            return Err(LinkError::Locked);
        }
        if self.transitions().any(|(other, t)| {
            (other.left != link.left || other.right != link.right)
                && self
                    .get(other.left)
                    .is_some_and(|take| take.track == left.track)
                && blend.start() < t.end()
                && t.start() < blend.end()
        }) {
            return Err(LinkError::Overlap);
        }
        self.unlink(link.left, link.right);
        self.links.push(link);
        Ok(())
    }
    pub fn unlink(&mut self, left: u64, right: u64) {
        self.links.retain(|l| l.left != left || l.right != right);
    }
    pub fn transitions(&self) -> impl Iterator<Item = (Link, Transition)> + '_ {
        self.links
            .iter()
            .filter_map(|&link| Some((link, link.at(self)?)))
    }
}

pub fn reconcile(project: &mut Sequence) {
    if project.links.is_empty() {
        return;
    }
    let mut spans: Vec<_> = project
        .transitions()
        .filter_map(|(link, t)| {
            let track = project.get(link.left)?.track;
            Some((track, t.start(), t.end(), link))
        })
        .collect();
    spans.sort_unstable_by_key(|s| (s.0, s.1, s.3.left));
    project.links.clear();
    let mut previous = None;
    for (track, start, end, link) in spans {
        if previous.is_some_and(|(row, stop)| row == track && stop > start) {
            continue;
        }
        project.links.push(link);
        previous = Some((track, end))
    }
}
