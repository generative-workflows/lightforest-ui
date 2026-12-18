use super::*;
use crate::{
    gesture::{Phase, drag},
    layout::{self, fitted},
};
use gpui::{App, CursorStyle, ElementId, Stateful};

#[derive(Clone, Copy)]
pub enum Mark {
    Platform,
    Warning,
    Error,
    Info,
}
#[derive(Clone, Copy)]
pub enum PreviewSize {
    Small,
    Medium,
    Fit,
}

impl Theme {
    pub fn mark(self, id: impl Into<ElementId>, kind: Mark) -> Stateful<Div> {
        let (name, color) = match kind {
            Mark::Platform => ("sigil", self.accent),
            Mark::Warning => ("warning", WARNING),
            Mark::Error => ("error", ERROR),
            Mark::Info => ("info", self.muted),
        };
        let tint = Self {
            foreground: color,
            ..self
        };
        self.button(id)
            .px_0()
            .w(px(self.height))
            .child(tint.icon(glyph(name).unwrap_or_default()))
    }
    pub fn summary(self) -> Div {
        column().w_full().bg(rgb(self.surface)).py(px(self.gap))
    }
    pub fn readout(
        self,
        title: impl Into<SharedString>,
        value: impl Into<SharedString>,
        icon: Option<&str>,
    ) -> Div {
        row()
            .px(px(self.gap * 2.5))
            .py(px(self.gap))
            .gap(px(self.gap))
            .child(
                self.text(TextStyle::Panel, title)
                    .text_color(rgb(self.muted))
                    .truncate()
                    .flex_1(),
            )
            .when_some(icon.and_then(glyph), |line, path| {
                line.child(self.icon(path))
            })
            .child(self.text(TextStyle::Mono, value))
    }
    pub fn panel_rows(self, id: impl Into<ElementId>, scroll: bool) -> Stateful<Div> {
        column()
            .id(id)
            .w_full()
            .bg(rgb(self.surface))
            .when(scroll, |d| d.flex_1().overflow_y_scroll())
    }
    pub fn node_section<E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        change: impl Fn(bool, &mut App) + 'static,
        actions: impl IntoElement,
        body: impl FnOnce() -> E,
    ) -> Stateful<Div> {
        let scale = self.height / HEIGHT;
        let head = section_row(scale, true)
            .id("header")
            .flex_1()
            .child(label(title).truncate())
            .child(
                self.icon(
                    glyph(if open {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    })
                    .unwrap_or_default(),
                ),
            )
            .on_click(move |_, _, cx| change(!open, cx));
        column()
            .id(id)
            .w_full()
            .child(row().child(head).child(actions))
            .when(open, |el| el.child(body()))
    }
}
/// Scale from natural graph units. The builder receives the effective zoom
/// so the node and all its children can use the same drawing rules.
pub fn preview<E: IntoElement>(
    natural: [f32; 2],
    size: PreviewSize,
    build: impl FnOnce(f32) -> E + 'static,
) -> Div {
    fitted(move |bounds| {
        let [w, h] = natural.map(|v| v.max(1.));
        let max = match size {
            PreviewSize::Small => 0.45,
            PreviewSize::Medium => 0.75,
            PreviewSize::Fit => 1.,
        };
        let zoom = (f32::from(bounds.width) / w)
            .min(f32::from(bounds.height) / h)
            .clamp(0., max);
        row()
            .size_full()
            .justify_center()
            .overflow_hidden()
            .child(div().w(px(w * zoom)).h(px(h * zoom)).child(build(zoom)))
    })
}
pub fn draggable_marker(
    id: impl Into<ElementId>,
    position: Point<Pixels>,
    limit: Point<Pixels>,
    content: impl IntoElement,
    change: impl Fn(Point<Pixels>, Phase, &mut App) + 'static,
) -> Div {
    let p = layout::constrain(position, limit);
    layout::place(p)
        .child(content)
        .child(drag(id, p, CursorStyle::OpenHand, move |d, cx| {
            change(layout::constrain(d.initial + d.delta, limit), d.phase, cx)
        }))
}
