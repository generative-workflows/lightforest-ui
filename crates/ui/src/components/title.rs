use gpui::{Div, FontWeight, SharedString, Styled};

use crate::style::text;
use crate::theme::Theme;

/// A single-line title that truncates at the available width.
pub fn title(theme: &Theme, value: impl Into<SharedString>) -> Div {
    text(theme, FontWeight::MEDIUM, value)
        .text_size(theme.control_height * (14. / 32.))
        .line_height(theme.control_height * (20. / 32.))
        .text_color(theme.foreground)
        .truncate()
}
