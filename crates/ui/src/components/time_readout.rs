use gpui::{Div, ParentElement, SharedString, Styled};

use crate::layout::row;
use crate::style::mono;
use crate::theme::Theme;

/// Display a preformatted clock or frame number without parsing it.
pub fn time_readout(theme: &Theme, text: impl Into<SharedString>) -> Div {
    row()
        .justify_center()
        .flex_none()
        .min_w(theme.control_height * 3.75)
        .h(theme.control_height)
        .bg(theme.canvas)
        .child(
            mono(theme, text)
                .text_color(theme.foreground)
                .text_size(theme.control_height * (14. / 32.))
                .whitespace_nowrap(),
        )
}
