use gpui::{Bounds, Div, ParentElement, PathBuilder, Styled, canvas, div, fill, point, px, size};

use crate::theme::Theme;

/// A normalized trace with gaps at non-finite samples and dots at isolated values.
pub fn sparkline(theme: &Theme, values: impl AsRef<[f32]> + 'static) -> Div {
    let color = theme.accent;
    let trace = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let samples = values.as_ref();
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width < 2. || height < 2. || samples.is_empty() {
                return;
            }

            let mut path = PathBuilder::stroke(px(1.25));
            let mut connected = false;
            for (i, &sample) in samples.iter().enumerate() {
                if !sample.is_finite() {
                    connected = false;
                    continue;
                }
                // Inset the trace by one pixel to leave room for endpoint dots.
                let x = if samples.len() == 1 {
                    width * 0.5
                } else {
                    1. + (width - 2.) * i as f32 / (samples.len() - 1) as f32
                };
                let y = 1. + (height - 2.) * (1. - sample.clamp(0., 1.));
                let center = bounds.origin + point(px(x), px(y));
                if connected {
                    path.line_to(center);
                } else if samples.get(i + 1).is_some_and(|next| next.is_finite()) {
                    path.move_to(center);
                    connected = true;
                } else {
                    let origin = center - point(px(1.), px(1.));
                    window.paint_quad(fill(Bounds::new(origin, size(px(2.), px(2.))), color));
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    );
    div().size_full().overflow_hidden().child(trace.size_full())
}
