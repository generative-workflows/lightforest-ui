use gpui::{Div, FontWeight, SharedString, Styled};

use super::shared::text;
use crate::theme::Theme;

/// Single-line text for naming a control or displaying its value.
pub fn label(theme: &Theme, value: impl Into<SharedString>) -> Div {
    text(theme, FontWeight::MEDIUM, value)
        .text_color(theme.foreground)
        .whitespace_nowrap()
}
