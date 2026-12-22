//! Compact display legends. Data selection and formatting belong to the caller.
use gpui::{
    Anchor, AnyElement, App, Div, ElementId, RenderOnce, SharedString, Window, div, prelude::*, px,
    relative, rgb, rgba,
};

use super::{Content, Overlay};
use crate::layout::{Probe, column, row};
use crate::theme::{TextStyle, Theme};

/// A passive title with optional description and colored values.
#[derive(IntoElement)]
pub struct TextOverlay {
    ui: Theme,
    anchor: Anchor,
    priority: i32,
    title: SharedString,
    description: Option<SharedString>,
    stats: Vec<(SharedString, SharedString, u32)>,
    guide: Option<f32>,
    marker: Option<([f32; 2], u32)>,
}

impl Theme {
    /// Append as the last child of a relative, sized display. It takes no layout space.
    pub fn text_overlay(self, title: impl Into<SharedString>) -> TextOverlay {
        TextOverlay {
            ui: self,
            anchor: Anchor::TopLeft,
            priority: 0,
            title: title.into(),
            description: None,
            stats: Vec::new(),
            guide: None,
            marker: None,
        }
    }
}

impl TextOverlay {
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn stat(
        mut self,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        color: u32,
    ) -> Self {
        self.stats.push((label.into(), value.into(), color));
        self
    }

    /// Place a vertical guide at a fraction of the display width.
    pub fn guide(mut self, x: f32) -> Self {
        self.guide = Some(x);
        self
    }

    /// Mark a sample in normalized display coordinates, measured from the top left.
    pub fn marker(mut self, point: [f32; 2], color: u32) -> Self {
        self.marker = Some((point, color));
        self
    }

    /// Add details while hovering. The original text returns on exit.
    pub fn inspect(
        self,
        id: impl Into<ElementId>,
        sample: impl FnOnce(Self, Probe) -> Self + 'static,
    ) -> Overlay {
        let (ui, anchor, priority) = (self.ui, self.anchor, self.priority);
        ui.place(Content::Inspect(
            id.into(),
            Box::new(move |p| match p {
                Some(p) => sample(self, p),
                None => self,
            }),
        ))
        .at(anchor)
        .priority(priority)
    }

    /// Defaults to the top left. Coordinates for guides and markers stay display-relative.
    pub fn at(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Larger numbers sit closer to the edge. Ties retain insertion order.
    pub fn priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    fn pair(ui: Theme, (label, value, color): (SharedString, SharedString, u32)) -> Div {
        ui.row()
            .child(
                ui.text(TextStyle::Control, label)
                    .text_color(rgb(ui.muted))
                    .whitespace_nowrap(),
            )
            .child(
                ui.text(TextStyle::Mono, value)
                    .text_color(rgb(color))
                    .truncate(),
            )
    }

    fn label(self, marks: &mut Vec<Div>) -> Div {
        let ui = self.ui;
        let heading = row()
            .max_w_full()
            .gap(px(ui.gap * 2.))
            .child(
                ui.text(TextStyle::Panel, self.title)
                    .truncate()
                    .text_color(rgb(ui.foreground)),
            )
            .when_some(self.description, |line, text| {
                line.child(
                    ui.text(TextStyle::Control, text)
                        .truncate()
                        .text_color(rgb(ui.muted)),
                )
            });
        let text = column()
            .flex_none()
            .max_w_full()
            .px(px(ui.gap * 1.5))
            .py(px(ui.gap))
            .gap(px(ui.gap * 0.5))
            .bg(rgba(ui.canvas << 8 | 0xd9))
            .child(heading)
            .when(!self.stats.is_empty(), |body| {
                body.child(
                    row()
                        .flex_wrap()
                        .gap_x(px(ui.gap * 3.))
                        .children(self.stats.into_iter().map(|item| Self::pair(ui, item))),
                )
            });
        if let Some(x) = self.guide {
            marks.push(
                div()
                    .absolute()
                    .left(relative(x))
                    .top_0()
                    .h_full()
                    .w(px(1.))
                    .bg(rgba(ui.foreground << 8 | 0x60)),
            );
        }
        if let Some(([x, y], color)) = self.marker {
            marks.push(
                div()
                    .absolute()
                    .left(relative(x))
                    .top(relative(y))
                    .size(px(ui.gap * 2.))
                    .ml(px(-ui.gap))
                    .mt(px(-ui.gap))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(ui.canvas))
                    .bg(rgb(color)),
            );
        }
        text
    }
}

impl From<TextOverlay> for Overlay {
    fn from(text: TextOverlay) -> Self {
        let (anchor, priority) = (text.anchor, text.priority);
        text.ui
            .place(Content::Text(text))
            .at(anchor)
            .priority(priority)
    }
}

impl RenderOnce for TextOverlay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Overlay::from(self)
    }
}

impl Content {
    pub fn resolve(self, at: Option<Probe>, marks: &mut Vec<Div>) -> AnyElement {
        match self {
            Content::Text(text) => text.label(marks).into_any_element(),
            Content::Inspect(_, sample) => sample(at).label(marks).into_any_element(),
            Content::Widget(widget) => widget,
        }
    }
}
