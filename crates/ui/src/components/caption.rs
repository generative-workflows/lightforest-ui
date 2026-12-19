use gpui::{Div, SharedString, Styled};

use crate::style::mono;
use crate::theme::Theme;

/// Muted, monospaced metadata on one line.
pub fn caption(theme: &Theme, value: impl Into<SharedString>) -> Div {
    mono(theme, value)
        .text_size(theme.control_height * (11. / 32.))
        .text_color(theme.muted)
        .truncate()
}
