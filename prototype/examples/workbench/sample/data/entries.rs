use crate::sample::{Cx, Sample, update};
use gpui::{Div, ListAlignment, ListOffset, ListState, prelude::*, px, rgb};
use lightforest_ui::{
    navigation::variable_rows,
    theme::{TextStyle, Theme, column},
};
use std::{cell::OnceCell, rc::Rc};

use super::progress;

pub struct Entries {
    rows: OnceCell<ListState>,
    expanded: Option<usize>,
}
impl Default for Entries {
    fn default() -> Self {
        Self {
            rows: OnceCell::new(),
            expanded: Some(0),
        }
    }
}

impl Sample {
    pub fn variable_rows(&self, t: Theme, cx: &Cx) -> Div {
        let entries = &self.data.entries;
        let rows = entries
            .rows
            .get_or_init(|| ListState::new(10_000, ListAlignment::Top, px(80.)));
        let first = rows.clone();
        let last = rows.clone();
        let selected = entries.expanded;
        let expand = Rc::new(update(cx, |s, i: usize| {
            let entries = &mut s.data.entries;
            let old = entries.expanded;
            entries.expanded = (old != Some(i)).then_some(i);
            if let Some(rows) = entries.rows.get() {
                for index in old.into_iter().chain(entries.expanded) {
                    rows.remeasure_items(index..index + 1);
                }
            }
        }));
        let actions =
            t.region_actions()
                .child(t.button("start").child("First").on_click(cx.listener(
                    move |_, _, _, cx| {
                        first.scroll_to(ListOffset::default());
                        cx.notify()
                    },
                )))
                .child(
                    t.button("end")
                        .child("Last")
                        .on_click(cx.listener(move |_, _, _, cx| {
                            last.scroll_to_end();
                            cx.notify()
                        })),
                );
        let list = variable_rows("jobs", t, rows, move |i, _, _| {
            let expand = expand.clone();
            let open = selected == Some(i);
            let header = t
                .item("details", open)
                .w_full()
                .pr(px(16.))
                .child(t.icon(if open { "M6 9l6 6 6-6" } else { "M9 6l6 6-6 6" }))
                .child(t.text(TextStyle::Label, format!("Render {:05}", i + 1)))
                .child(column().flex_1())
                .child(
                    t.text(TextStyle::Control, format!("{}%", progress(i)))
                        .text_color(rgb(t.muted)),
                )
                .on_click(move |_, _, cx| expand(i, cx));
            column()
                .id(i)
                .w_full()
                .border_b_1()
                .border_color(rgb(t.line))
                .child(header)
                .when(open, |el| el.child(details(t, i)))
        });
        column()
            .size_full()
            .child(actions)
            .child(column().flex_1().child(list))
    }
}

fn details(t: Theme, i: usize) -> Div {
    column()
        .pl(px(32.))
        .pr(px(16.))
        .pb(px(12.))
        .gap(px(t.gap))
        .child(
            t.text(
                TextStyle::Control,
                format!("Frames {}–{}  ·  24 fps", i * 48 + 1, i * 48 + 48),
            )
            .text_color(rgb(t.muted)),
        )
        .child(t.progress(progress(i) as f32 / 100.))
}
