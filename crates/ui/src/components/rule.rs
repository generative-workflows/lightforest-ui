use gpui::{Div, Styled, div, px};

use crate::theme::Theme;

/// A one-pixel horizontal divider spanning the available width.
pub fn rule(theme: &Theme) -> Div {
    div().w_full().h(px(1.)).flex_none().bg(theme.border)
}
