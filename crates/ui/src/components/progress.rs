use gpui::{Div, ParentElement, Styled, div, relative};

use crate::theme::Theme;

/// A full-width progress bar. Values outside the unit interval saturate.
pub fn progress(theme: &Theme, fraction: f32) -> Div {
    div()
        .h(theme.control_height / 8.)
        .w_full()
        .bg(theme.control)
        .child(
            div()
                .h_full()
                .w(relative(fraction.clamp(0., 1.)))
                .bg(theme.foreground),
        )
}
