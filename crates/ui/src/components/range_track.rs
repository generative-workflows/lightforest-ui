use gpui::{Div, ParentElement, Styled, div, prelude::FluentBuilder, px, relative, rgb};

use crate::theme::Theme;

/// Shade a normalized interval and mark its endpoints with opposing brackets.
pub fn range_track(theme: &Theme, start: f32, end: f32) -> Div {
    let start = start.clamp(0., 1.);
    let end = end.clamp(start, 1.);
    div()
        .relative()
        .w_full()
        .h(px(12.))
        .flex_none()
        .overflow_hidden()
        .bg(theme.surface)
        .child(
            div()
                .absolute()
                .left(relative(start))
                .w(relative(end - start))
                .h_full()
                .bg(rgb(0x282828))
                .border_t_1()
                .border_color(theme.muted),
        )
        .children([(start, true), (end, false)].map(|(x, left)| {
            div()
                .absolute()
                .left(relative(x))
                .ml(px(if left { 0. } else { -6. }))
                .top(px(1.))
                .bottom(px(1.))
                .w(px(6.))
                .border_t_1()
                .border_b_1()
                .when(left, |el| el.border_l_1())
                .when(!left, |el| el.border_r_1())
                .border_color(theme.foreground)
        }))
}
