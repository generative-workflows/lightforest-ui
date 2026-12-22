//! One tree for files, tasks and application-defined catalogues. The host
//! owns expansion, selection and loading. Retain the flattened index until
//! content or expansion changes. Only visible rows construct GPUI elements.
mod drawer;
mod files;
mod panels;
mod picker;
mod rows;
mod table;
mod tree;
mod variable;

use self::tree::tree_item;
use crate::{
    identity::item_id,
    theme::{Theme, column, row},
};
use gpui::{App, Div, ElementId, SharedString, Stateful, prelude::*, px, rgb, uniform_list};
use std::{hash::Hash, rc::Rc};

pub use drawer::{RailAction, drawer_width};
pub use files::{FileFilter, FileIndex, InvalidPath};
pub use panels::{Task, TaskState};
pub use picker::{FileMode, FilePicker, FileRequest};
pub use rows::{List, ListAction, virtual_rows};
pub use table::{Sort, Table, TableAction, TableColumn};
pub use variable::variable_rows;

#[derive(Clone)]
pub struct Entry<K> {
    pub key: K,
    pub title: SharedString,
    pub detail: Option<SharedString>,
    pub glyph: Option<SharedString>,
    /// None is a leaf. Some(empty) is an empty or unloaded branch.
    pub children: Option<Vec<Entry<K>>>,
}

impl<K> Entry<K> {
    pub fn new(key: K, title: impl Into<SharedString>) -> Self {
        Self {
            key,
            title: title.into(),
            detail: None,
            glyph: None,
            children: None,
        }
    }
    pub fn branch(mut self, children: Vec<Self>) -> Self {
        self.children = Some(children);
        self
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }
    pub fn glyph(mut self, path: impl Into<SharedString>) -> Self {
        self.glyph = Some(path.into());
        self
    }
}

/// A row in display order for hosts that already manage a flattened tree.
/// Keys must be unique within this tree and stable through sorting and filtering.
#[derive(Clone)]
pub struct TreeRow<K> {
    pub key: K,
    pub title: SharedString,
    pub detail: Option<SharedString>,
    pub glyph: Option<SharedString>,
    pub depth: usize,
    /// None for a leaf, Some(expanded) for a folder.
    pub open: Option<bool>,
}

#[derive(Clone)]
pub struct Tree<K> {
    rows: Rc<[TreeRow<K>]>,
    compact: bool,
}
#[derive(Debug, PartialEq)]
pub enum Action<K> {
    Select(K),
    Activate(K),
    Disclose(K, bool),
}

impl<K: Clone + PartialEq + 'static> Tree<K> {
    pub fn new(entries: &[Entry<K>], expanded: impl Fn(&K) -> bool) -> Self {
        let mut rows = Vec::new();
        let mut stack = vec![entries.iter()];
        while let Some(level) = stack.last_mut() {
            let Some(entry) = level.next() else {
                stack.pop();
                continue;
            };
            let open = entry.children.as_ref().map(|_| expanded(&entry.key));
            rows.push(TreeRow {
                key: entry.key.clone(),
                depth: stack.len() - 1,
                open,
                title: entry.title.clone(),
                detail: entry.detail.clone(),
                glyph: entry.glyph.clone(),
            });
            if open == Some(true)
                && let Some(children) = &entry.children
            {
                stack.push(children.iter());
            }
        }
        Self::from_rows(rows)
    }
    /// Supply only rows visible after expansion. Rendering is still virtualized.
    pub fn from_rows(rows: Vec<TreeRow<K>>) -> Self {
        Self {
            rows: rows.into(),
            compact: false,
        }
    }
    /// Reduce row height without scaling down the text, glyphs or indent.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
    pub fn rows(&self) -> &[TreeRow<K>] {
        &self.rows
    }
    pub fn visible(&self) -> impl ExactSizeIterator<Item = &K> {
        self.rows.iter().map(|line| &line.key)
    }

    /// Searchable leaf labels, excluding folders and other disclosure rows.
    pub fn leaves(&self) -> impl Iterator<Item = (&K, &str)> {
        self.rows
            .iter()
            .filter(|line| line.open.is_none())
            .map(|line| (&line.key, line.title.as_ref()))
    }

    pub fn render(
        &self,
        id: impl Into<ElementId>,
        theme: Theme,
        selected: Option<K>,
        action: impl Fn(Action<K>, &mut App) + 'static,
    ) -> Div
    where
        K: Hash,
    {
        self.render_with(id, theme, selected, action, |_, _, _| gpui::Empty)
    }
    pub fn render_with<E: IntoElement>(
        &self,
        id: impl Into<ElementId>,
        theme: Theme,
        selected: Option<K>,
        action: impl Fn(Action<K>, &mut App) + 'static,
        trailing: impl Fn(&TreeRow<K>, &mut gpui::Window, &mut App) -> E + 'static,
    ) -> Div
    where
        K: Hash,
    {
        let rows = self.rows.clone();
        let height = if self.compact {
            theme.height * 0.75
        } else {
            theme.height
        };
        let action = Rc::new(action);
        column().size_full().child(
            virtual_rows(id, rows.len(), move |index, w, cx| {
                let line = &rows[index];
                let key = line.key.clone();
                let open = line.open;
                let dispatch = action.clone();
                let item = theme
                    .item(item_id(&key), selected.as_ref() == Some(&key))
                    .h(px(height))
                    .flex_1()
                    .on_click(move |event, _, cx| {
                        let action = if let Some(open) = open {
                            Action::Disclose(key.clone(), !open)
                        } else if event.click_count() == 2 {
                            Action::Activate(key.clone())
                        } else {
                            Action::Select(key.clone())
                        };
                        dispatch(action, cx);
                    });
                row()
                    .w_full()
                    .child(tree_item(item, theme, line))
                    .child(trailing(line, w, cx))
            })
            .size_full(),
        )
    }
}

impl Theme {
    pub fn sidebar(
        self,
        title: impl Into<SharedString>,
        actions: impl IntoElement,
        body: impl IntoElement,
    ) -> Div {
        self.surface()
            .child(
                self.navigation_heading()
                    .child(self.title(title).flex_1())
                    .child(actions),
            )
            .child(column().flex_1().child(body))
    }
    pub fn item(self, id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
        self.button(id)
            .justify_start()
            .when(selected, |el| self.selected_row(el))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flatten_respects_hidden_descendants_and_empty_folders() {
        let files = [
            Entry::new(1, "Samples")
                .branch(vec![Entry::new(2, "Room").branch(vec![Entry::new(3, "A")])]),
            Entry::new(4, "Empty").branch(vec![]),
        ];
        assert_eq!(
            Tree::new(&files, |key| *key != 1)
                .visible()
                .copied()
                .collect::<Vec<_>>(),
            [1, 4]
        );
        let tree = Tree::new(&files, |_| true);
        assert_eq!(tree.rows()[2].depth, 2);
        assert_eq!(tree.rows()[3].open, Some(true));
    }
}
