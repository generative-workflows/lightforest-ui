use gpui::{Div, ParentElement, SharedString, Styled};

use super::{caption, dial};
use crate::layout::{column, row};
use crate::theme::Theme;

/// A compact dial, label and readout sharing one interaction target.
pub fn labeled_dial(
    theme: &Theme,
    label: impl Into<SharedString>,
    value: f32,
    readout: impl Into<SharedString>,
) -> Div {
    let height = theme.control_height * 0.875;
    let line = height * 0.5;
    row()
        .h(height)
        .gap(theme.gap * 1.5)
        .child(dial(theme, value, height))
        .child(
            column()
                .flex_1()
                .child(super::label(theme, label).line_height(line).truncate())
                .child(caption(theme, readout).line_height(line)),
        )
}
