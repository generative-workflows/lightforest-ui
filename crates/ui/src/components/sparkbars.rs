use gpui::{Bounds, Div, ParentElement, Styled, canvas, div, fill, point, px, size};

use crate::theme::Theme;

/// Normalized bars on a transparent surface. Samples sharing a pixel keep their peak.
pub fn sparkbars(theme: &Theme, values: impl AsRef<[f32]> + 'static) -> Div {
    let color = theme.accent;
    div().size_full().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let samples = values.as_ref();
                let width = f32::from(bounds.size.width);
                let count = samples.len().min(width as usize);
                if count == 0 {
                    return;
                }
                let step = width / count as f32;
                let bar_width = px((step - 1.).max(1.));
                for i in 0..count {
                    let start = i * samples.len() / count;
                    let end = (i + 1) * samples.len() / count;
                    let peak = samples[start..end].iter().copied().fold(0., f32::max);
                    if peak > 0. {
                        let height = bounds.size.height * peak.min(1.);
                        let origin =
                            bounds.origin + point(px(i as f32 * step), bounds.size.height - height);
                        window
                            .paint_quad(fill(Bounds::new(origin, size(bar_width, height)), color));
                    }
                }
            },
        )
        .size_full(),
    )
}
