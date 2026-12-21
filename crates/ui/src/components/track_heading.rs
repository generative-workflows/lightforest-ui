use gpui::{Div, ParentElement, Rgba, SharedString, Styled, div};

use super::label;
use crate::layout::row;
use crate::theme::Theme;

/// A color stripe and title. Trailing actions can sit beside this heading.
pub fn track_heading(
    theme: &Theme,
    title: impl Into<SharedString>,
    color: Rgba,
    selected: bool,
) -> Div {
    let heading = row()
        .h_full()
        .px(theme.gap * 2.)
        .border_l(theme.gap)
        .border_color(color)
        .child(label(theme, title).truncate());
    if selected {
        heading.relative().bg(theme.selected).child(
            div()
                .absolute()
                .left_0()
                .w(theme.gap * 0.5)
                .h(theme.gap * 3.)
                .bg(theme.accent),
        )
    } else {
        heading.bg(theme.control)
    }
}
