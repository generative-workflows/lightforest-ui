use crate::{sample::Sample, stories::STORIES};
use gpui::{Context, Div, Entity, Render, Window, div, prelude::*, px, rgb};
use lightforest_ui::{
    forms::ChoiceStyle,
    graph,
    theme::{TextStyle, Theme, column, glyph, label},
};

pub struct Preview {
    active: usize,
    sample: Entity<Sample>,
    width: u16,
}
impl Preview {
    pub fn new(index: usize, w: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            active: index,
            sample: Sample::open(STORIES[index].piece, w, cx),
            width: 560,
        }
    }
    pub fn index(&self) -> usize {
        self.active
    }

    #[cfg(all(test, feature = "capture"))]
    pub fn current(&self) -> Entity<Sample> {
        self.sample.clone()
    }

    pub fn show(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.active = index;
        self.sample = Sample::open(STORIES[index].piece, w, cx);
        cx.notify();
    }
    fn header(&self, t: Theme, cx: &Context<Self>) -> Div {
        let story = &STORIES[self.active];
        let owner = cx.weak_entity();
        t.region_toolbar()
            .child(label(story.family).text_color(rgb(t.muted)))
            .child(t.icon("M9 6l6 6-6 6"))
            .child(t.text(TextStyle::Title, story.name).truncate())
            .child(div().flex_1())
            .child(
                t.choices(
                    "size",
                    ChoiceStyle::Segments,
                    [(320, "Compact"), (560, "Standard"), (0, "Fill")],
                    &self.width,
                    move |value, cx| {
                        let _ = owner.update(cx, |this, cx| {
                            this.width = value;
                            cx.notify();
                        });
                    },
                )
                .w(px(237.)),
            )
            .child(
                t.button("reset")
                    .child(t.icon(glyph("reset").unwrap_or_default()))
                    .child(label("Reset"))
                    .on_click(cx.listener(|this, _, w, cx| this.show(this.active, w, cx))),
            )
    }
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::app(cx);
        let story = &STORIES[self.active];
        let stage = column()
            .flex_1()
            .relative()
            .overflow_hidden()
            .child(div().absolute().inset_0().child(graph::graph([])))
            .child(
                column()
                    .absolute()
                    .inset_0()
                    .items_center()
                    .justify_center()
                    .p(px(24.))
                    .child(
                        column()
                            .id(self.sample.entity_id().as_u64())
                            .relative()
                            .w_full()
                            .h_full()
                            .max_h(px(364.))
                            .when(self.width > 0, |d| d.max_w(px(self.width as f32)))
                            .bg(rgb(t.surface))
                            .border_1()
                            .border_color(rgb(t.border))
                            .child(self.sample.clone()),
                    ),
            );
        let info = t
            .region_footer()
            .child(t.text(TextStyle::Mono, story.api).truncate())
            .child(div().text_color(rgb(t.muted)).child(story.hint));
        column()
            .size_full()
            .child(self.header(t, cx))
            .child(stage)
            .child(info)
    }
}
