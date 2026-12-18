use super::*;
use crate::layout::fitted;
use gpui::SharedString;

/// Sample the midpoints of visible thumbnail cells in source ticks. The
/// callback supplies cached frames and is never called for offscreen cells.
pub fn clip_filmstrip<E: IntoElement>(
    clip: Clip,
    visible: Range<u32>,
    width: f32,
    frame: impl Fn(u32) -> E + 'static,
) -> Div {
    fitted(move |size| {
        let a = visible.start.max(clip.start());
        let b = visible.end.min(clip.end());
        let mut strip = row().size_full().overflow_hidden();
        if a >= b || size.width <= px(0.) {
            return strip;
        }
        let n = ((f32::from(size.width) / width.max(1.)).ceil() as u32)
            .clamp(1, 1024)
            .min(b - a);
        for i in 0..n {
            let tick = a + ((u64::from(b - a) * u64::from(2 * i + 1)) / u64::from(2 * n)) as u32;
            if let Some((source, _)) = clip.layer(tick) {
                strip = strip.child(
                    div()
                        .w(relative(1. / n as f32))
                        .h_full()
                        .child(frame(source)),
                )
            }
        }
        strip
    })
}
/// Compose from back to front. The host chooses how to draw each source.
pub fn clip_stack<K: Clone, E: IntoElement>(
    lane: &Lane<K>,
    time: u32,
    render: impl Fn(&K, u32) -> E,
) -> Div {
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .children(lane.layers(time).map(|(k, t, alpha)| {
            column()
                .absolute()
                .inset_0()
                .size_full()
                .opacity(alpha)
                .child(render(k, t))
        }))
}
impl Theme {
    pub fn track_header(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        selected: bool,
        actions: impl IntoElement,
    ) -> Stateful<Div> {
        self.track_heading(id, title, selected, self.border, gpui::Empty, actions)
    }
    pub fn track_heading(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        selected: bool,
        color: u32,
        icon: impl IntoElement,
        actions: impl IntoElement,
    ) -> Stateful<Div> {
        self.item(id, selected)
            .w_full()
            .min_w_0()
            .bg(rgb(if selected {
                self.navigation_active
            } else {
                self.field
            }))
            .border_l(px(self.gap))
            .border_color(rgb(color))
            .gap(px(self.gap * 2.))
            .px(px(self.gap * 2.))
            .h_full()
            .child(icon)
            .child(self.text(TextStyle::Label, title).truncate().flex_1())
            .child(actions)
    }
}
