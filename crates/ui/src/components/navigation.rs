use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, rgb};

use crate::layout::row;
use crate::style::{mono, text};
use crate::theme::Theme;

fn navigation_row(theme: &Theme) -> Div {
    row()
        .flex_none()
        .px(theme.gap * 4.)
        .border_color(rgb(0x323232))
        .text_color(theme.muted)
}

/// A single list row for an empty or loading message.
pub fn navigation_message(theme: &Theme, message: impl Into<SharedString>) -> Div {
    navigation_row(theme)
        .h(theme.control_height)
        .border_b_1()
        .bg(theme.canvas)
        .child(text(theme, FontWeight::NORMAL, message).truncate())
}

/// A monospaced status line beneath a navigation list.
pub fn navigation_status(theme: &Theme, status: impl Into<SharedString>) -> Div {
    navigation_row(theme)
        .h(theme.control_height + theme.gap * 2.)
        .border_t_1()
        .child(mono(theme, status).truncate())
}
