use gpui::{Div, ParentElement, Styled, div, relative, rgb};

use crate::layout::row;
use crate::theme::Theme;

/// A full-width normalized fill with an optional readout supplied as a child.
pub fn slider_track(theme: &Theme, value: f32) -> Div {
    let mono = if cfg!(target_os = "macos") {
        "Menlo"
    } else if cfg!(target_os = "windows") {
        "Consolas"
    } else {
        "DejaVu Sans Mono"
    };
    row()
        .relative()
        .w_full()
        .min_w(theme.control_height * (116. / 32.))
        .h(theme.control_height)
        .flex_none()
        .overflow_hidden()
        .bg(theme.control)
        .text_color(theme.foreground)
        .font_family(mono)
        .text_size(theme.control_height * (12. / 32.))
        .line_height(theme.control_height * 0.5)
        .whitespace_nowrap()
        .px(theme.control_height * (10. / 32.))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(relative(value.clamp(0., 1.)))
                .bg(rgb(0x3b3b3b)),
        )
}
