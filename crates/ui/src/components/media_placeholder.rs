use gpui::{Div, FontWeight, ParentElement, SharedString, Styled};

use crate::icons::{Lightforest, icon};
use crate::layout::column;
use crate::style::text;
use crate::theme::Theme;

/// The states shown while a media view has no frame to display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaStatus {
    Empty,
    Loading,
    Error,
}

/// Fill the available canvas with a centered status icon and a host-supplied message.
pub fn media_placeholder(
    theme: &Theme,
    status: MediaStatus,
    message: impl Into<SharedString>,
) -> Div {
    let (glyph, color) = match status {
        MediaStatus::Empty => (Lightforest::MediaEmpty, theme.muted),
        MediaStatus::Loading => (Lightforest::MediaLoading, theme.foreground),
        MediaStatus::Error => (Lightforest::MediaError, theme.error),
    };
    column()
        .size_full()
        .bg(theme.canvas)
        .items_center()
        .justify_center()
        .gap(theme.gap * 2.)
        .child(
            icon(glyph)
                .size(theme.control_height * 0.5)
                .text_color(theme.foreground),
        )
        .child(text(theme, FontWeight::NORMAL, message).text_color(color))
}
