use gpui::{
    AvailableSpace, Bounds, Div, IntoElement, ParentElement, Styled, canvas, div, fill, point, px,
    rgb, size,
};

use crate::style::mono;
use crate::theme::Theme;

/// One label per major division, with quarter divisions between labels.
pub fn time_scale(theme: &Theme, labels: impl IntoIterator<Item = String>) -> Div {
    let theme = *theme;
    let labels: Vec<_> = labels.into_iter().collect();
    let count = labels.len();
    let scale =
        canvas(
            move |bounds, window, cx| {
                let step = f32::from(bounds.size.width) / count.max(1) as f32;
                // Leave enough room for a whole caption, even on a narrow ruler.
                let widest = labels.iter().map(String::len).max().unwrap_or(0) as f32 * 8. + 14.;
                let stride = (widest / step.max(1.)).ceil().max(1.) as usize;
                let mut captions =
                    div()
                        .relative()
                        .size_full()
                        .children(labels.into_iter().enumerate().step_by(stride).map(
                            |(i, text)| {
                                mono(&theme, text)
                                    .text_size(theme.control_height * (11. / 32.))
                                    .whitespace_nowrap()
                                    .absolute()
                                    .left(px((step * i as f32).round() + 5.))
                                    .bottom(px(2.))
                                    .text_color(rgb(0xcbcbcb))
                            },
                        ))
                        .into_any_element();
                captions.prepaint_as_root(
                    bounds.origin,
                    bounds.size.map(AvailableSpace::Definite),
                    window,
                    cx,
                );
                (step, captions)
            },
            move |bounds, (step, mut captions), window, cx| {
                for i in 0..count * 4 {
                    let x = (step * i as f32 / 4.).round();
                    let (height, color) = if i % 4 == 0 {
                        (14., theme.muted)
                    } else {
                        (4., theme.border)
                    };
                    let origin = bounds.origin + point(px(x), px(0.));
                    window.paint_quad(fill(Bounds::new(origin, size(px(1.), px(height))), color));
                }
                captions.paint(window, cx);
            },
        );
    div()
        .w_full()
        .h(theme.control_height)
        .flex_none()
        .overflow_hidden()
        .bg(theme.control)
        .child(scale.size_full())
}
