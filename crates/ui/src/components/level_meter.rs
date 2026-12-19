use gpui::{
    Bounds, Div, ParentElement, SharedString, Styled, canvas, div, fill, point, px, relative, size,
};

use crate::layout::row;
use crate::style::mono;
use crate::theme::Theme;

/// A segmented level and optional peak, both normalized. The host formats the readout.
pub fn level_meter(
    theme: &Theme,
    value: f32,
    peak: Option<f32>,
    readout: impl Into<SharedString>,
) -> Div {
    let canvas_color = theme.canvas;
    let ticks = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let tick = size(px(1.), bounds.size.height);
            for x in (4..f32::from(bounds.size.width) as usize).step_by(5) {
                let origin = bounds.origin + point(px(x as f32), px(0.));
                window.paint_quad(fill(Bounds::new(origin, tick), canvas_color));
            }
        },
    )
    .absolute()
    .inset_0();

    let mut track = div()
        .relative()
        .h(px(8.))
        .flex_1()
        .bg(theme.control)
        .child(
            div()
                .h_full()
                .w(relative(value.clamp(0., 1.)))
                .bg(theme.accent),
        )
        .child(ticks);
    if let Some(peak) = peak {
        track = track.child(
            div()
                .absolute()
                .top_0()
                .h_full()
                .left(relative(peak.clamp(0., 1.)))
                .ml(px(-1.))
                .w(px(1.))
                .bg(theme.foreground),
        );
    }
    // The original meter uses fixed pixel sizes for both the track and its readout.
    let readout = mono(theme, readout)
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(theme.foreground)
        .whitespace_nowrap();
    row().gap(px(8.)).child(track).child(readout)
}
