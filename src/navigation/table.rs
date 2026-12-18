//! A compact table for uniform rows. Only visible cells construct elements.
use super::virtual_rows;
use crate::{
    item_id,
    layout::SCROLLBAR_WIDTH,
    theme::{TextStyle, Theme, column, glyph, row},
};
use gpui::{
    App, Div, ElementId, Role, SharedString, Stateful, UniformListScrollHandle, prelude::*, px,
    relative, rgb,
};
use std::{hash::Hash, rc::Rc};

/// The width is proportional to this column's share of the total weight.
/// A weight of zero is treated as one.
#[derive(Clone)]
pub struct TableColumn<C> {
    pub key: C,
    pub title: SharedString,
    pub weight: u16,
    pub sortable: bool,
}

impl<C> TableColumn<C> {
    pub fn new(key: C, title: impl Into<SharedString>) -> Self {
        Self {
            key,
            title: title.into(),
            weight: 1,
            sortable: false,
        }
    }
    pub fn weight(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort<C> {
    Ascending(C),
    Descending(C),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableAction<K, C> {
    Select(K),
    Activate(K),
    Sort(Sort<C>),
}

impl<C: Eq + Clone + 'static> TableColumn<C> {
    fn header(
        &self,
        cell: Stateful<Div>,
        t: Theme,
        sort: Option<&Sort<C>>,
        request: impl Fn(Sort<C>, &mut App) + 'static,
    ) -> Stateful<Div> {
        let active = match sort {
            Some(Sort::Ascending(key)) if key == &self.key => Some(true),
            Some(Sort::Descending(key)) if key == &self.key => Some(false),
            _ => None,
        };
        cell.h_full()
            .role(Role::ColumnHeader)
            .text_color(rgb(if active.is_some() {
                t.foreground
            } else {
                t.muted
            }))
            .child(t.text(TextStyle::Label, self.title.clone()).truncate())
            .when_some(
                active.and_then(|ascending| {
                    glyph(if ascending {
                        "chevron-up"
                    } else {
                        "chevron-down"
                    })
                }),
                |cell, path| cell.child(t.icon(path)),
            )
            .when(self.sortable, |cell| {
                let key = self.key.clone();
                let next = if active == Some(true) {
                    Sort::Descending(key)
                } else {
                    Sort::Ascending(key)
                };
                cell.cursor_pointer()
                    .hover(move |s| s.bg(rgb(t.hover)))
                    .on_click(move |_, _, cx| request(next.clone(), cx))
            })
    }
}

/// The host supplies the ordered keys and applies sort requests. Row and
/// column keys must be unique within their respective axes. Reuse the scroll
/// handle across frames. Selection stays attached to the row key.
#[derive(Clone)]
pub struct Table<K, C> {
    pub columns: Rc<[TableColumn<C>]>,
    pub items: Rc<[K]>,
    pub selected: Option<K>,
    pub sort: Option<Sort<C>>,
    pub scroll: UniformListScrollHandle,
}

impl<K, C> Table<K, C>
where
    K: Clone + Hash + Eq + 'static,
    C: Clone + Hash + Eq + 'static,
{
    pub fn new(columns: impl Into<Rc<[TableColumn<C>]>>, items: impl Into<Rc<[K]>>) -> Self {
        Self {
            columns: columns.into(),
            items: items.into(),
            selected: None,
            sort: None,
            scroll: UniformListScrollHandle::new(),
        }
    }

    pub fn render<E: IntoElement>(
        &self,
        id: impl Into<ElementId>,
        t: Theme,
        empty: impl IntoElement,
        build: impl Fn(&K, &C) -> E + 'static,
        action: impl Fn(TableAction<K, C>, &mut App) + 'static,
    ) -> Stateful<Div> {
        let action = Rc::new(action);
        let weight = |c: &TableColumn<C>| f32::from(c.weight.max(1));
        let total = self.columns.iter().map(weight).sum::<f32>().max(1.);
        let cell = move |c: &TableColumn<C>| {
            row()
                .id(item_id(&c.key))
                .w(relative(weight(c) / total))
                .flex_none()
                .overflow_hidden()
                .px(px(t.gap * 2.))
                .gap(px(t.gap))
        };
        let band = move || {
            row()
                .w_full()
                .h(px(t.compact_height()))
                .flex_none()
                .pr(px(SCROLLBAR_WIDTH))
        };
        let header = band()
            .id("header")
            .role(Role::Row)
            .border_b_1()
            .border_color(rgb(t.line))
            .children(self.columns.iter().map(|c| {
                let action = action.clone();
                c.header(cell(c), t, self.sort.as_ref(), move |next, cx| {
                    action(TableAction::Sort(next), cx)
                })
            }));
        let root = column()
            .id(id)
            .role(Role::Table)
            .size_full()
            .overflow_hidden()
            .child(header);
        if self.items.is_empty() || self.columns.is_empty() {
            return root.child(empty);
        }
        let keys = self.items.clone();
        let columns = self.columns.clone();
        let selected = self.selected.clone();
        let body = virtual_rows("rows", keys.len(), move |i, _, _| {
            let key = keys[i].clone();
            let action = action.clone();
            let chosen = selected.as_ref() == Some(&key);
            band()
                .id(item_id(&key))
                .role(Role::Row)
                .when(chosen, |r| t.selected_row(r))
                .hover(move |s| s.bg(rgb(t.hover)))
                .children(
                    columns
                        .iter()
                        .map(|c| cell(c).role(Role::Cell).child(build(&key, &c.key))),
                )
                .on_click(move |e, _, cx| {
                    action(
                        if e.click_count() == 2 {
                            TableAction::Activate(key.clone())
                        } else {
                            TableAction::Select(key.clone())
                        },
                        cx,
                    )
                })
        })
        .track_scroll(&self.scroll);
        root.child(
            column()
                .relative()
                .flex_1()
                .overflow_hidden()
                .child(body)
                .child(t.scrollbar("scrollbar", &self.scroll)),
        )
    }
}
