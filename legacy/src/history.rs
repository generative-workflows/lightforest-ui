//! Optional edit history owned by the caller. Use one history per document.
use std::{collections::VecDeque, mem};

use crate::gesture::Phase;

pub struct History<T> {
    value: T,
    start: Option<T>,
    past: VecDeque<T>,
    future: Vec<T>,
    limit: usize,
}
impl<T: Clone + PartialEq> History<T> {
    pub fn new(value: T, limit: usize) -> Self {
        Self {
            value,
            start: None,
            past: VecDeque::new(),
            future: Vec::new(),
            limit,
        }
    }
    pub fn value(&self) -> &T {
        &self.value
    }
    pub fn edit(&mut self, phase: Phase, update: impl FnOnce(&mut T)) {
        match phase {
            Phase::Begin => {
                self.start.get_or_insert_with(|| self.value.clone());
            }
            Phase::Preview => {
                self.start.get_or_insert_with(|| self.value.clone());
                update(&mut self.value)
            }
            Phase::Cancel => {
                if let Some(before) = self.start.take() {
                    self.value = before
                }
            }
            Phase::Commit => {
                let before = self.start.take().unwrap_or_else(|| self.value.clone());
                update(&mut self.value);
                if before != self.value {
                    self.future.clear();
                    if self.limit > 0 {
                        if self.past.len() == self.limit {
                            self.past.pop_front();
                        }
                        self.past.push_back(before);
                    }
                }
            }
        }
    }
    pub fn undo(&mut self) -> Option<&T> {
        if self.start.is_some() {
            return None;
        }
        self.future
            .push(mem::replace(&mut self.value, self.past.pop_back()?));
        Some(&self.value)
    }
    pub fn redo(&mut self) -> Option<&T> {
        if self.start.is_some() {
            return None;
        }
        self.past
            .push_back(mem::replace(&mut self.value, self.future.pop()?));
        Some(&self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_edits_preserve_redo() {
        let mut edits = History::new(1, 2);
        edits.edit(Phase::Begin, |_| {});
        edits.edit(Phase::Preview, |v| *v = 2);
        assert_eq!(edits.undo(), None);
        edits.edit(Phase::Commit, |v| *v = 3);
        assert_eq!(edits.undo(), Some(&1));
        edits.edit(Phase::Preview, |v| *v = 4);
        edits.edit(Phase::Cancel, |_| {});
        assert_eq!(edits.redo(), Some(&3));
        assert_eq!(edits.undo(), Some(&1));
        assert_eq!(edits.undo(), None);
    }
}
