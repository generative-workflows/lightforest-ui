use gpui::{Div, ParentElement, Rgba, Styled, div, px, relative};

use crate::layout::row;
use crate::theme::Theme;

/// A seek line with the tick kept inside both ends of the track.
pub fn seek_track(theme: &Theme, value: f32) -> Div {
    let value = value.clamp(0., 1.);
    let tick = theme.control_height / 16.;
    row()
        .w_full()
        .h(theme.control_height * 0.875)
        .flex_none()
        .relative()
        .cursor_pointer()
        .child(
            div()
                .h(px(2.))
                .w_full()
                .bg(Rgba {
                    a: 56. / 255.,
                    ..theme.foreground
                })
                .child(div().h_full().w(relative(value)).bg(theme.foreground)),
        )
        .child(
            div()
                .absolute()
                .left(relative(value))
                .ml(-tick * value)
                .w(tick)
                .h(theme.control_height * 0.375)
                .bg(theme.foreground),
        )
}
