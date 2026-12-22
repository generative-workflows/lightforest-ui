//! Exercise the kit in an independent host with 10,000 keys.
use super::headless::Harness;
use anyhow::Result;
use gpui::{
    Context, ListAlignment, ListOffset, ListState, PlatformInput, ScrollDelta, ScrollEvent, point,
};
use lightforest_ui::{
    navigation::{Sort, Table, TableAction, TableColumn, variable_rows},
    plot::{Scale, sparkline},
    prelude::*,
};
use std::rc::Rc;

const COUNT: usize = 10_000;
struct Data {
    rows: ListState,
    table: Table<usize, usize>,
    expanded: bool,
}

#[derive(Default)]
struct Builds(usize);
impl gpui::Global for Builds {}

impl Render for Data {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::app(cx);
        let owner = cx.weak_entity();
        let open = self.expanded;
        let table = self.table.render(
            "table",
            t,
            "No rows",
            |&key, &col| {
                if col == 0 {
                    label(key.to_string())
                } else {
                    row().size_full().child(sparkline(
                        [0., 0.8, f32::NAN, 0.2, 0.3],
                        Scale::UNIT,
                        0xffffff,
                    ))
                }
            },
            move |event, cx| {
                let _ = owner.update(cx, |s, cx| {
                    let table = &mut s.table;
                    match event {
                        TableAction::Select(key) | TableAction::Activate(key) => {
                            table.selected = Some(key)
                        }
                        TableAction::Sort(sort) => {
                            table.sort = Some(sort);
                            let rows = Rc::make_mut(&mut table.items);
                            rows.sort_unstable();
                            if matches!(sort, Sort::Descending(_)) {
                                rows.reverse();
                            }
                        }
                    }
                    cx.notify()
                });
            },
        );
        let toggle = Rc::new(cx.listener(|s, _: &gpui::ClickEvent, _, cx| {
            s.expanded = !s.expanded;
            s.rows.remeasure_items(0..1);
            cx.notify();
        }));
        t.surface()
            .child(column().w_full().h(px(196.)).flex_none().child(table))
            .child(column().flex_1().child(variable_rows(
                "rows",
                t,
                &self.rows,
                move |i, _, cx| {
                    cx.default_global::<Builds>().0 += 1;
                    let height = if i == 0 && open {
                        72.
                    } else if i % 2 == 0 {
                        24.
                    } else {
                        40.
                    };
                    row()
                        .id(i)
                        .h(px(height))
                        .w_full()
                        .child(i.to_string())
                        .when(i == 0, |r| {
                            let toggle = toggle.clone();
                            r.on_click(move |e, w, cx| toggle(e, w, cx))
                        })
                },
            )))
    }
}

pub fn check() -> Result<()> {
    let mut h = Harness::new(320., 396., 1., |_, cx| {
        cx.new(|_| Data {
            rows: ListState::new(COUNT, ListAlignment::Top, px(64.)),
            expanded: false,
            table: Table::new(
                [
                    TableColumn::new(0, "Clip").sortable(),
                    TableColumn::new(1, "Trace").weight(2),
                ],
                (0..COUNT).collect::<Vec<_>>(),
            ),
        })
    })?;
    h.draw()?;
    let (rows, builds) = h.cx.update(|cx| {
        h.window
            .read_with(cx, |s, cx| (s.rows.clone(), cx.global::<Builds>().0))
    })?;
    assert!((1..60).contains(&builds), "built {builds} rows");
    assert!(rows.max_offset_for_scrollbar().y > px(300_000.));
    assert_eq!(rows.bounds_for_item(1).unwrap().top(), px(220.));
    h.click(20., 208.)?;
    assert_eq!(rows.bounds_for_item(1).unwrap().top(), px(268.));
    h.down(315., 206., 1)?;
    h.move_to(315., 304., true)?;
    h.up(315., 304.)?;
    let mid = rows.logical_scroll_top().item_ix;
    assert!((4000..7000).contains(&mid), "dragged to {mid}");
    h.event(PlatformInput::Scroll(ScrollEvent {
        position: point(px(45.), px(300.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-160.))),
        ..Default::default()
    }))?;
    assert!(rows.logical_scroll_top().item_ix > mid);
    rows.scroll_to_reveal_item(8500);
    h.draw()?;
    let revealed = rows.bounds_for_item(8500).unwrap();
    assert!(revealed.top() >= px(196.) && revealed.bottom() <= px(396.));
    rows.scroll_to_end();
    h.draw()?;
    assert_eq!(rows.bounds_for_item(COUNT - 1).unwrap().bottom(), px(396.));
    rows.set_follow_mode(gpui::FollowMode::Tail);
    rows.splice(COUNT..COUNT, 1);
    h.draw()?;
    assert!(rows.is_following_tail());
    assert_eq!(rows.bounds_for_item(COUNT).unwrap().bottom(), px(396.));
    rows.scroll_to(ListOffset::default());
    h.draw()?;
    assert_eq!(rows.logical_scroll_top().item_ix, 0);
    let state = |h: &mut Harness<Data>| {
        h.cx.update(|cx| {
            h.window
                .read_with(cx, |s, _| (s.table.sort, s.table.selected))
        })
    };
    h.click(38., 70.)?;
    h.click(166., 12.)?;
    assert_eq!(state(&mut h)?, (None, Some(1)));
    h.click(38., 12.)?;
    assert_eq!(state(&mut h)?, (Some(Sort::Ascending(0)), Some(1)));
    h.click(38., 12.)?;
    assert_eq!(state(&mut h)?, (Some(Sort::Descending(0)), Some(1)));
    h.click(170., 42.)?;
    assert_eq!(state(&mut h)?.1, Some(COUNT - 1));
    h.down(315., 38., 1)?;
    h.move_to(315., 117., true)?;
    h.up(315., 117.)?;
    h.click(38., 42.)?;
    assert!((2000..7000).contains(&state(&mut h)?.1.unwrap()));
    h.click(38., 12.)?;
    assert_eq!(state(&mut h)?.0, Some(Sort::Ascending(0)));
    assert_eq!(rows.logical_scroll_top().item_ix, 0);
    Ok(())
}
