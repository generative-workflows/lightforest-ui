//! Local display overlays. Only items mounted together participate in a stack.
mod text;

use std::cmp::Reverse;

use gpui::{
    Anchor, AnyElement, App, ClickEvent, Div, ElementId, MouseButton, RenderOnce, Window, div,
    prelude::*, px, rgb,
};

use super::{Probe, column, probe};
use crate::theme::{Theme, glyph};

pub use text::TextOverlay;

enum Content {
    Text(TextOverlay),
    Inspect(ElementId, Box<dyn FnOnce(Option<Probe>) -> TextOverlay>),
    Widget(AnyElement),
}

/// A single display item. Use directly or add to [Overlays] to share space.
#[derive(IntoElement)]
pub struct Overlay {
    gap: f32,
    anchor: Anchor,
    priority: i32,
    content: Content,
}

impl Theme {
    fn place(self, content: Content) -> Overlay {
        Overlay {
            gap: self.gap,
            anchor: Anchor::TopLeft,
            priority: 0,
            content,
        }
    }

    /// Place any ordinary GPUI child, such as a custom toolbar, over a display.
    pub fn overlay(self, child: impl IntoElement) -> Overlay {
        self.place(Content::Widget(child.into_any_element()))
    }

    /// A primary action in the top right. The caller owns execution and status.
    pub fn run_overlay(
        self,
        id: impl Into<ElementId>,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Overlay {
        let shade =
            |amount| u32::from(rgb(self.foreground).blend(rgb(self.surface).alpha(amount))) >> 8;
        let ink = Theme {
            foreground: self.surface,
            hover: shade(0.10),
            border: shade(0.22),
            ..self
        };
        let button = ink
            .action(id, "Run")
            .flex_none()
            .w(px(self.height * 3.5))
            .bg(rgb(self.foreground))
            .child(ink.icon(glyph("arrow-right").expect("arrow-right is a built-in glyph")))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |e, w, cx| {
                cx.stop_propagation();
                click(e, w, cx);
            });
        self.overlay(button).at(Anchor::TopRight)
    }

    /// One local stacking context per viewer. Mount it after the picture.
    pub fn overlays(self) -> Overlays {
        Overlays::new(self.gap)
    }
}

impl Overlay {
    pub fn at(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Larger numbers sit closer to the edge. Ties retain insertion order.
    pub fn priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }
}

impl RenderOnce for Overlay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Overlays::new(self.gap).child(self)
    }
}

/// A collection of labels and controls sharing the same display coordinates.
#[derive(IntoElement)]
pub struct Overlays {
    items: Vec<Overlay>,
    gap: f32,
    inset: [f32; 2],
}

impl Overlays {
    fn new(gap: f32) -> Self {
        Self {
            items: vec![],
            gap,
            inset: [gap * 2.; 2],
        }
    }

    /// Inward distances from the horizontal and vertical edges in logical pixels.
    /// Guides and probes always refer to the full display.
    pub fn inset(mut self, x: f32, y: f32) -> Self {
        self.inset = [x.max(0.), y.max(0.)];
        self
    }

    pub fn child(mut self, item: impl Into<Overlay>) -> Self {
        self.items.push(item.into());
        self
    }

    fn layer(mut self, at: Option<Probe>) -> Div {
        self.items
            .sort_by_key(|item| (item.anchor as u8, Reverse(item.priority)));
        let mut marks = vec![];
        let mut stacks = vec![];
        let mut items = self.items.into_iter().peekable();
        while let Some(item) = items.peek() {
            let anchor = item.anchor;
            let mut stack = column()
                .absolute()
                .inset_0()
                .px(px(self.inset[0]))
                .py(px(self.inset[1]))
                .gap(px(self.gap));
            stack = match anchor {
                Anchor::TopLeft | Anchor::BottomLeft | Anchor::LeftCenter => stack.items_start(),
                Anchor::TopRight | Anchor::BottomRight | Anchor::RightCenter => stack.items_end(),
                Anchor::TopCenter | Anchor::BottomCenter => stack.items_center(),
            };
            if anchor.is_bottom() {
                stack = stack.flex_col_reverse();
            } else if matches!(anchor, Anchor::LeftCenter | Anchor::RightCenter) {
                stack = stack.justify_center();
            }
            while let Some(item) = items.next_if(|item| item.anchor == anchor) {
                let child = item.content.resolve(at, &mut marks);
                stack = stack.child(child);
            }
            stacks.push(stack);
        }
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .children(marks)
            .children(stacks)
    }
}

impl RenderOnce for Overlays {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // All labels in a viewer sample the same local pointer once per move.
        let probe = self.items.iter().find_map(|item| match &item.content {
            Content::Inspect(id, _) => Some(id.clone()),
            _ => None,
        });
        match probe {
            Some(id) => probe::inspect(id, move |at| self.layer(at)),
            None => self.layer(None).absolute().inset_0(),
        }
    }
}
