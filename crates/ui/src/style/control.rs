use gpui::{Div, ElementId, InteractiveElement, Stateful, StatefulInteractiveElement, Styled};

use crate::{layout::row, theme::Theme};

/// Hairline color for panel edges, tab outlines and plot reference lines.
pub const LINE: u32 = 0x323232;

pub fn control(theme: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    row()
        .id(id)
        .justify_center()
        .h(theme.control_height)
        .px(theme.gap * 2.5)
        .gap(theme.gap * 1.5)
        .text_color(theme.foreground)
        .cursor_pointer()
        .hover(|style| style.bg(theme.control.blend(theme.hover)))
        .active(|style| style.bg(theme.control.blend(theme.pressed)))
}
