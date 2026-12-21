use gpui::{Div, FontWeight, InteractiveElement, ParentElement, SharedString, Styled, rgb};

use crate::icons::{Icon, icon};
use crate::layout::row;
use crate::style::{mono, text};
use crate::theme::Theme;

/// Square icon target with an optional outline for the primary action.
pub fn transport_button(theme: &Theme, glyph: impl Icon, primary: bool) -> Div {
    let button = row()
        .justify_center()
        .size(theme.control_height)
        .flex_none()
        .rounded(theme.radius)
        .cursor_pointer()
        .hover(|s| s.bg(theme.control.blend(theme.hover)))
        .child(
            icon(glyph)
                .size(theme.control_height * 0.5)
                .text_color(theme.foreground),
        );
    if primary {
        button
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
    } else {
        button
    }
}

/// One equally sized option in a segmented control.
pub fn choice_segment(theme: &Theme, label: impl Into<SharedString>, active: bool) -> Div {
    row()
        .flex_1()
        .justify_center()
        .h(theme.control_height)
        .max_h_full()
        .px(theme.gap * 2.5)
        .cursor_pointer()
        .bg(if active { theme.border } else { rgb(0x282828) })
        .hover(|s| s.bg(theme.control.blend(theme.hover)))
        .text_color(theme.foreground)
        .child(text(theme, FontWeight::MEDIUM, label).whitespace_nowrap())
}

/// The caller formats both boundaries in its chosen time unit.
pub fn in_out_readout(
    theme: &Theme,
    start: impl Into<SharedString>,
    end: impl Into<SharedString>,
) -> Div {
    row()
        .gap(theme.gap * 2.5)
        .children(
            [("In", start.into()), ("Out", end.into())].map(|(label, value)| {
                row()
                    .gap(theme.gap)
                    .child(text(theme, FontWeight::NORMAL, label).text_color(theme.muted))
                    .child(
                        mono(theme, value)
                            .text_color(theme.foreground)
                            .whitespace_nowrap(),
                    )
            }),
        )
}
