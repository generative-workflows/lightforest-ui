use gpui::{Axis, Div, InteractiveElement, ParentElement, Styled, div, px};

use crate::theme::Theme;

/// The caller positions this ten-pixel hit area and sets its length.
pub fn scroll_thumb(theme: &Theme, axis: Axis, dragging: bool) -> Div {
    // Keep the layout fixed. Hover paints the extra two pixels inside the hit area.
    let track = div().relative().group("scroll-thumb");
    let thumb = div().absolute().inset(px(4.)).bg(if dragging {
        theme.foreground
    } else {
        theme.control.blend(theme.hover)
    });
    let hover = div()
        .absolute()
        .inset(px(4.))
        .group_hover("scroll-thumb", |s| s.bg(theme.muted));
    let inset = px(if dragging { 0. } else { 2. });
    match axis {
        Axis::Vertical => track
            .w(px(10.))
            .child(thumb.left(inset))
            .children((!dragging).then(|| hover.left_0())),
        Axis::Horizontal => track
            .h(px(10.))
            .child(thumb.top(inset))
            .children((!dragging).then(|| hover.top_0())),
    }
}
