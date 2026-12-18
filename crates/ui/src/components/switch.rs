use gpui::{Div, ElementId, ParentElement, Stateful, Styled, div, px};

use super::shared::control;
use crate::theme::Theme;

/// A controlled switch. The caller changes the value in its click listener.
pub fn switch(theme: &Theme, id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    let scale = theme.control_height / px(32.);
    let track = div()
        .flex()
        .items_center()
        .w(px(24. * scale))
        .h(px(14. * scale))
        .p(px(scale))
        .rounded_full();
    let (track, thumb) = if on {
        (track.justify_end().bg(theme.foreground), theme.surface)
    } else {
        (track.bg(theme.fill), theme.muted)
    };
    control(theme, id).child(track.child(div().rounded_full().size(px(12. * scale)).bg(thumb)))
}
