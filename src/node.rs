//! Scalable node pieces. Positions are in graph units, including the port anchors.
//! A host can reuse these for a node, a small browser preview or a custom editor.
mod parts;

use crate::theme::*;
use gpui::{
    Div, IntoElement, Pixels, Point, SharedString, div, prelude::*, px, relative, rgb, rgba,
};

pub use parts::{Mark, PreviewSize, draggable_marker, preview};

pub fn header(title: impl Into<SharedString>, scale: f32) -> Div {
    row().w_full().h(px(32. * scale)).gap(px(8. * scale)).child(
        Theme::default()
            .scaled(scale)
            .text(TextStyle::Body, title)
            .whitespace_nowrap()
            .overflow_hidden()
            .flex_1(),
    )
}

pub fn action(content: impl IntoElement, scale: f32) -> Div {
    row()
        .justify_center()
        .size(px(32. * scale))
        .bg(rgb(CONTROL))
        .cursor_pointer()
        .hover(|e| e.bg(rgb(HOVER)))
        .child(content)
}

/// The footer is a separate slot, anchored below the content. Keep the outline
/// inside the frame so changing selection never shifts its children or ports.
pub struct NodeFrame {
    pub size: Point<Pixels>,
    pub scale: f32,
    pub selected: bool,
    pub resizable: bool,
    pub progress: Option<f32>,
}
impl NodeFrame {
    pub fn render(
        self,
        heading: impl IntoElement,
        body: impl IntoElement,
        footer: Option<impl IntoElement>,
    ) -> Div {
        let s = self.scale;
        div()
            .relative()
            .w(self.size.x * s)
            .h(self.size.y * s)
            .overflow_hidden()
            .bg(rgb(SURFACE))
            .child(
                div()
                    .absolute()
                    .left(px(22. * s))
                    .right(px(12. * s))
                    .top(px(16. * s))
                    .child(heading),
            )
            .child(body)
            .children(footer)
            .when_some(self.progress, |d, f| {
                d.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .w(relative(f.clamp(0., 1.)))
                        .h(px(4. * s))
                        .bg(rgb(BRAND)),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .border(px(s.max(0.6)))
                    .border_color(rgb(if self.selected { INK } else { LINE })),
            )
            .when(self.selected && self.resizable, |d| {
                d.child(
                    label("◢")
                        .text_size(px(12. * s))
                        .line_height(px(14. * s))
                        .absolute()
                        .right_0()
                        .bottom_0(),
                )
            })
    }
}

pub fn section_row(scale: f32, heading: bool) -> Div {
    row()
        .h(px(if heading { 33. } else { 42. } * scale))
        .px(px(12. * scale))
        .border_t_1()
        .border_color(rgb(if heading { LINE } else { RULE }))
        .gap(px(8. * scale))
        .cursor_pointer()
        .justify_between()
}

pub fn marker(label: impl Into<SharedString>, color: u32, scale: f32) -> Div {
    div()
        .relative()
        .size(px(24. * scale))
        .rounded_full()
        .border_1()
        .border_color(rgb(color))
        .bg(rgba(color << 8 | 60))
        .cursor_pointer()
        .child(
            Theme::default()
                .scaled(scale)
                .text(TextStyle::Detail, label)
                .absolute()
                .top(px(-10. * scale))
                .left(px(18. * scale))
                .px(px(4. * scale))
                .bg(rgb(CANVAS)),
        )
}

pub fn control_field(
    title: impl Into<SharedString>,
    scale: f32,
    compact: bool,
    contents: impl IntoElement,
) -> Div {
    Theme::default().control_field(title, scale, compact, contents)
}
impl Theme {
    pub fn control_field(
        self,
        title: impl Into<SharedString>,
        scale: f32,
        compact: bool,
        contents: impl IntoElement,
    ) -> Div {
        row()
            .h(px(if compact { 23. } else { 32. * scale }))
            .w_full()
            .flex_shrink_0()
            .when(compact, |el| el.border_b_1().border_color(rgb(self.line)))
            .child(
                self.scaled(scale)
                    .text(TextStyle::Control, title)
                    .truncate()
                    .flex_1()
                    .when(compact, |el| el.pl(px(8.)).text_color(rgb(self.muted))),
            )
            .child(
                row()
                    .h_full()
                    .w(relative(if compact { 0.545 } else { 0.51 }))
                    .when(compact, |el| el.border_l_1().border_color(rgb(self.line)))
                    .child(contents),
            )
    }
}

/// A graph decoration. The caller owns its title, tint and canvas position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Annotation {
    Section,
    Title,
    Note,
}
impl Annotation {
    pub fn render(
        self,
        size: Point<Pixels>,
        s: f32,
        title: impl Into<SharedString>,
        color: u32,
        selected: bool,
    ) -> Div {
        let h = f32::from(size.y);
        let kind = self;
        let frame = div()
            .relative()
            .w(size.x * s)
            .h(size.y * s)
            .overflow_hidden();
        let outline = |color| {
            div()
                .absolute()
                .inset_0()
                .border(px(s.max(0.6)))
                .border_color(rgb(if selected { INK } else { color }))
        };
        frame
            .when(kind != Annotation::Title, |d| {
                d.bg(rgba(
                    (color << 8) | if kind == Annotation::Note { 245 } else { 25 },
                ))
            })
            .child(
                div()
                    .p(px(9. * s))
                    .text_color(rgb(if kind == Annotation::Note {
                        CANVAS
                    } else {
                        color
                    }))
                    .text_size(px(if kind == Annotation::Title {
                        h * 0.57 * s
                    } else {
                        18. * s
                    }))
                    .line_height(px(h.min(28.) * s))
                    .child(title.into()),
            )
            .when(selected || kind == Annotation::Section, |d| {
                d.child(outline(color))
            })
    }
}
