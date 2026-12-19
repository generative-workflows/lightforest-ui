use gpui::{Div, Styled};

use crate::style::mono;
use crate::theme::Theme;

/// Elapsed whole minutes and seconds. The host supplies the playback time.
pub fn elapsed_time(theme: &Theme, seconds: f32) -> Div {
    let seconds = seconds as u32;
    mono(theme, format!("{}:{:02}", seconds / 60, seconds % 60))
        .text_color(theme.foreground)
        .whitespace_nowrap()
}
