use super::{Cx, Sample, update};
use crate::stories::Piece;
mod entries;
use gpui::{Div, prelude::*, px};
use lightforest_ui::{
    navigation::{Sort, Table, TableAction, TableColumn},
    plot::{Scale, sparkbars, sparkline},
    theme::{IMAGE, PINK, TextStyle, Theme, VIDEO, column, row},
};
use std::{cell::OnceCell, rc::Rc};

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Field {
    Shot,
    Trend,
    Progress,
}

#[derive(Default)]
pub struct Examples {
    queue: OnceCell<Table<usize, Field>>,
    entries: entries::Entries,
}

fn progress(shot: usize) -> usize {
    (shot * 37 + 18) % 101
}

fn trace(seed: usize) -> [f32; 60] {
    let phase = seed as f32 * 0.7;
    std::array::from_fn(|i| {
        let x = i as f32 * 0.23 + phase;
        0.5 + 0.22 * x.sin() + 0.12 * (x * 2.3 + phase).cos() + 0.1 * (x * 6.7).sin()
    })
}

fn queue() -> Table<usize, Field> {
    let mut table = Table::new(
        [
            TableColumn::new(Field::Shot, "Shot").sortable(),
            TableColumn::new(Field::Trend, "Activity"),
            TableColumn::new(Field::Progress, "Progress").sortable(),
        ],
        (1..=100).collect::<Vec<_>>(),
    );
    table.sort = Some(Sort::Ascending(Field::Shot));
    table
}

impl Sample {
    pub fn table(&self, t: Theme, cx: &Cx) -> Div {
        let table = self.data.queue.get_or_init(queue);
        let change = update(cx, |s, event| {
            let Some(table) = s.data.queue.get_mut() else {
                return;
            };
            match event {
                TableAction::Select(key) | TableAction::Activate(key) => table.selected = Some(key),
                TableAction::Sort(sort) => {
                    let (Sort::Ascending(field) | Sort::Descending(field)) = sort;
                    let order = Rc::make_mut(&mut table.items);
                    order.sort_by_key(|&key| {
                        if field == Field::Progress {
                            progress(key)
                        } else {
                            key
                        }
                    });
                    if matches!(sort, Sort::Descending(_)) {
                        order.reverse()
                    }
                    table.sort = Some(sort);
                    if let Some(index) = order.iter().position(|&key| Some(key) == table.selected) {
                        table
                            .scroll
                            .scroll_to_item(index, gpui::ScrollStrategy::Center);
                    }
                }
            }
        });
        column().size_full().child(table.render(
            "queue",
            t,
            "Empty",
            move |&key, field| {
                match field {
                    Field::Shot => t
                        .text(TextStyle::Control, format!("Shot {key:03}"))
                        .truncate(),
                    Field::Trend => {
                        row()
                            .w_full()
                            .h(px(16.))
                            .child(sparkline(trace(key), Scale::UNIT, IMAGE))
                    }
                    Field::Progress => row()
                        .w_full()
                        .gap(px(8.))
                        .child(
                            column()
                                .flex_1()
                                .child(t.progress(progress(key) as f32 / 100.)),
                        )
                        .child(
                            t.text(TextStyle::Control, format!("{}%", progress(key)))
                                .w(px(34.))
                                .text_right(),
                        ),
                }
            },
            change,
        ))
    }

    pub fn sparklines(&self, t: Theme, cx: &Cx) -> Div {
        let count = [15, 30, 60][self.selected];
        let bars = self.piece == Piece::Sparkbars;
        column()
            .size_full()
            .p(px(12.))
            .gap(px(12.))
            .child(
                row()
                    .w_full()
                    .child(self.modes(["15 s", "30 s", "60 s"], t, cx)),
            )
            .children(
                [("CPU", VIDEO), ("GPU", IMAGE), ("Memory", PINK)]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (name, color))| {
                        let data = trace(i);
                        let values = data[60 - count..].to_vec();
                        let plot = if bars {
                            sparkbars(values, Scale::UNIT, color)
                        } else {
                            sparkline(values, Scale::UNIT, color)
                        };
                        row()
                            .w_full()
                            .h(px(36.))
                            .gap(px(10.))
                            .child(t.text(TextStyle::Label, name).w(px(56.)))
                            .child(column().h(px(24.)).flex_1().child(plot))
                            .child(
                                t.text(TextStyle::Control, format!("{:.0}%", data[59] * 100.))
                                    .w(px(36.))
                                    .text_right(),
                            )
                    }),
            )
    }
}
