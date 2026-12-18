use gpui::{Div, ElementId, FontWeight, ParentElement, SharedString, Stateful, Styled, div};

use super::shared::{control, text};
use crate::{
    icons::{Lightforest, icon},
    theme::Theme,
};

/// The box and label share one click target.
pub fn checkbox(
    theme: &Theme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
) -> Stateful<Div> {
    let size = theme.control_height * 0.5;
    let mark = div()
        .flex()
        .items_center()
        .justify_center()
        .min_w_0()
        .size(size)
        .border(theme.control_height / 32.);
    let mark = if checked {
        mark.bg(theme.foreground)
            .border_color(theme.foreground)
            .child(
                icon(Lightforest::CheckboxMark)
                    .size(size)
                    .text_color(theme.surface),
            )
    } else {
        mark.bg(theme.control).border_color(theme.border)
    };
    control(theme, id)
        .justify_start()
        .child(mark)
        .child(text(theme, FontWeight::NORMAL, label).whitespace_nowrap())
}
