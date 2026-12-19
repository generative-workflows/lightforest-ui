use gpui::{
    AnyElement, App, Div, IntoElement, ParentElement, RenderOnce, StyleRefinement, Styled, Window,
    div,
};

/// Children share the same space, with later children painted on top.
/// Position a child relative to the stack with GPUI's `.absolute()` and edge offsets.
pub fn stack() -> Stack {
    Stack(div().grid().grid_cols(1).grid_rows(1).min_w_0().min_h_0())
}

#[derive(IntoElement)]
pub struct Stack(Div);

impl ParentElement for Stack {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        // A wrapper places even unstyled children in the same grid cell.
        self.0.extend(elements.into_iter().map(|element| {
            div()
                .col_start(1)
                .row_start(1)
                .relative()
                .flex()
                .items_start()
                .min_w_0()
                .min_h_0()
                .child(element)
                .into_any_element()
        }));
    }
}

impl Styled for Stack {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}

impl Stack {
    /// Finish the stack so GPUI listeners can be attached to its container.
    pub fn into_div(self) -> Div {
        self.0
    }
}

impl RenderOnce for Stack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.into_div()
    }
}
