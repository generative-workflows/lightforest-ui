use super::{Cx, Sample, center, update};
use crate::stories::Piece::*;
use gpui::{Div, prelude::*, px, rgb};
use lightforest_ui::{
    layout::{self, GridError, Template},
    theme::{Theme, column, label, row},
};

fn cell(text: impl Into<gpui::SharedString>, t: Theme) -> Div {
    row()
        .min_h(px(38.))
        .justify_center()
        .bg(rgb(t.field))
        .border_1()
        .border_color(rgb(t.border))
        .child(label(text))
}
fn grid(t: Theme) -> Result<Div, GridError> {
    use layout::Track::{Content, Fraction};
    layout::Grid::new(
        Template::new(&["browser signal signal", "browser level gain"])?.tracks(
            &[Content, Fraction(1.), Fraction(1.)],
            &[Content, Fraction(1.)],
        )?,
    )
    .compact(
        480.,
        Template::new(&["browser browser", "signal signal", "level gain"])?,
    )
    .gap(6.)
    .cell("browser", cell("Browser", t).px(px(16.)).size_full())
    .cell("signal", cell("Signal", t).size_full())
    .cell("level", cell("Level", t).size_full())
    .cell("gain", cell("Gain", t).size_full())
    .build()
}

impl Sample {
    pub fn layout(&self, t: Theme, cx: &Cx) -> Div {
        let gap = px([4., 12., 22.][self.selected]);
        let cells = || ["One", "Two", "Three"].map(|s| cell(s, t).flex_1());
        let spacing = || self.modes(["4 px", "12 px", "22 px"], t, cx);
        let toggle = cx.listener(|s, _, _, cx| {
            s.enabled = !s.enabled;
            cx.notify()
        });
        let content = center();
        match self.piece {
            Row => content
                .child(row().w_full().gap(gap).children(cells()))
                .child(spacing()),
            Column => content
                .child(column().w_full().gap(gap).children(cells()))
                .child(spacing()),
            Cached => content
                .child(column().w_full().h(px(126.)).children(self.drawing.clone()))
                .child(self.slider(t, cx))
                .child(
                    t.button("count")
                        .bg(rgb(t.control))
                        .child(label(format!("Count   {}", self.count)))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            cx.notify()
                        })),
                ),
            Grid => content.child(grid(t).unwrap_or_else(|e| label(e.to_string()))),
            Flow | AutoFit => {
                let items = (1..=6).map(|n| cell(format!("Cell {n}"), t));
                if self.piece == Flow {
                    content
                        .child(
                            layout::flow((self.selected + 2) as u16)
                                .gap(px(6.))
                                .w_full()
                                .children(items),
                        )
                        .child(self.modes(["Two", "Three", "Four"], t, cx))
                } else {
                    content.child(layout::auto_fit(120., 6., items))
                }
            }
            Rule => content
                .child(label("Above"))
                .child(layout::rule())
                .child(label("Below")),
            Scroll => column()
                .size_full()
                .relative()
                .child(
                    layout::scroll("scroll")
                        .track_scroll(&self.scroll)
                        .pr(px(layout::SCROLLBAR_WIDTH))
                        .gap(px(4.))
                        .children((1..=80).map(|i| cell(format!("Row {i}"), t).flex_none())),
                )
                .child(t.scrollbar("bar", &self.scroll)),
            ControlField => content.child(t.field("Gain", self.slider(t, cx))),
            ControlGroup => content.child(t.group(
                "group",
                "Channel",
                self.enabled,
                update(cx, |s, v| s.enabled = v),
                || t.field("Gain", self.slider(t, cx)),
            )),
            PanelRows => content
                .child(
                    t.panel_rows("rows", false)
                        .child(t.control_field("Level", 1., self.enabled, self.slider(t, cx)))
                        .child(t.control_field(
                            "Mode",
                            1.,
                            self.enabled,
                            label(if self.enabled { "Compact" } else { "In node" }),
                        )),
                )
                .child(
                    t.checkbox("compact", "Compact rows", self.enabled)
                        .on_click(toggle),
                ),
            Sidebar => {
                let toggle = t
                    .button("collapse")
                    .child(if self.enabled { "Close" } else { "Library" })
                    .on_click(toggle);
                if !self.enabled {
                    return content.child(toggle);
                }
                let body = t.navigation_footer(
                    "preview",
                    self.history.value().amount * 145.,
                    cell("Samples", t),
                    cell("Preview", t).h_full(),
                    {
                        let change = super::amount(cx);
                        move |h, p, cx| change(h.min(200.) / 145., p, cx)
                    },
                );
                content.child(t.sidebar("Library", toggle, body))
            }
            _ => unreachable!("only layout examples dispatch here"),
        }
    }
}
