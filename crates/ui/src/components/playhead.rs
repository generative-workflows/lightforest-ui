use gpui::{Bounds, Div, ParentElement, Styled, canvas, div, fill, point, px, relative, size};

use crate::theme::Theme;

/// A line across the supplied height. Only the topmost segment needs a cap.
pub fn playhead(theme: &Theme, position: f32, cap: bool) -> Div {
    let color = theme.foreground;
    let x = position.clamp(0., 1.);
    let mut line = div()
        .absolute()
        .left(relative(x))
        .top_0()
        .bottom_0()
        .w(px(1.))
        .bg(color);
    if cap {
        line = line.child(
            canvas(
                |_, _, _| (),
                move |b, _, window, _| {
                    // Five pixels of straight sides above the stepped tip.
                    for y in 0..11 {
                        let radius = (10 - y).min(5) as f32;
                        let origin = b.origin + point(px(-radius), px(y as f32));
                        let width = px(radius * 2. + 1.);
                        window.paint_quad(fill(Bounds::new(origin, size(width, px(1.))), color));
                    }
                },
            )
            .size_full(),
        );
    }
    div().size_full().relative().overflow_hidden().child(line)
}
