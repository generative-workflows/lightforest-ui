//! Each group can repeat a field name, regardless of its parent layout.
use super::headless::Harness;
use anyhow::{Result, ensure};
use gpui::{Context, Window, point, prelude::*, px};
use lightforest_ui::{
    layout::{Grid, Template, column, row},
    menu::{keyed_menu, menu},
    number::{NumberField, Range},
    theme::Theme,
};

#[derive(Clone, Copy, Debug)]
enum Layout {
    Column,
    Row,
    Grid,
}
struct Pair {
    levels: [f32; 2],
    order: [usize; 2],
    layout: Layout,
}

impl Render for Pair {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::app(cx);
        let groups = self.order.map(|i| {
            let name = ["Drums", "Bass"][i];
            let owner = cx.weak_entity();
            theme.group(
                name,
                name,
                true,
                |_, _| {},
                || {
                    NumberField::new(
                        "level",
                        Range::PERCENT,
                        self.levels[i],
                        0.,
                        move |level, _, cx| {
                            let _ = owner.update(cx, |p, cx| {
                                p.levels[i] = level;
                                cx.notify()
                            });
                        },
                    )
                },
            )
        });
        let [a, b] = groups;
        theme.surface().child(match self.layout {
            Layout::Column => column().child(a).child(b),
            Layout::Row => row().child(a.flex_1()).child(b.flex_1()),
            Layout::Grid => Grid::new(Template::new(&["one", "two"]).unwrap())
                .cell("one", a)
                .cell("two", b)
                .build()
                .unwrap(),
        })
    }
}
struct Menu {
    keyed: bool,
    entries: &'static [&'static str],
    selected: Option<&'static str>,
}
impl Render for Menu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let items = self.entries;
        let theme = Theme::app(cx);
        let at = point(px(18.), px(20.));
        let select = move |key, cx: &mut gpui::App| {
            let _ = owner.update(cx, |m, _| m.selected = key);
        };
        if self.keyed {
            // Both commands have the same label. Only the key distinguishes them.
            theme.surface().child(keyed_menu(
                theme,
                "options",
                at,
                items.iter().map(|&id| (id, "Option")),
                None,
                select,
            ))
        } else {
            theme.surface().child(menu(at, items, 1, move |index, cx| {
                select(index.map(|i| items[i]), cx)
            }))
        }
    }
}

pub fn check(scale: f32) -> Result<()> {
    for layout in [Layout::Column, Layout::Row, Layout::Grid] {
        let mut h = Harness::new(220., 128., scale, |_, cx| {
            cx.new(|_| Pair {
                levels: [20., 70.],
                order: [0, 1],
                layout,
            })
        })?;
        let levels =
            |s: &mut Harness<Pair>| s.cx.update(|cx| s.window.read_with(cx, |p, _| p.levels));
        h.click(70., 45.)?;
        h.press("right")?;
        ensure!(levels(&mut h)? == [21., 70.], "focus leaked in {layout:?}");
        h.cx.update(|cx| {
            h.window.update(cx, |p, _, cx| {
                p.order.reverse();
                cx.notify()
            })
        })?;
        h.draw()?;
        h.click(70., 45.)?;
        h.press("right")?;
        ensure!(
            levels(&mut h)? == [21., 71.],
            "focus after reordering {layout:?}"
        );
    }
    for keyed in [false, true] {
        let mut h = Harness::new(300., 150., scale, move |_, cx| {
            cx.new(|_| Menu {
                keyed,
                entries: &["A", "B"],
                selected: None,
            })
        })?;
        let selected =
            |s: &mut Harness<Menu>| s.cx.update(|cx| s.window.read_with(cx, |m, _| m.selected));
        h.down(80., 36., 1)?;
        h.cx.update(|cx| {
            h.window.update(cx, |m, _, cx| {
                m.entries = &["B", "A"];
                cx.notify()
            })
        })?;
        h.draw()?;
        h.up(80., 36.)?;
        ensure!(
            selected(&mut h)?.is_none(),
            "replacement menu command activated"
        );
        h.click(80., 36.)?;
        ensure!(selected(&mut h)? == Some("B"), "fresh menu click");
    }
    Ok(())
}
