//! Keep the actual view handles so undoing a close restores the same instance.
//! Content edits belong to the views. Only workspace geometry and ownership rewind.
use super::{Command, Desktop, Entity, HashMap, HashSet, Id, Space, View};
use std::collections::VecDeque;

const LIMIT: usize = 64;

pub struct Layout {
    spaces: [Space; 10],
    active: usize,
    scratch: bool,
    pinned: HashSet<Id>,
    views: HashMap<Id, (usize, Entity<View>)>,
    names: HashMap<Id, String>,
    last: usize,
}

#[derive(Default)]
pub struct LayoutHistory {
    past: VecDeque<Layout>,
    future: Vec<Layout>,
}

impl LayoutHistory {
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
}

impl Desktop {
    pub fn snapshot(&self) -> Layout {
        Layout {
            spaces: self.spaces.clone(),
            active: self.active,
            scratch: self.scratch,
            pinned: self.pinned.clone(),
            views: self.views.clone(),
            names: self.names.clone(),
            last: self.last,
        }
    }

    pub fn record_drag(&mut self, original: Space) {
        if self.space() != &original {
            let mut before = self.snapshot();
            before.spaces[self.index()] = original;
            self.record(before);
        }
    }

    pub fn record(&mut self, before: Layout) {
        if before.spaces == self.spaces
            && before.pinned == self.pinned
            && before.names == self.names
            && before.views == self.views
        {
            return;
        }
        self.history.future.clear();
        if self.history.past.len() == LIMIT {
            self.history.past.pop_front();
        }
        self.history.past.push_back(before);
    }

    pub fn restore(&mut self, command: Command) {
        let next = match command {
            Command::Undo => self.history.past.pop_back(),
            Command::Redo => self.history.future.pop(),
            _ => return,
        };
        let Some(next) = next else { return };
        let current = self.snapshot();
        if command == Command::Undo {
            self.history.future.push(current);
        } else {
            self.history.past.push_back(current);
        }
        self.spaces = next.spaces;
        self.active = next.active;
        self.scratch = next.scratch;
        self.pinned = next.pinned;
        self.views = next.views;
        self.names = next.names;
        self.last = next.last;
    }
}
