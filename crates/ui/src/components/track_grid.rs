use gpui::{Bounds, Div, ParentElement, Styled, canvas, div, fill, point, px, rgb, size};

use crate::style::LINE;
use crate::theme::Theme;

/// The same major divisions and quarter ticks as the time scale.
pub fn track_grid(theme: &Theme, divisions: usize) -> Div {
    let count = divisions.clamp(1, 256) * 4;
    let theme = *theme;
    div()
        .relative()
        .size_full()
        .bg(theme.surface)
        .border_t_1()
        .border_color(rgb(LINE))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let step = f32::from(bounds.size.width) / count as f32;
                    for i in 0..count {
                        let x = (step * i as f32).round();
                        let origin = bounds.origin + point(px(x), px(0.));
                        let color = if i % 4 == 0 {
                            theme.border
                        } else {
                            rgb(0x282828)
                        };
                        window.paint_quad(fill(
                            Bounds::new(origin, size(px(1.), bounds.size.height)),
                            color,
                        ));
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
}
